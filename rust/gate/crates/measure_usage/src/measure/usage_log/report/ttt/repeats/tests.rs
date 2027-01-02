// How often formatting is told or run in a task, over made-up tasks whose runs are placed by hand.

use karo_os::iso::utc;
use serde_json::json;

use super::super::tests::{bash, got, phase, turn, World, T0};
use super::*;
use crate::measure::usage_log::report::tests::line_of;
use crate::measure::usage_log::tests::{brief_at, put, NOW};

// A builder of `task`, its commands `asked` each of ten seconds, twenty apart, with a thought between.
fn builder(task: &str, asked: &[&str]) -> String {
    let mut out = vec![brief_at(T0, "494", task)];
    for (n, command) in (1_u64..).zip(asked) {
        let (at, id) = (n * 20, format!("{task}{n}"));
        out.push(turn(at, &id, &[bash(&id, command)]));
        out.push(got(at + 10, &id, "done"));
    }
    out.push(turn(asked.len() as u64 * 20 + 20, &format!("{task}z"), &[]));
    out.join("\n")
}

const CHECKS: &str = "make builder-checks CRATE=x";
const DONE: &str = "make builder-done T=T1 F=494";

// The step `step` of command `n` of the builder `sid`, two seconds of it.
fn ran(sid: &str, n: u64, make: &str, step: &str, mark: &str) -> String {
    let mut more = json!({"run": n});
    if !mark.is_empty() {
        more["formatter"] = json!(mark);
    }
    phase(sid, (n * 20 + 2, n * 20 + 4), (make, step), more)
}

// A repository of the tasks `ids`, each but T3 with a line of its tokens, its builder's transcript and the steps `logged`.
fn world(ids: &[&str], asked: &[&str], logged: &[String]) -> World {
    let rows: Vec<Value> = ids
        .iter()
        .filter(|id| **id != "T3")
        .map(|id| line_of(NOW - 700, "494", &[id], 5.0, 1))
        .collect();
    let w = World::new(ids, &rows);
    for id in ids {
        w.transcript(&format!("s-{id}.jsonl"), &builder(id, asked));
    }
    put(
        &w.common().join("karo-events/494.jsonl"),
        &logged.join("\n"),
    );
    w
}

// Every task changed Rust code but T9, and no commit of T8 is found.
#[expect(clippy::unnecessary_wraps, reason = "the signature its caller takes")]
fn rust(_: &Path, _: &str, tasks: &[(String, Vec<String>)]) -> Result<Vec<Option<bool>>, String> {
    let own = |t: &(String, Vec<String>)| match t.1[0].as_str() {
        "T8" => None,
        id => Some(id != "T9"),
    };
    Ok(tasks.iter().map(own).collect())
}

fn ask(w: &World, span: &[&str]) -> Reply {
    let root = w.dir.join("root").display().to_string();
    let args = [&["--root", &root], span].concat();
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    cli(&args, NOW, &w.dir.join("home"), &rust)
}

// Three runs in the checks and one at the hand-in, each step called `step`.
fn four(step: &str, mark: &str) -> World {
    let mut logged: Vec<String> = (1..4)
        .map(|n| ran("s-T1", n, "builder-checks", step, mark))
        .collect();
    logged.push(ran("s-T1", 4, "builder-done", step, mark));
    world(&["T1"], &[CHECKS, CHECKS, CHECKS, DONE], &logged)
}

// THE KNOWN CASE. Catches a run of the checks not counted, the hand-in's own counted as one too many, and a run lost with its step's old name.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the report whole, from a repository, transcripts and logs to its last line, which no smaller form tries
#[test]
fn three_runs_before_the_hand_in_are_three_by_whatever_name() {
    let old = ask(&four("format", ""), &[]);
    assert_eq!(old.code, 0, "{}", old.stderr);
    assert!(
        old.stdout.ends_with("NUMBER 3.00 WORK 1\n"),
        "{}",
        old.stdout
    );
    assert!(old.stdout.contains("runs 4 (0 wrote, 0 only asked, 4 not told which), started by builder-checks 3, builder-done 1\n"));
    let renamed = ask(&four("tidying", "asked"), &[]).stdout;
    assert!(renamed.ends_with("NUMBER 3.00 WORK 1\n"), "{renamed}");
    assert!(renamed.contains("counted all the same: 0 \n"));
    let held = renamed.contains("runs 4 (0 wrote, 4 only asked, 0 not told which)");
    assert!(held, "{renamed}");
    // a part of the step with no mark and no word of its own, which the page calls by the word of its whole
    let part = ask(&four("format:tree", ""), &[]).stdout;
    assert!(part.ends_with("NUMBER 3.00 WORK 1\n"), "{part}");
    assert!(part.contains("counted all the same: 4 format:tree 4\n"));
    // a step that no list names and that bears no mark is none of it
    let other = ask(&four("tidying", ""), &[]).stdout;
    let held_2 =
        other.contains("NONE LOGGED AT ITS HAND-IN") && other.ends_with("NUMBER 0.00 WORK 1\n");
    assert!(held_2, "{other}");
}

// Catches a task as it should be told as one that repeats, a task without Rust code let into the mean, and one not known passed over in silence.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the report whole, from a repository, transcripts and logs to its last line, which no smaller form tries
#[test]
fn one_run_at_the_hand_in_is_none_and_only_tasks_of_rust_code_count() {
    let one = [ran("s-T1", 1, "builder-done", "format", "wrote")];
    let said = ask(&world(&["T1", "T9"], &[DONE], &one), &["--most"]).stdout;
    assert!(said.ends_with("NUMBER 0.00 WORK 1\n"), "{said}");
    assert!(said.contains("in neither figure: 1 F494.T9\n"), "{said}");
    let held = said.contains("runs of the commit hook before now");
    assert!(held, "{said}");
    // no step of T2 is logged, no commit of T8 found, and T3 has no line of its tokens
    let w = world(&["T1", "T2", "T3", "T8", "T9"], &[DONE], &one);
    let got = ask(&w, &[]);
    assert_eq!(got.code, 1);
    assert!(!got.stdout.contains("NUMBER "), "{}", got.stdout);
    assert!(
        got.stdout
            .contains("in the logs: 3 F494.T3, F494.T8, F494.T2\n"),
        "{}",
        got.stdout
    );
    assert!(got.stderr.contains("3 of 4 tasks"), "{}", got.stderr);
}

// Catches a stretch with nothing finished told as unknown, and an option that does not read answered with a number.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the report whole, from a repository, transcripts and logs to its last line, which no smaller form tries
#[test]
fn no_task_finished_is_no_work_and_a_bad_question_has_no_number() {
    let w = world(&["T1"], &[DONE], &[]);
    let early = [utc(NOW - 500_000), utc(NOW - 400_000)];
    let said = ask(&w, &["--since", &early[0], "--until", &early[1]]);
    assert!(
        said.stdout.ends_with("NUMBER 0.00 WORK 0\n"),
        "{}",
        said.stdout
    );
    assert_eq!(
        ask(&w, &["--since", &early[0], "--until", &early[0]]).code,
        1
    );
    assert_eq!(ask(&w, &["--odd"]).code, 2);
}

// A step of the formatter from `t0` to `t1`.
fn step(run: u64, (t0, t1): (f64, f64), formatter: &str) -> Step {
    Step {
        span: (t0, t1),
        step: "format".to_owned(),
        make: "static".to_owned(),
        run: Some(run),
        formatter: formatter.to_owned(),
        ..Step::default()
    }
}

// Catches the crates of one `make` told as a run each, and two runs of one `make` told as one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_crates_of_one_make_are_one_run() {
    let all = [
        step(1, (0.0, 2.0), "asked"),
        step(1, (0.1, 1.0), "wrote"),
        step(2, (0.2, 1.0), "asked"),
        step(1, (2.5, 3.0), "asked"),
        step(1, (9.0, 9.5), "asked"),
    ];
    let got = runs(&all.iter().collect::<Vec<_>>(), &spoken());
    let wrote: Vec<Option<bool>> = got.iter().map(|r| r.wrote).collect();
    assert_eq!(wrote, [Some(true), Some(false), Some(false)]);
}

// One run drawn as two lines counts by its lines. Catches a line of a group or of a title missed, one missed since no run is known, and words that
// only hold the name counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_line_that_names_the_step_is_one() {
    let names = spoken();
    assert_eq!(names, BTreeSet::from(["formatting".to_owned()]));
    let told = "* **1.0 s: running the checks: formatting** (1 turn)\n  * 0.5 s: formatting\n  * 0.5 s: compiling\n  * 2 s: reformatting a page\n  * formatting: no time\n  the formatting hook\n";
    assert_eq!(lines(told, &names), 2);
    let twice = Counted {
        told: 2,
        runs: vec![Run {
            make: HAND_IN.to_owned(),
            wrote: Some(true),
        }],
        ..Counted::default()
    };
    assert_eq!(twice.times(), 1);
}

// Catches the commit hook's own line read as no run of the formatter, and its runs told as unknown though they were logged all along.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_commit_hook_s_run_is_one() {
    let line = phase("s", (1, 2), ("", "format"), json!({"src": "commit-hook"}));
    assert_eq!(steps::step(&line).unwrap().1.formatter, "wrote");
    let w = world(&["T1"], &[DONE], &[]);
    let root = w.dir.join("root");
    super::super::tests::put_in(&root, HOOK, &format!("gate {HOOK_LINE}\n"));
    super::super::tests::git(&root, &utc(NOW - 90_000), &["add", "-A"]);
    super::super::tests::git(&root, &utc(NOW - 90_000), &["commit", "-q", "-m", "x"]);
    let since = hook_since(&root);
    assert!(since.is_some());
    let (said, _) = render(&Found::default(), (since.unwrap(), secs(NOW)), since, false);
    assert!(!said.contains("commit hook"), "{said}");
}

// The GM complained of one task: a mean over the tasks beside it hides the one that formats twelve times. Catches `MOST` giving the mean, and the
// plain call changed by it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_most_of_one_task_is_not_lost_among_the_others() {
    let of = |n: usize| Counted {
        told: n,
        ..Counted::default()
    };
    let mut counted = vec![of(12)];
    counted.resize_with(100, Counted::default);
    let found = Found {
        counted,
        ..Found::default()
    };
    let last = |found: &Found, most| {
        let (said, why) = render(found, (0.0, 1.0), Some(0.0), most);
        assert!(why.is_none());
        said.lines().last().unwrap_or_default().to_owned()
    };
    assert_eq!(last(&found, true), "NUMBER 12.00 WORK 100");
    assert_eq!(last(&found, false), "NUMBER 0.12 WORK 100");
    assert_eq!(last(&Found::default(), true), "NUMBER 0.00 WORK 0");
}

// `rust` with T3 one that changed no Rust code.
#[expect(clippy::unnecessary_wraps, reason = "the signature its caller takes")]
fn not_t3(_: &Path, _: &str, tasks: &[(String, Vec<String>)]) -> Result<Vec<Option<bool>>, String> {
    Ok(tasks.iter().map(|t| Some(t.1[0] != "T3")).collect())
}

// Catches a task of no line of its tokens and no Rust code told as not known, and tasks counted in no order.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the report whole, from a repository, transcripts and logs to its last line, which no smaller form tries
#[test]
fn a_task_of_no_rust_code_with_no_line_is_in_neither_figure() {
    let logged = [
        ran("s-T1", 1, "builder-done", "format", "wrote"),
        ran("s-T2", 1, "builder-done", "format", "wrote"),
    ];
    let w = world(&["T1", "T2", "T3"], &[DONE], &logged);
    let args = [
        "--root".to_owned(),
        w.dir.join("root").display().to_string(),
    ];
    let said = cli(&args, NOW, &w.dir.join("home"), &not_t3).stdout;
    assert!(said.contains("in neither figure: 1 F494.T3\n"), "{said}");
    assert!(said.ends_with("NUMBER 0.00 WORK 2\n"), "{said}");
}
