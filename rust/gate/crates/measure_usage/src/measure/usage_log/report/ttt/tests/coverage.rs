// Coverage runs and what ran many at a time: S3324's page left out the coverage compiles and gave tests run five at a time as one long time.

use super::super::steps::built;
use super::super::told::rows;
use super::*;

fn step((from, to): (f64, f64), step: &str, run: u64, crates: &[&str]) -> Step {
    Step {
        span: (from, to),
        step: step.to_owned(),
        make: "rust-recheck".to_owned(),
        run: Some(run),
        crates: crates.iter().map(|c| (*c).to_owned()).collect(),
        ..Step::default()
    }
}

// Coverage compiles as S3324's log has them: one that made crates, one with nothing to do, a failed group whose crates were asked for again and
// that was then stopped, one that a tool's rebuild came before, and one stopped at once.
fn logged() -> Vec<Step> {
    let cover = |span, run, crates: &[&str], compiled, code| Step {
        compiled,
        code,
        ..step(span, "cover-build", run, crates)
    };
    let tool = |s: Step, compiled, hits| Step {
        compiled,
        hits,
        ..s
    };
    vec![
        cover((0.0, 9.0), 1, &["a", "b"], 113, 0),
        step((9.0, 19.0), "cover-run", 1, &["a"]),
        step((10.0, 20.0), "cover-run", 1, &["b"]),
        cover((20.0, 21.0), 2, &["a"], 0, 0),
        // the group, its second line at its end, and its crates one at a time
        cover((30.0, 35.0), 3, &["a", "b"], 1, 101),
        cover((30.0, 60.0), 3, &["a", "b"], 0, 143),
        cover((35.0, 40.0), 3, &["a"], 6, 0),
        cover((40.0, 60.0), 3, &["b"], 0, 143),
        // the shared cache had 11 of the tool's 13 crates, and none of the coverage compile's
        tool(step((70.0, 80.0), "tool-build", 4, &[]), 13, 0),
        tool(step((71.0, 79.0), "shared-build", 4, &[]), 0, 11),
        cover((80.0, 85.0), 4, &["a"], 1, 0),
        cover((90.0, 95.0), 5, &["a"], 0, 143),
    ]
}

// Catches a coverage compile not counted, one with nothing to do counted, a failed group and its crates counted as several, the tool's rebuild
// taken for a compile or its cached crates for the coverage compile's, and a coverage run told as no test run.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn coverage_compiles_are_counted_and_the_tool_s_rebuilds_told_apart() {
    let steps = logged();
    let steps: Vec<&Step> = steps.iter().collect();
    let mut told: Vec<(f64, u64, u64, u64)> = made(&steps)
        .into_iter()
        .map(|(at, m)| (at, m.compiles, m.failed, m.tests))
        .collect();
    told.sort_by(|a, b| a.0.total_cmp(&b.0));
    let want = [
        (0.0, 1, 0, 0),
        (9.0, 0, 0, 1),
        (30.0, 1, 1, 0),
        (80.0, 1, 0, 0),
        (90.0, 1, 1, 0),
    ];
    assert_eq!(told, want);
    let of: Vec<(&str, &Step)> = steps.iter().map(|s| ("s1", *s)).collect();
    let b = built(&of, &Again::new());
    assert_eq!((b.crates, b.fetched), (121, 11));
    assert_eq!((b.tools, b.tool_crates, b.tools_s), (1, 2, 10.0));
}

// The page's lines of a builder that waits from 0 to 60 for a run begun before, whose `steps` stand beside.
fn page(calls: Vec<Call>, steps: &[Step]) -> String {
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 60.0,
            ..Turn::default()
        }],
        calls,
    };
    let steps: Vec<&Step> = steps.iter().collect();
    let told = story::stretches(&agent, &steps, &[], (&Scripts::new(), &Helps::new()));
    let mut out = String::new();
    for s in &told {
        // no part of what ran beside a step is longer than the step
        assert!(s.beside.values().all(|secs| *secs <= s.secs()));
        rows(&mut out, 0, (&s.rows, &s.sides), s);
    }
    whole::shown(&out)
}

// Catches the sum of tests that ran at once told as the time they took, that sum said to be none, a sum told of what ran one at a time, and a
// coverage step by its name in the log.
// Asserts TASK_USAGE_LOGGED.ttt_together_stands_together.
#[test]
fn what_ran_many_at_a_time_is_told_by_the_clock_and_its_sum_is_called_one() {
    let wait = || vec![at(0.0, 60.0, "Bash", "tail --pid=9 -f /dev/null")];
    let got = page(
        wait(),
        &[
            step((0.0, 10.0), "cover-build", 1, &["a", "b", "c"]),
            step((10.0, 50.0), "cover-run", 1, &["a"]),
            step((10.0, 40.0), "cover-run", 1, &["b"]),
            step((20.0, 50.0), "cover-run", 1, &["c"]),
        ],
    );
    let tests = "\n  * 40.0 s: running the tests with coverage, several at once; their times added up: 1 min 40 s\n";
    assert!(got.contains(tests), "{got}");
    assert!(
        got.contains("\n  * 10.0 s: compiling for coverage\n"),
        "{got}"
    );
    // two commands of one purpose sent together
    let two = || at(0.0, 60.0, "Bash", "python3 /tmp/x.py");
    let got = page(vec![two(), two(), at(0.0, 30.0, "Bash", "make quick")], &[]);
    assert!(got.contains("; their times added up: 2 min 0 s\n"), "{got}");
}

// Catches a run beside another of the same name given more time than the clock, and a group's second line told as running beside its own crates.
// Asserts TASK_USAGE_LOGGED.ttt_together_stands_together.
#[test]
fn two_runs_of_one_name_and_a_stopped_group_are_told_by_the_clock() {
    let call = || vec![at(0.0, 60.0, "Bash", "make rust-recheck")];
    let other = Step {
        make: "crate-checks".to_owned(),
        ..step((0.0, 60.0), "cover-run", 2, &["b"])
    };
    let got = page(call(), &[step((0.0, 60.0), "cover-run", 1, &["a"]), other]);
    let want = "* 1 min 0 s, side by side:\n  * 1 min 0 s: running the tests with coverage, several at once; their times added up: 2 min 0 s\n";
    assert_eq!(got, want);
    let failed = |span, crates: &[&str]| Step {
        code: 101,
        ..step(span, "cover-build", 1, crates)
    };
    let group = [
        failed((0.0, 60.0), &["a", "b"]),
        failed((0.0, 20.0), &["a", "b"]),
        failed((20.0, 60.06), &["a"]),
    ];
    assert_eq!(
        page(call(), &group),
        "* 1 min 0 s: compiling for coverage\n"
    );
}

// Catches what a stopped coverage group compiled again counted twice, for its two lines of one beginning, as S3324's log has two such groups.
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn a_group_s_two_lines_count_what_it_compiled_again_once() {
    let steps = logged().into_iter().map(|s| Step {
        began: utc(T0) + &s.span.0.to_string(),
        ..s
    });
    let steps: Vec<Step> = steps.collect();
    let of: Vec<(&str, &Step)> = steps.iter().map(|s| ("s1", s)).collect();
    let kinds = [(1, 4.0), (2, 5.0), (3, 6.0)];
    let group = ("s1".to_owned(), steps[4].began.clone());
    let b = built(&of, &Again::from([(group, kinds)]));
    let got = [b.again, b.missed, b.under].map(|t| (t.0, t.1));
    assert_eq!(got, kinds);
}
