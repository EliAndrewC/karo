// S3154's step that the GM asked about (2026-12-31, S3234): work brought onto `staging`, a conflict mended, and tests that did not compile, told
// as `handing in`. The fixture `s3154-step.jsonl` is that step's transcript and event lines, its long answers cut to the lines that say how it went and the
// process rules that it names renamed.

use super::super::steps::Made;
use super::super::told::{began, notes};
use super::*;

const CALLS: &str = include_str!("s3154-step.jsonl");

fn seconds(row: &Value, key: &str) -> f64 {
    let at = row[key].as_str().unwrap();
    super::super::super::super::super::events::ts(at).unwrap()
}

// The step as it was logged: its builder, its steps and its answers.
fn logged() -> (Agent, Vec<Step>, Answers) {
    let rows: Vec<Value> = CALLS
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let text = |row: &Value, key: &str| row[key].as_str().unwrap().to_owned();
    let (mut calls, mut answers) = (Vec::new(), Answers::new());
    for row in rows.iter().filter(|r| r["call"].is_string()) {
        let (from, to) = (seconds(row, "t0"), seconds(row, "t1"));
        let one = at(from, to, "Bash", &text(row, "command"));
        let id = text(row, "call");
        answers.insert(id.clone(), (text(row, "answer"), row["red"] == true));
        calls.push(Call { id, ..one });
    }
    let from = calls[0].t0;
    let turn = |at: f64, to: f64| Turn {
        at,
        from: at,
        to,
        ..Turn::default()
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![
            turn(from - 3.0, from),
            turn(calls[0].t1.unwrap() + 0.1, from + 11.0),
        ],
        calls,
    };
    let steps = CALLS.lines().filter_map(steps::step).map(|s| s.1);
    (agent, steps.collect(), answers)
}

// Catches work only brought onto `staging` told as a hand-in, a conflict's mend told as a commit message, a failed compile counted as none or
// twice, crates that it finished lost, and the seconds of what a command ran after its `make` given to the model's reading.
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong, TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn work_brought_onto_staging_is_no_hand_in_and_a_failed_compile_is_counted() {
    let (agent, steps, answers) = logged();
    let steps: Vec<&Step> = steps.iter().collect();
    let told = story::stretches(&agent, &steps, &[], (&Scripts::new(), &Helps::new()));
    let mut teller = parts::Teller::new(true, &answers);
    let mut said = Vec::new();
    for s in &told {
        let words: Vec<String> = teller.steps(s).iter().map(parts::Part::words).collect();
        said.push((
            s.kind,
            words.join("; "),
            began([(Some(s.turns), s.made)].into_iter()),
        ));
    }
    let want = [
        (
            Kind::Onto,
            "bringing the work onto the newest staging code (it conflicts with others' changes)",
            "1 turn",
        ),
        (Kind::Write, "mending a conflict", "1 turn"),
        (
            Kind::Check,
            "bringing the work onto the newest staging code, then compiling the code (the tests did not compile)",
            "0 turns, 1 compile that failed",
        ),
    ];
    let want = want.map(|(kind, words, count)| (kind, words.to_owned(), count.to_owned()));
    assert_eq!(said, want);
    let rows = |n: usize| told[n].rows.iter().map(|(row, s)| (row.as_str(), *s));
    let after = |n: usize| {
        let mut each = rows(n).filter(|r| r.0.starts_with("the commands that follow"));
        each.next().map(|(row, s)| (row.to_owned(), s)).unwrap()
    };
    let follow = "the commands that follow the `make`: ";
    let (row, secs) = after(0);
    assert_eq!(row, format!("{follow}`git status`, `git log`, `git diff`"));
    assert!((1.9..2.1).contains(&secs), "{secs}");
    assert_eq!(after(2).0, format!("{follow}`tail`, `grep`"));
    assert!(rows(1).any(|r| r.0 == "the model writing the edits" && r.1 > 5.0));
    assert!(told
        .iter()
        .all(|s| !s.rows.keys().any(|r| r.contains("commit message"))));
    let own: Vec<(&str, &Step)> = steps.iter().map(|s| ("s", *s)).collect();
    let built = steps::built(&own, &Again::new());
    assert_eq!((built.crates, built.unfinished), (4, 1));
    let mut out = String::new();
    notes(&mut out, 0, &told[2], &answers);
    assert!(
        out.starts_with("* `make rust-test`: ")
            && out.contains("no test ran, as the code or its tests did not compile"),
        "{out}"
    );
}

// Catches a hand-in and a bringing onto `staging` taken for each other, a script's of either among them; a command of two makes named by one;
// a conflict that a true hand-in met, mended in a document, told as anything else; and one mended told again.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn each_command_that_asks_builder_done_is_told_by_what_it_did() {
    let (onto, hand) = (
        "make builder-done T=S1 ONTO_STAGING=1",
        "make builder-done T=S1",
    );
    let wrote = [call(
        "Bash",
        &format!("cat > /tmp/o.sh <<'E'\n{onto}\nE\nls"),
    )];
    let scripts = calls::scripts(&wrote);
    for (command, want) in [
        (hand.to_owned(), (true, false)),
        (onto.to_owned(), (false, true)),
        (format!("{onto} && {hand}"), (true, true)),
        (format!("export ONTO_STAGING=1; {hand}"), (false, true)),
        ("bash /tmp/o.sh".to_owned(), (false, true)),
        ("make rust-test".to_owned(), (false, false)),
    ] {
        assert_eq!(calls::hands(&command, &scripts), want, "{command}");
    }
    assert_eq!(calls::kind(&call("Bash", onto)), Kind::Onto);
    let told = calls::told(&call("Bash", onto));
    assert_eq!(told, "bringing the work onto the newest staging code");
    let words = (&Scripts::new(), &Helps::new());
    assert_eq!(
        short::called(&call("Bash", onto), words),
        Kind::Onto.title()
    );
    let stop = "hand-in: STOPPED - uncommitted, with a conflict no rule resolves: docs/a.md";
    let checked = format!("make builder-checks; {hand}");
    let got = steps_of(
        &[
            ("Edit|src/a.rs", "", false),
            (hand, stop, true),
            ("Edit|docs/a.md", "", false),
            (&checked, "handed in", false),
            ("Edit|docs/a.md", "", false),
            (onto, stop, true),
            ("Edit|src/a.rs", "", false),
        ],
        &[],
    );
    let want = [
        "first version of the change",
        "handing in (it conflicts with others' changes)",
        "mending a conflict",
        "running the checks, then handing in",
        "writing up the change in the task's documents",
        "bringing the work onto the newest staging code (it conflicts with others' changes)",
        "mending a conflict",
    ];
    assert_eq!(got[..7], want);
    let long = "make x | tail -3; echo; git -C a log || A=1 ./b.sh; cat c | sort; wc d; $S/e";
    assert_eq!(calls::after_make(long), ["git a", "b.sh", "cat", "wc"]);
}

// A script's run that brought the work onto `staging`, told by the first of its steps; one that a page shows with more than three commands after it.
// Catches such a script told as a hand-in or as a program of the builder's own, and a list of commands with no end.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_script_that_brings_the_work_onto_staging_hands_in_nothing() {
    let wrote = "cat > /tmp/o.sh <<'E'\nmake builder-done T=S1 ONTO_STAGING=1\nE\nbash /tmp/o.sh";
    let many = "make builder-done T=S1 ONTO_STAGING=1; ls; wc a; cat b; git diff";
    let calls = vec![at(10.0, 20.0, "Bash", wrote), at(30.0, 40.0, "Bash", many)];
    let scripts = calls::scripts(&calls);
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn::default()],
        calls: calls.clone(),
    };
    let step = |a: f64, b: f64, run: u64| Step {
        span: (a, b),
        step: "apply".to_owned(),
        make: "builder-done".to_owned(),
        run: Some(run),
        ..Step::default()
    };
    let steps = [step(10.0, 20.0, 1), step(30.0, 36.0, 2)];
    let told = story::stretches(&agent, &steps.each_ref(), &[], (&scripts, &Helps::new()));
    assert!(told.iter().all(|s| s.kind == Kind::Onto), "{told:?}");
    let row = "the commands that follow the `make`: `ls`, `wc`, `cat` and 1 more";
    assert_eq!(told[0].rows.get(row), Some(&4.0));
}

// Catches a compile that failed told as one that did not, in the list, a step's line and the text form, and a second failure lost.
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn a_failed_compile_is_said_wherever_compiles_are() {
    let made = |compiles: u64, failed: u64| Made {
        compiles,
        failed,
        tests: 0,
    };
    for (n, failed, want) in [
        (0, 0, "0 compiles"),
        (1, 0, "1 compile"),
        (1, 1, "1 compile that failed"),
        (2, 1, "2 compiles, 1 of them failed"),
    ] {
        assert_eq!(made(n, failed).compiled(), want);
    }
    let one = "x: 9 ran\nerror: could not compile `y` (lib test)";
    let got = steps_of(&[("make builder-checks", one, true)], &[(0, "build", 101)]);
    assert_eq!(
        got,
        ["compiling and running 9 tests (some did not compile)"]
    );
    let text = "What happened, in order:\n* **1.0 s: a** (1 turn, 1 compile that failed)\n* **1.0 s: b** (2 turns, 2 compiles, 1 of them failed, 1 test run)\n";
    let first = text::form(text, "x", ("", true)).unwrap();
    assert!(
        first.contains("1. 1.0s 1t 1c 1f: a\n2. 1.0s 2t 2c 1f 1r: b\n"),
        "{first}"
    );
    let build = |at: f64, code: i64, compiled: u64| Step {
        span: (at, at + 1.0),
        step: "build".to_owned(),
        run: Some(1),
        code,
        compiled,
        unfinished: vec!["a test".to_owned(), "b lib-b".to_owned()],
        finished: vec!["b lib-b".to_owned()],
        ..Step::default()
    };
    // cargo asked again for its words, then a crate alone that got further, then one that ended well
    let steps = [
        build(1.0, 101, 2),
        build(2.0, 101, 0),
        build(3.0, 101, 1),
        build(4.0, 0, 1),
    ];
    let mut all = Made::default();
    for (_, one) in steps::made(&steps.iter().collect::<Vec<_>>()) {
        all += one;
    }
    assert_eq!(all, made(3, 2));
    let own: Vec<(&str, &Step)> = steps.iter().map(|s| ("s", s)).collect();
    assert_eq!(steps::built(&own, &Again::new()).unfinished, 1);
}
