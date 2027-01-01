// A command of several parts, a wait, a stopped check or a hand-in told as what ran in it, with the seconds that it took.

use super::super::told::{heading, notes, rows, waited};
use super::*;

// THE FAULT OF 2026-12-30 (S3059): 2 min 22 s of S2749 told as "in steps that no log names", its own timing before and after a `make`.
// Catches what a command ran beside its `make` laid to no step, and the `make`'s own seconds laid to that run.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[expect(clippy::float_cmp, reason = "exact figures of a fixture")]
#[test]
fn what_ran_beside_a_make_is_told_as_that_run() {
    let agent = |command: &str| Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 100.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 100.0, "Bash", command)],
    };
    let step = |a: f64, b: f64| Step {
        span: (a, b),
        step: "test".to_owned(),
        make: "rust-test".to_owned(),
        ..Step::default()
    };
    let steps = [step(70.0, 80.0), step(85.0, 90.0)];
    let told = story::stretches(
        &agent("perf stat x; make rust-test"),
        &steps.each_ref(),
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    let of = |row: &str| (told[0].rows[row], told[0].plain[row].as_str());
    let between = "starting the tests";
    assert_eq!(
        of("timing how long the program takes (`perf`)"),
        (80.0, "timing how long the program takes")
    );
    assert_eq!(of(between), (5.0, "running tests"));
    assert_eq!(told[0].unnamed, 5.0);
    // a step's own row is told by its `make`
    let odd = Step {
        step: "odd".to_owned(),
        ..step(0.0, 100.0)
    };
    let told = story::stretches(
        &agent("make rust-test"),
        &[&odd],
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    assert_eq!(
        told[0].plain["running `make rust-test`, its part `odd`"],
        "running tests"
    );
    let told = story::stretches(
        &agent("make rust-test"),
        &steps.each_ref(),
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    assert_eq!(told[0].unnamed, 85.0);
}

// THE FAULT OF 2026-12-29 (S3017): `saving the edits` told of S2715's trial builds for 2 min 8 s and of F532.T48's waits for 4 min 32 s.
// Catches a run or a wait told as the edit that stands before it in the command, and an edit told as a run.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_command_that_writes_and_then_runs_is_told_as_what_ran() {
    let trial = "cat > $K/t.sh <<'E'\nx; y\nE\nps aux | grep \"a; b\"; (cd $K; ./t.sh cold 3 2>&1; echo x) &\ntimeout 110 tail --pid=$! -f /dev/null; cat out";
    let edit = "python3 - <<'E'\nopen(p,'w').write(s)\nE\n";
    let wait = format!("{edit}tail --pid=$(fuser log) -f /dev/null");
    let slept = "waiting for an earlier command to end";
    for (command, took, kind, told) in [
        (trial, 128.0, Kind::Own, "running `./t.sh cold 3`"),
        (&wait, 153.0, Kind::Wait, slept),
        (
            "sed -i s/a/b/ a.rs; sleep 95; tail -1 log",
            95.0,
            Kind::Wait,
            slept,
        ),
        ("timeout 100 tail -f /dev/null", 100.0, Kind::Wait, slept),
        (
            "sed -i s/a/b/ a.rs; ./trial 'x|y'",
            60.0,
            Kind::Own,
            "running `./trial 'x|y'`",
        ),
        (
            edit,
            21.0,
            Kind::Own,
            "running a program written out in the command",
        ),
        (
            "sed -i s/a/b/ a.rs; git diff",
            9.0,
            Kind::Own,
            "running `sed -i s/a/b/ a.rs; git diff`",
        ),
        (
            "sed -i s/a/b/ a.rs; sleep 1",
            1.0,
            Kind::Write,
            "saving the edits",
        ),
        (edit, 0.2, Kind::Write, "saving the edits"),
        ("$K/trial.sh 3", 128.0, Kind::Own, "running `$K/trial.sh 3`"),
        ("cat a | wc", 9.0, Kind::Read, "reading and searching files"),
    ] {
        let call = at(0.0, took, "Bash", command);
        let got = (calls::kind(&call), calls::told(&call));
        assert_eq!(got, (kind, told.to_owned()), "{command}");
    }
}

// Catches the minutes of a call told as those of the edit made beside it, and an edit alone that lost its name.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[expect(clippy::float_cmp, reason = "exact figures of a fixture")]
#[test]
fn a_run_beside_an_edit_is_told_as_the_run() {
    let edit = |to: f64| at(10.0, to, "Edit", "src/a.rs");
    let of = |calls: Vec<Call>| {
        let agent = Agent {
            head: Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: vec![Turn {
                to: 100.0,
                ..Turn::default()
            }],
            calls,
        };
        let told = story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new()));
        let each = told.iter().map(|s| (s.kind, s.rows.clone()));
        each.collect::<Vec<_>>()
    };
    let got = of(vec![edit(100.0), at(10.0, 100.0, "Bash", "python3 a.py")]);
    assert_eq!((got[0].0, got[1].0), (Kind::Write, Kind::Own));
    assert_eq!(got[0].1["the model writing a.rs"], 10.0);
    assert_eq!(got[1].1["running a script (`a.py`)"], 90.0);
    let got = of(vec![edit(100.0), at(10.0, 11.0, "Bash", "ls")]);
    assert_eq!(
        got[0].1["reading and searching files beside saving the edits"],
        90.0
    );
}

// THE FAULT OF 2026-12-30 (S3061): "waiting for a run to end", 50 s of S2749, with no word of which run.
// Catches a wait told by itself, or laid to another run than the one whose output it names.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_wait_is_told_as_the_run_that_it_was_for() {
    let slept = "until grep -q x log; do sleep 3; done";
    let named = "timeout 100 bash -c 'until grep -q x /t/tasks/b1x.output; do sleep 3; done'";
    let runs = [
        (
            "cargo build",
            "Command running in background with ID: b1x.",
            false,
        ),
        ("find . -name x", "moved to the background (ID: b2y)", false),
        (named, "", false),
        (slept, "", false),
        (
            "tail --pid=$(pgrep -f \"[w]ait-reply FORM=plan-review\") -f /dev/null",
            "",
            false,
        ),
        ("Edit|src/a.rs", "", false),
        ("Edit|docs/a.md", "", false),
        ("make quick", "", false),
        ("tail --pid=3 -f /dev/null", "", false),
    ];
    let build = "compiling a trial copy of the code";
    let search = "searching the files";
    let want = [build, search, build, search, "waiting for the plan review"];
    let got = steps_of(&runs[..5], &[]);
    assert_eq!(got, want);
    let got = steps_of(&runs[5..], &[]);
    assert_eq!(got.last().unwrap(), "waiting for an earlier command to end");
    let alone = "waiting for an earlier command to end";
    assert_eq!(steps_of(&[(slept, "", false)], &[]), [alone]);
    // a task of documents alone, and one read, checked and read again
    let got = steps_of(&[("Edit|docs/a.md", "", false), ("ls", "", false)], &[]);
    assert_eq!(got[0], "writing the documents");
}

// THE FAULT OF 2026-12-30 (S3101): "checking the form of the documents and comments; stopped by a fault before compiling", five bullets of S2431 and S2457 of
// 07:20Z to 07:50Z, each with the check that stopped it named in its answer.
// Catches a stopped check told without what stopped it, a green line of a check read as its red, a guard's refusal told as a check's finding,
// and the edits after that refusal told as mending what the checks found.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_stopped_check_says_what_stopped_it() {
    let test = "make builder-checks CRATE=rust/a";
    let end = "builder-checks: stopped before compiling - no test has run";
    let ended = |answer: &str| {
        let got = steps_of(&[(test, answer, true)], &[]);
        let said = got[0].strip_prefix("running the project's checks; ");
        said.unwrap_or_else(|| panic!("{got:?}")).to_owned()
    };
    let idents = "check-process-idents: 1 problem(s) in the delta's 30 file(s)";
    let size = "md-size: docs/a.md is 9,001 bytes, over the 9,000-byte bar";
    let form = "check-comment-form: 2 line(s) this change wrote open with `///`";
    let green = "check-process-idents: no problem in the delta's 3 file(s)\ncheck-make-lists: 1 make file(s) changed, each target added stands in its list";
    for (lines, want) in [
        (
            vec![idents],
            "stopped: a process rule is named wrongly or not at all",
        ),
        (
            vec![size, idents],
            "stopped: a process rule is named wrongly or not at all and a page is too long",
        ),
        (
            vec![size, idents, form],
            "stopped: a process rule is named wrongly or not at all and 2 more faults",
        ),
        (
            vec![green],
            "stopped before compiling, by what is not shown",
        ),
    ] {
        assert_eq!(ended(&format!("{}\n{end}", lines.join("\n"))), want);
    }
    for (answer, want) in [
        (
            "Exit code 143\nTerminated",
            "stopped: it ran past its time limit",
        ),
        (
            "PreToolUse:Bash hook error: [x]: BLOCKED (discard): no",
            "stopped: a guard refused the command",
        ),
        ("Traceback", "its command ended in an error"),
        (
            "meets-staging: refused before compiling - this work conflicts with staging's tip 1a",
            "stopped: it conflicts with others' changes",
        ),
    ] {
        assert_eq!(ended(answer), want);
    }
    let after = |answer: &str| {
        let edit = ("Edit|src/a.rs", "", false);
        steps_of(&[edit, (test, answer, true), edit], &[])[2].clone()
    };
    assert_eq!(after(idents), "fixing what the checks found");
    assert_eq!(after("Exit code 143"), "more of the change");
}

// Catches a command given the seconds of what ran in its call, one told as failing to log, and a gap whose make ran something beside it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_call_of_several_parts_is_told_by_the_part_that_ran() {
    let agent = |command: &str| Agent {
        kind: "karo-builder".to_owned(),
        head: Head::Other,
        sid: String::new(),
        turns: vec![Turn {
            to: 100.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 100.0, "Bash", command)],
    };
    let step = |a: f64, b: f64, make: &str| Step {
        span: (a, b),
        step: "run".to_owned(),
        make: make.to_owned(),
        ..Step::default()
    };
    let told = |command: &str, steps: &[Step]| {
        let steps: Vec<&Step> = steps.iter().collect();
        let words = (&Scripts::new(), &Helps::new());
        let mut told = story::stretches(&agent(command), &steps, &[], words);
        let one = told.remove(0);
        let rows: Vec<_> = one.rows.into_iter().filter(|r| r.1 > 0.0).collect();
        (rows, one.unnamed)
    };
    let row = |name: &str, secs: f64| (name.to_owned(), secs);
    let script = "running a script (`t.py`)";
    let waited = "waiting for something else to end";
    // no line of any: the program or the wait beside the make, and else the make itself, none of it unknown
    let quiet = |command: &str| told(command, &[]);
    assert_eq!(
        quiet("make how-sure; python3 t.py"),
        (vec![row(script, 100.0)], 0.0)
    );
    assert_eq!(
        quiet("make how-sure; wait 7"),
        (vec![row(waited, 100.0)], 0.0)
    );
    assert_eq!(
        quiet("make how-sure"),
        (
            vec![row(
                "asking how sure the comparison of two measurements is (`make how-sure`)",
                100.0
            )],
            0.0
        )
    );
    // each by its own line, and between two commands what ran there
    let two = [step(0.0, 10.0, "settled"), step(90.0, 100.0, "how-sure")];
    let made = [
        row(
            "asking how sure the comparison of two measurements is (`make how-sure`)",
            10.0,
        ),
        row("looking up what was decided before (`make settled`)", 10.0),
    ];
    let got = told("make settled; python3 t.py; make how-sure", &two);
    assert_eq!(got, ([&made[..], &[row(script, 80.0)]].concat(), 0.0));
    let got = told("make settled; make how-sure", &two);
    let gap = row("unaccounted for@10.000", 80.0);
    assert_eq!(got, ([&made[..], &[gap]].concat(), 80.0));
}

// THE FAULT OF 2027-01-01 (S3500): most waits of 18 long tasks were told as "waiting for an earlier command to end", though each named the
// run's log or pid file, or said in its description what it was for.
// Catches such a wait left unnamed, laid to a later run that holds another file, or laid to a run by a file of the tree.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_wait_is_told_by_the_file_it_names_or_its_own_words() {
    let build = "cargo build > /tmp/a.log 2>&1 & echo $! > /tmp/a.pid";
    let search = "find . -name x > /tmp/b.log; cat /karo/.worktrees/b1/c.rs";
    let by_pid = "timeout 170 tail --pid=$(cat /tmp/a.pid) -f /dev/null; cat /tmp/b.log";
    let by_log = "p=$(fuser /tmp/a.log); timeout 170 tail --pid=$p -f /dev/null";
    let tree = "timeout 9 tail --pid=3 -f /dev/null; cat /karo/.worktrees/b1/c.rs";
    let runs = [build, search, by_pid, by_log, tree].map(|c| (c, "", false));
    let (built, searched) = ("compiling a trial copy of the code", "searching the files");
    let unnamed = "waiting for an earlier command to end";
    assert_eq!(steps_of(&runs, &[]), [built, searched, built, unnamed]);
    let answers = Answers::from([("c0".to_owned(), ("running in background".to_owned(), false))]);
    let teller = parts::Teller::new(true, &answers);
    let wait = Call {
        description: "waiting for the paired timing runs".to_owned(),
        ..at(0.0, 9.0, "Bash", "tail --pid=3 -f /dev/null")
    };
    assert_eq!(teller.waited(Some(&wait)), wait.description);
}
// THE FAULT OF 2027-01-01 (S3500): a step that waited for two things named both in its title, and its one row said neither.
// Catches such a row unnamed, a run's own row and its wait laid together as no wait, and a name made up for a wait that says none.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_row_of_a_step_of_several_waits_names_each() {
    let answers = Answers::new();
    let said = |calls: Vec<Call>| {
        let agent = Agent {
            head: Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: vec![Turn {
                to: 90.0,
                ..Turn::default()
            }],
            calls,
        };
        let mut teller = parts::Teller::new(true, &answers);
        let told = story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new()));
        let rows = told.iter().map(|s| waited(&teller.steps(s)));
        rows.flatten().collect::<Vec<String>>()
    };
    let wait = |from: f64, why: &str| Call {
        description: why.to_owned(),
        ..at(from, from + 9.0, "Bash", "tail --pid=3 -f /dev/null")
    };
    let (first, second) = ("waiting for the two shards", "timing the third shard");
    let both = format!("{first}, then waiting for an earlier command to end: {second}");
    let got = said(vec![wait(0.0, first), wait(10.0, ""), wait(20.0, second)]);
    assert_eq!(got, [both]);
    assert!(said(vec![wait(0.0, "")]).is_empty());
    let run = at(0.0, 9.0, "Bash", "cargo build > /tmp/a.log 2>&1 &");
    let on_it = at(
        10.0,
        20.0,
        "Bash",
        "tail --pid=$(fuser /tmp/a.log) -f /dev/null",
    );
    let built = "waiting for an earlier command to end: compiling a trial copy of the code";
    assert_eq!(said(vec![run, on_it]), [built]);
}
// THE GM, 2026-12-30, of "40.1 s: only waiting" and "sleeping till something else ended": "I have no idea what any of this means, but it sounds bad".
// Catches a wait on the page that does not say what it waited for, and the machine's figures of one builder given as the task's.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_wait_on_the_page_names_its_run_and_the_machine_is_told_by_builder() {
    let answers = Answers::from([("c0".to_owned(), ("running in background".to_owned(), false))]);
    let one = Call {
        id: "c0".to_owned(),
        ..at(0.0, 5.0, "Bash", "cargo build")
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 20.0,
            ..Turn::default()
        }],
        calls: vec![one, at(10.0, 20.0, "Bash", "tail --pid=3 -f /dev/null")],
    };
    let mut teller = parts::Teller::new(true, &answers);
    let told = story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new()));
    let said: Vec<String> = told.iter().map(|s| heading(s, &teller.steps(s))).collect();
    let waited = "waiting for an earlier command to end: compiling a trial copy of the code";
    assert_eq!(said, ["compiling a trial copy of the code", waited]);
    let w = known();
    let machine = machine::Machine::read(&w.common(), (0.0, f64::from(u32::MAX)));
    let from = secs(T0);
    let (first, second) = ((from - 15.0, from + 5.0), (from + 35.0, from + 45.0));
    let got = machine.told((first.0, second.1), &[first, second]);
    assert_eq!(got["cores"], "22");
    let want = json!(["programs", {"all": "15", "builders": ["10", "20"]}]);
    assert_eq!(got["each"][0], want);
    let mut data = words::sample("");
    data["machine"] = got;
    let said = words::Files::default().report("", data);
    let want = "* 15 programs at a time ran or waited to run on average, on 22 cores (builder 1: 10, builder 2: 20)";
    assert!(said.contains(want), "{said}");
}

// S3108's plan review: S2457's hand-in, asked by the builder's own script, was told as "going through the history", and the task as handed in in 0 s.
// Catches a script told by a word of its text and not by the makes that it asks for; its hand-in told as other work; and a later command
// told as a hand-in that began before it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_hand_in_by_a_script_is_told_as_one() {
    let wrote = "cat > /tmp/handin.sh <<'E'\nset -e\nmake builder-checks\nmake builder-done T=S1 GUARD='git grep says so'\nE\nbash /tmp/handin.sh";
    let calls = vec![
        at(10.0, 20.0, "Bash", wrote),
        at(30.0, 40.0, "Bash", "python3 /tmp/x.py"),
    ];
    let scripts = calls::scripts(&calls);
    assert_eq!(
        why::why(&calls[0], (&scripts, &Helps::new())),
        "running a script of its own (`handin.sh`)"
    );
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 50.0,
            ..Turn::default()
        }],
        calls: calls.clone(),
    };
    let step = |a: f64, b: f64| Step {
        span: (a, b),
        step: "commit".to_owned(),
        make: "builder-done".to_owned(),
        run: Some(7),
        ..Step::default()
    };
    // it goes on past its call
    let steps = [step(12.0, 19.0), step(19.0, 33.0)];
    let told = story::stretches(&agent, &steps.each_ref(), &[], (&scripts, &Helps::new()));
    let kinds: Vec<(Kind, f64)> = told.iter().map(|s| (s.kind, s.secs())).collect();
    assert_eq!(
        kinds,
        [
            (Kind::HandIn, 20.0),
            (Kind::Own, 20.0),
            (Kind::Report, 10.0)
        ]
    );
}

// Catches the stretches of a coverage run told as unaccounted for (F538.T23).
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_coverage_run_s_gaps_are_named() {
    use super::super::names::gap;
    assert_eq!(gap("cover-build", "cover-run"), Some("starting the tests"));
    assert_eq!(
        gap("cover-run", "times-kept"),
        Some("reading the coverage reports")
    );
    assert_eq!(gap("cover-read", "green-tree"), Some("ending the checks"));
}

// THE GM, 2026-12-30 (S3124): "can you make the long lines easier to read", of some 40 lines that told a short gap by quoting the steps on its two
// sides.
// Catches a gap told by its neighbors, one that comes back with no name, a long one given the name of what takes a moment, and one over a
// second lost among the short.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_gap_says_what_the_time_went_on_or_that_nothing_does() {
    let step = |a: f64, b: f64, step: &str| Step {
        span: (a, b),
        step: step.to_owned(),
        make: "rust-test".to_owned(),
        ..Step::default()
    };
    let steps = [
        step(1.0, 2.0, "run-start"),
        step(3.0, 4.0, "times-back"),
        step(5.0, 6.0, "kept-read"),
        step(7.0, 8.0, "unwired"),
        step(8.5, 9.0, "format"),
        step(11.0, 12.0, "green-tree"),
        step(30.0, 31.0, "tool-start"),
        step(33.0, 34.0, "times-back"),
        step(34.5, 35.0, "slot-tell"),
        step(35.5, 36.0, "build"),
        step(36.5, 37.0, "test"),
        step(37.5, 38.0, "green-tree"),
        step(38.5, 39.0, "run-keep"),
        // another run in the same command
        step(39.5, 40.0, "run-start"),
    ];
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 60.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 60.0, "Bash", "make rust-test; make rust-test")],
    };
    let steps: Vec<&Step> = steps.iter().collect();
    let told = story::stretches(&agent, &steps, &[], (&Scripts::new(), &Helps::new()));
    let mut out = String::new();
    rows(&mut out, 0, (&told[0].rows, &told[0].sides), &told[0]);
    let out = whole::shown(&out);
    for line in [
        // before the first step, and after `run-start`
        "2.0 s: starting the `make` command",
        // before the first look at the crates
        "1.0 s: finding the crates to compile or test",
        // the start of the tool, a second of it logged
        "3.0 s: starting the project's checking tool",
        "0.5 s: working out what must be compiled",
        "0.5 s: starting the tests",
        "0.5 s: ending the checks",
        "0.5 s: ending the `make` command",
        // 18 s before the tool's start and 20 s after the last step are longer than either takes
        "20.0 s: unaccounted for",
        "18.0 s: unaccounted for",
        "2.0 s: unaccounted for",
        "2.5 s: unaccounted for, in 4 places",
    ] {
        assert!(out.contains(&format!("* {line}\n")), "{line}: {out}");
    }
    assert!(!out.contains(['"', '@']), "{out}");
    let all = told[0].secs();
    let logged: f64 = steps.iter().map(|s| s.secs()).sum();
    assert_eq!((told[0].unnamed, told[0].unknown), (all - logged, 42.5));
}

// Catches the steps of a make that a script asked for told as running beside the script (S2457's hand-in, 22 steps so), of one that a script
// no call wrote started, or that its own lines hand a program; the script's time between two of its makes told as a gap of the log; and a
// run of the script before it, still going, told as a part of what came after.
// Asserts TASK_USAGE_LOGGED.ttt_together_stands_together.
#[expect(clippy::float_cmp, reason = "exact figures of a fixture")]
#[test]
fn the_steps_of_a_make_that_a_script_started_are_its_parts() {
    let step = |a: f64, b: f64, run: u64, make: &str| Step {
        span: (a, b),
        step: "test".to_owned(),
        make: make.to_owned(),
        run: Some(run),
        ..Step::default()
    };
    // of one call, the time of its steps, whether a group stands in it, and what the command itself is told by
    let told = |wrote: &str, command: &str, steps: &[Step]| {
        let calls = vec![at(0.0, 1.0, "Bash", wrote), at(10.0, 40.0, "Bash", command)];
        let agent = Agent {
            head: Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: vec![Turn {
                to: 40.0,
                ..Turn::default()
            }],
            calls: calls.clone(),
        };
        let steps: Vec<&Step> = steps.iter().collect();
        let scripts = calls::scripts(&calls);
        let all = story::stretches(&agent, &steps, &[], (&scripts, &Helps::new()));
        let last = all.iter().rfind(|s| s.secs() >= 30.0).unwrap();
        let tests = last.rows.get("running the tests").copied();
        let own: f64 = last
            .rows
            .iter()
            .filter(|r| r.0.contains("x.sh"))
            .map(|r| r.1)
            .sum();
        (tests.unwrap_or(0.0), last.sides.len(), own, last.unnamed)
    };
    let two = [
        step(12.0, 20.0, 1, "rust-test"),
        // a moment between two steps of one run is no time of the script
        step(21.0, 25.0, 1, "rust-test"),
        Step {
            step: "run-start".to_owned(),
            ..step(30.0, 30.5, 2, "rust-test")
        },
        step(30.5, 38.5, 2, "rust-test"),
    ];
    let x = "cat > /tmp/x.sh <<'E'\nm() { make rust-test CRATE=$1; }\nm a\nm b\nE\n";
    let y = "cat > /tmp/y.sh <<'E'\nbash /tmp/x.sh\nbash /tmp/y.sh\nE\n";
    let part = (20.0, 0, 8.5, 1.0);
    assert_eq!(told(x, "timeout 170 bash /tmp/x.sh", &two), part);
    // a script that it does not hold, by when the run began
    assert_eq!(told("ls", "bash /tmp/x.sh", &two), part);
    // one that another ran
    let (tests, sides, _, unnamed) = told(&format!("{x}{y}"), "bash /tmp/y.sh", &two);
    assert_eq!((tests, sides, unnamed), (20.0, 0, 1.0));
    // a program that reads its text from the command
    let handed = "python3 - <<'E'\nrun(['make', 'rust-test'])\nE";
    let (tests, sides, _, _) = told("ls", handed, &two);
    assert_eq!((tests, sides), (20.0, 0));
    // a step that names no make is of the run that asked
    let nameless = [step(12.0, 20.0, 1, "")];
    assert_eq!(told(x, "bash /tmp/x.sh", &nameless).0, 8.0);

    // what the script did not start ran beside it
    let beside = (0.0, 1, 30.0, 0.0);
    let waits = "timeout 9 perf wait --pid=$(pgrep -f /tmp/x.sh)";
    assert_eq!(told(x, waits, &two).0, 0.0);
    let other = [step(12.0, 20.0, 1, "decide")];
    assert_eq!(told(x, "bash /tmp/x.sh", &other), beside);
    let earlier = [
        step(5.0, 6.0, 1, "rust-test"),
        step(12.0, 20.0, 1, "rust-test"),
    ];
    assert_eq!(told("ls", "bash /tmp/x.sh", &earlier), beside);
    // a tool of ours that a command ran, its build under the launcher's own make; and the line of a whole make over that build
    let built = [
        step(12.0, 20.0, 1, ""),
        step(20.0, 28.0, 2, "rust-tool-cache"),
    ];
    let (tests, sides, _, _) = told("ls", "time ./karo-gate.sh measure", &built);
    assert_eq!((tests, sides), (16.0, 0));
    let whole = [
        Step {
            step: "run".to_owned(),
            ..step(11.0, 39.0, 1, "ttt")
        },
        step(12.0, 20.0, 1, "ttt"),
    ];
    let (tests, sides, _, _) = told("ls", "make ttt", &whole);
    assert_eq!((tests, sides), (8.0, 0));
}

// Catches a command's logged start told as running beside the other program of its `make` that ran before it (13 groups of 2026-12-30T17:30Z
// to 20:30Z), also where the two read the start of that `make` some milliseconds apart; and a step of another run, or one that went on
// past the start, or the launcher of another `make`, taken for a part of it.
// Asserts TASK_USAGE_LOGGED.ttt_together_stands_together.
#[test]
fn a_command_s_start_holds_what_its_make_ran_before_it() {
    let step = |a: f64, b: f64, run: u64, step: &str| Step {
        span: (a, b),
        step: step.to_owned(),
        make: "decide".to_owned(),
        run: Some(run),
        ..Step::default()
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 40.0,
            ..Turn::default()
        }],
        calls: vec![at(10.0, 40.0, "Bash", "make decide T=S1")],
    };
    let groups = |steps: &[Step]| {
        let steps: Vec<&Step> = steps.iter().collect();
        let none = calls::scripts(&[]);
        let all = story::stretches(&agent, &steps, &[], (&none, &Helps::new()));
        all.iter().map(|s| s.sides.len()).sum::<usize>()
    };
    let read = step(20.0, 40.0, 1, "decide:read");
    for began in [11.0, 11.01] {
        let start = step(began, 20.0, 1, "decide:start");
        assert_eq!(
            groups(&[step(11.0, 18.0, 1, "run"), start, read.clone()]),
            0
        );
        // the one line of a longer program over that of a shorter one
        let longer = step(began, 39.0, 1, "run");
        assert_eq!(groups(&[step(11.0, 18.0, 1, "run"), longer]), 0);
    }
    // the lines of the launcher, which name no run: one before the start by its own clock, and one that ended as the start began
    let nameless = |a, b, name: &str| Step {
        run: None,
        ..step(a, b, 1, name)
    };
    let start = step(11.0, 20.0, 1, "decide:start");
    let ran = nameless(10.5, 11.009, "run-start");
    let made = nameless(11.009, 12.0, "make-start");
    assert_eq!(groups(&[ran, made, start.clone()]), 0);
    let other = Step {
        make: "rust-test".to_owned(),
        ..nameless(12.0, 13.0, "make-start")
    };
    assert_eq!(groups(&[start.clone(), other]), 1);
    for apart in [step(12.0, 18.0, 2, "run"), step(12.0, 28.0, 1, "test")] {
        assert_eq!(groups(&[start.clone(), apart]), 1);
    }
}

// S3121: what a fresh reader of the page did not understand, each by what stood there.
// Catches a guard's refusal quoted as the hook wrote it, tests stopped or unneeded told as tests that none reaches, a wait's row that names
// no command, a file by a session's id, and a step that opens its command told as one that waits for it.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_line_that_a_reader_did_not_understand_says_what_happened() {
    let check = "make builder-checks CRATE=x";
    let mut calls = Vec::new();
    let mut answers = Answers::new();
    let refused = "PreToolUse:Bash hook error: [x karo-hook PreToolUse]: BLOCKED (builder-confine): a builder writes only in its tree";
    for (n, (text, red)) in (0_u32..).zip([
        (refused, true),
        ("builder-checks: stopped before compiling - no test has run; mend every red above", false),
        ("rust-checks: no test picked, and nothing built: nothing that the 3 crate(s) named read has moved since", false),
        ("rust-checks: no test reaches it", false),
    ]) {
        let from = f64::from(n) * 20.0 + 10.0;
        let mut one = at(from, from + 10.0, "Bash", check);
        one.id = format!("c{n}");
        answers.insert(one.id.clone(), (text.to_owned(), red));
        calls.push(one);
    }
    calls.push(at(90.0, 100.0, "Bash", "tail --pid=3 -f /dev/null"));
    let notes_on = "/karo/.git/karo-handoffs/S1-0a.md";
    calls.push(at(110.0, 111.0, "Write", notes_on));
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 120.0,
            ..Turn::default()
        }],
        calls,
    };
    let told = story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new()));
    let mut out = String::new();
    for s in &told {
        notes(&mut out, 0, s, &answers);
    }
    let out = whole::shown(&out);
    assert_eq!(
        out.lines().collect::<Vec<_>>(),
        [
            "* `make builder-checks` never ran, the guard `builder-confine` refused it: a builder writes only in its tree",
            "* `make builder-checks`: no test ran, a check before the tests found a fault",
            "* `make builder-checks`: no test ran, this code was tested before",
            "* `make builder-checks`: no test ran, none reaches the change",
        ]
    );
    let mut wait = told.iter().find(|s| s.kind == Kind::Wait).unwrap().clone();
    assert_eq!(wait.shown(calls::earlier()), calls::earlier());
    let timing = "waiting for an earlier command to end: timing it";
    wait.waited = Some(timing.to_owned());
    assert_eq!(wait.shown(calls::earlier()), timing);
    let wrote = |s: &Stretch| {
        s.rows
            .contains_key("the model writing the notes for the next builder")
    };
    assert!(told.iter().any(wrote), "{told:?}");
    assert_eq!(
        short::asked("ttt", &Helps::new()),
        "running a report of the builders' time and cost ('make ttt')"
    );
    // `true` stands in a command for its exit code alone
    let idle = at(0.0, 20.0, "Bash", "true; /x/after2 --list");
    assert_eq!(calls::on_page(&idle, "why"), "why (`after2`)");
    assert_eq!(
        calls::on_page(&at(0.0, 20.0, "Bash", "timeout 9 true"), "why"),
        "why"
    );
    // of the steps that a page lists as bound, the first of its command waits for nothing
    assert_eq!(waits("decide:start", "decide"), Waits::For(""));
}
