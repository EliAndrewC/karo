// The steps of a task in bullets: every one told, in order, side by side where they ran so, their seconds and turns adding up.

use super::super::told::rows;
use super::*;

// Catches a builder's stretches that do not come to its clock, over calls that overlap, and an hour told in seconds.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_stretches_add_up_to_the_builder_s_clock() {
    let at = |t0: f64, t1: Option<f64>, command: &str| Call {
        t0,
        t1,
        ..call("Bash", command)
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            from: 0.0,
            at: 1.0,
            to: 95.0,
            ..Turn::default()
        }],
        calls: vec![
            at(9.0, Some(20.0), "make quick"),
            at(3.0, Some(4.5), "ls"),
            at(12.0, Some(31.0), "ls"),
            at(40.0, None, "ls"),
        ],
    };
    let step = |a: f64, b: f64, step: &str| Step {
        span: (a, b),
        step: step.to_owned(),
        make: "quick".to_owned(),
        ..Step::default()
    };
    let steps = [
        step(8.0, 15.0, "build"),
        step(11.0, 13.0, "slot-wait"),
        step(14.0, 33.0, "test"),
    ];
    let told = story::stretches(
        &agent,
        &steps.each_ref(),
        &[],
        (&Scripts::new(), &Helps::new()),
    );
    let all: f64 = told.iter().map(Stretch::secs).sum();
    let rows: f64 = told.iter().flat_map(|s| s.rows.values()).sum();
    let whole = (all - 95.0).abs() < 1e-9 && (rows - 95.0).abs() < 1e-9;
    assert!(whole, "{told:?}");
    assert!(steps::of(&steps::Steps::new(), &agent).is_empty());
    assert_eq!([59.96, 3700.0].map(clock), ["1 min 0 s", "1 h 1 min"]);
}

// Catches a short report in another form than the GM's: kinds added up across the task, a second lost, a command's text, tests not told.
// Catches too a list that does not say which turns and steps could have gone together, as those that the GM was shown on 2026-12-30.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered.
#[test]
fn a_task_is_told_in_bullets_in_the_order_things_happened() {
    let brief = known().ask(&[], &some_sizes).stdout;
    let lines = "\n- F494.T1 (a tool): 2 min 30 s\n- F494.T2: 9 min 0 s\n\nFor a model, never the page: make ttt TEXT=ttt.2026-12-18T140000Z-to-2026-12-19T140000Z\n\nThe report, every step told: file:///";
    let held = brief.contains(&lines.replace("- ", "* ")) && !brief.contains("What it took");
    assert!(held, "{brief}");
    let got = known().ask(&["--lists"], &some_sizes);
    assert_eq!((got.code, got.stderr.as_str()), (0, ""));
    let want = "\
## 2m 30s: F494.T1 (2 crates changed; 30 lines of code, 40 of tests, 5 other)

The task, as it was filed:

> a tool, made faster: and more words

What it took:

- 10 turns of the model: 9 of the task's builders, told below, and 1 of the reviewers they started
- 3.00 million tokens
- 1.00 points of the week's usage limit, of 100
- 2 compiles
- 4 crates compiled
- 1 crate taken ready-made from the shared cache
- 1 test run
- 15 programs at a time ran or waited to run on average, on 22 cores
- 10.0 GB of memory was in use on average
- 30% of the time some program waited for the processor
- 0.5% of the time every program waited for the disk
- the processor ran at 1.5 GHz

What happened, in order:

- **18s, 3 turns: reading the task and the code**
  - 9s: the model working out what to read
- **1m 27s, 2 turns, 1 compile, 1 test run: first version of the change, then compiling and running 12 tests**
  - 27s: first version of the change
  - 1m: compiling and running 12 tests
    - 30s: compiling
    - 5s: waiting for a turn to compile
- **23s, 1 turn, 1 compile: compiling the code (it found faults)**
  - 10s: compiling
  - 23s, side by side:
    - 23s: compiling the code (it found faults)
    - 10s: the plan review
- **4s, 1 turn: running the project's checks (this code was tested before, so no test ran)**
- **8s, 1 turn: handing in**
- **10s, 1 turn: telling the scheduler and the session how it went**

What could have gone together:

- turns that could have been one command with the turn before: 2 of 7
  - reading `other.md`
  - running tests
- small steps inside a command that could have run beside others: 2 of 10
  - 1s: formatting
  - 2s: looking for Rust files that nothing uses
- what each of the others had to wait for is on the page

## 9m: F494.T2 (its commits not found)

What it took:

- 5 turns of the model
- 6.00 million tokens
- 2.00 points of the week's usage limit, of 100

No transcript of its builder is found, so its steps cannot be told.

What stood out: the longest step told is 1m of F494.T1: compiling and running 12 tests.

Time that no step logged, known only by what came before and after it: 12.7% of these tasks' time, 19.0 s, of which 6.0 s is unaccounted for.

For a model, never the page: make ttt TEXT=ttt.2026-12-18T140000Z-to-2026-12-19T140000Z

The report, every step told: ";
    let told = section(&got.stdout, "2m 30s: F494.T1");
    let from = got.stdout.find("## 2m").unwrap();
    assert!(got.stdout[from..].starts_with(want), "{}", got.stdout);
    assert!(!told.contains(": other"));
    let two = two_builders().ask(&["--lists"], &no_sizes).stdout;
    let told = section(&two, "1m 52s: F494.T4 (its commits not found)\n");
    let told = told.split_once("What happened, in order:\n\n").unwrap().1;
    let want = "\
- **20s, 1 turn: sending the plan to its review**
- **12s, 1 turn: filing tasks for what it found and left**

Second builder takes over, 1m 8s later: the first had filled its context.

- **10s, 2 turns: writing the documents**
- **15s, 1 turn: waiting for an earlier command to end**
- **15s, 1 turn: waiting for the plan review**
";
    assert!(told.starts_with(want), "{told}");
    // both builders' in one
    let want = "
What could have gone together:

- turns that could have been one command with the turn before: 3 of 9
  - handing in
  - waiting for an earlier command to end
  - writing a.md, a.rs
- small steps inside a command that could have run beside others: 0 of 1
- what each of the others had to wait for is on the page
";
    assert!(told.contains(want), "{told}");
    let seventh = short::handover(6, 0.0, false, &mut words::Files::default());
    assert_eq!(seventh, "\n7th builder takes over, 0s later.\n\n");
}

// THE GM ON THE REPORT BEFORE THIS ONE, 2026-12-30 (S3083): "It puts too much on each individual bullet point" and "I actually do want to see
// steps under 10 seconds!" Catches a short step dropped or laid into its neighbor, two different ones in one bullet, a run asked for again
// after it was cut off told as two, and a wait given the words of a sentence beside it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[expect(clippy::float_cmp, reason = "exact figures of a fixture")]
#[test]
fn each_step_is_a_bullet_however_short() {
    let calls = [
        at(0.0, 0.4, "Edit", "src/a.rs"),
        at(0.4, 100.0, "Bash", "make quick"),
        at(100.0, 103.0, "Bash", "make quick"),
        at(103.0, 104.0, "Bash", "make guard-messages"),
        at(104.0, 106.0, "Bash", "make guard-messages"),
        at(106.0, 109.0, "Bash", "cargo build"),
        at(106.5, 108.5, "Bash", "python3 /tmp/z.py"),
        at(109.0, 111.0, "Edit", "/tmp/x"),
        at(111.0, 113.0, "Edit", "docs/process/A/b.md"),
        at(113.0, 115.0, "Bash", "P=$(pgrep -f '[c]allgrind-out'); [ -n \"$P\" ] && timeout 9 tail --pid=$P; for i in 1; do ls; done"),
        at(115.0, 116.0, "Bash", "bash /tmp/other.sh"),
        at(116.0, 119.0, "Bash", "bash /tmp/go.sh"),
        at(119.0, 121.0, "Bash", "tail --pid=$(pgrep -f '[g]o.sh') -f /dev/null"),
        at(121.0, 123.0, "Bash", "tail --pid=$(pgrep -f '[n]one.sh') -f /dev/null"),
    ];
    let calls: Vec<Call> = (0..)
        .zip(calls)
        .map(|(n, c)| Call {
            id: format!("c{n}"),
            said: "Restoring them comes first.".to_owned(),
            ..c
        })
        .collect();
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 125.0,
            ..Turn::default()
        }],
        calls,
    };
    let answers = Answers::from([
        (
            "c1".to_owned(),
            ("it was stopped, its check goes on".to_owned(), true),
        ),
        ("c2".to_owned(), ("9 passed".to_owned(), false)),
    ]);
    let told = |handed: bool| {
        let mut teller = parts::Teller::new(true, &answers);
        teller.next(handed);
        let mut out = Vec::new();
        for s in story::stretches(&agent, &[], &[], (&Scripts::new(), &Helps::new())) {
            for step in teller.steps(&s) {
                parts::Part::add(&mut out, step);
            }
        }
        out
    };
    let all = told(false);
    let said: Vec<String> = all
        .iter()
        .map(|p| format!("{} {}", fixed(p.secs, 1), p.words()))
        .collect();
    let want = [
        "0.4 first version of the change",
        "102.6 running 9 tests",
        "3.0 looking which of the guards' messages need a review",
        "3.0 compiling a trial copy of the code",
        "2.0 writing a script of its own",
        "2.0 updating the process records",
        "2.0 waiting for a profiler started earlier to end",
        "1.0 running a script of its own (`other.sh`)",
        "5.0 running a script of its own (`go.sh`)",
        "2.0 waiting for an earlier command to end",
        "2.0 telling the scheduler and the session how it went",
    ];
    assert_eq!(said, want);
    assert_eq!(all[3].beside["running a script of its own (`z.py`)"], 2.0);
    let last = told(true).last().unwrap().words();
    assert_eq!(
        last,
        "the last message of this builder, before another takes over"
    );
}

// Catches a gap that nothing tells shown in the short lists with when it began behind its words (S3509), and two gaps of one step told as two
// lines, or as none where each alone is too short for one.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_gaps_of_a_hand_in_are_one_line_without_when_they_began() {
    let step = |a: f64, b: f64, step: &str| Step {
        span: (a, b),
        step: step.to_owned(),
        make: "builder-done".to_owned(),
        ..Step::default()
    };
    // nothing logged from 2 to 8 and from 10 to 13
    let steps = [
        step(0.0, 2.0, "format"),
        step(8.0, 10.0, "unwired"),
        step(13.0, 20.0, "base"),
    ];
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 20.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 20.0, "Bash", "make builder-done T=S1 F=standalone")],
    };
    let steps: Vec<&Step> = steps.iter().collect();
    let told = story::stretches(&agent, &steps, &[], (&Scripts::new(), &Helps::new()));
    let rows = told[0].rows.keys().filter(|r| story::is_gap(r));
    assert_eq!(rows.count(), 2);
    let answers = Answers::new();
    let part = parts::Teller::new(true, &answers).steps(&told[0]).remove(0);
    assert_eq!(part.kind, calls::Kind::HandIn);
    let under = short::parts(&part, "20s");
    let want = [
        "- 9s: unaccounted for",
        "- 7s: applying the change to the newest staging code",
    ];
    assert_eq!(under, want);
}

// THE FAULT OF 2026-12-30 (S3083): S3017's second bullet said "the report and the final message" before its first version.
// Catches work before the change told as the final message, and an agent beside a step told by its turns.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_report_opened_before_the_change_is_no_final_message() {
    let agent = |kind: &str, calls: Vec<Call>| Agent {
        head: Head::Other,
        kind: kind.to_owned(),
        sid: String::new(),
        turns: vec![Turn {
            to: 50.0,
            ..Turn::default()
        }],
        calls,
    };
    let builder = agent(
        "",
        vec![
            at(10.0, 20.0, "Write", "/karo/.git/karo-reports/x.md"),
            at(30.0, 40.0, "Edit", "src/a.rs"),
        ],
    );
    let helper = agent("helper", Vec::new());
    let answers = Answers::new();
    let mut teller = parts::Teller::new(true, &answers);
    let words = (&Scripts::new(), &Helps::new());
    let told = story::stretches(&builder, &[], &[&helper], words);
    let told: Vec<parts::Part> = told.iter().flat_map(|s| teller.steps(s)).collect();
    let said: Vec<String> = told.iter().map(parts::Part::words).collect();
    let want = [
        "reading more of the code",
        "first version of the change",
        "telling the scheduler and the session how it went",
    ];
    assert_eq!(said, want);
    let under = short::parts(&told[0], "20s");
    assert_eq!(
        under,
        [
            "- 20s, side by side:",
            "  - 20s: reading more of the code",
            "  - 20s: another agent, helper"
        ]
    );
}

// The whole seconds of a duration as the short report says it.
fn whole_seconds(said: &str) -> u64 {
    let each = said.split(' ').map(|p| {
        let (n, unit) = p.split_at(p.len() - 1);
        n.parse::<u64>().unwrap()
            * [("s", 1), ("m", 60), ("h", 3600)]
                .iter()
                .find(|u| u.0 == unit)
                .unwrap()
                .1
    });
    each.sum()
}

// A task of `n` stretches of each of five kinds in turn, each command's own text too long for any line.
fn a_long_task(n: u32) -> Vec<Call> {
    let mut calls = Vec::new();
    for i in 0..n {
        let from = f64::from(i) * 100.0;
        let script = format!("python3 /tmp/{}.py", "a_long_name".repeat(20));
        calls.push(at(from + 1.0, from + 21.4, "Bash", &script));
        calls.push(at(
            from + 30.0,
            from + 31.0,
            "Edit",
            &format!("src/{}.rs", "b".repeat(200)),
        ));
        calls.push(at(
            from + 32.0,
            from + 60.0 + f64::from(i % 7),
            "Bash",
            "make quick",
        ));
        calls.push(at(from + 68.0, from + 80.0, "Bash", "sleep 12"));
        calls.push(at(from + 81.0, from + 99.0, "Bash", "make odd-tool"));
    }
    calls
}

// Catches a step left out of a long task, bullets that do not come to the task's time, and a command's
// text on the screen.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn however_long_the_tasks_every_step_is_told_and_they_add_up() {
    // each of 30 steps
    const ROUNDS: u32 = 6;
    let ids = ["T1", "T2", "T3", "T4", "T5"];
    let line =
        |(n, id): (u32, &&str)| line_of(NOW - 700, "494", &[id], 50.0 + f64::from(n), 1_000_000);
    let log: Vec<Value> = (0..).zip(&ids).map(line).collect();
    let w = World::new(&ids, &log);
    for (n, id) in ids.iter().enumerate() {
        let mut rows = vec![brief_at(T0, "494", id)];
        for (i, c) in a_long_task(ROUNDS).iter().enumerate() {
            let key = if c.tool == "Bash" {
                "command"
            } else {
                "file_path"
            };
            let input = json!({key: c.command});
            let one = (format!("c{i}"), c.tool.clone(), input);
            rows.push(turn(
                fixed(c.t0, 0).parse().unwrap(),
                &format!("m{i}"),
                &[one],
            ));
            rows.push(got(
                fixed(c.t1.unwrap(), 0).parse().unwrap(),
                &format!("c{i}"),
                "4 passed",
            ));
        }
        w.transcript(&format!("s{n}.jsonl"), &rows.join("\n"));
    }
    let said = w.ask(&["--lists"], &some_sizes).stdout;
    // a script's name is cut as any name is
    assert!(!said.contains(&"a_long_name".repeat(6)), "{said}");
    let mut told = 0;
    let steps = ROUNDS as usize * 5;
    for task in said.split("\n## ").skip(1) {
        let bullets: Vec<&str> = task
            .lines()
            .filter_map(|l| l.strip_prefix("- **"))
            .collect();
        let sum: u64 = bullets
            .iter()
            .map(|b| b.split_once(", ").unwrap().0.trim_start_matches("under "))
            .map(whole_seconds)
            .sum();
        let head = task.lines().next().unwrap().split(", ").next().unwrap();
        let head = head.split(": ").next().unwrap();
        assert_eq!(sum, whole_seconds(head), "{task}");
        // each command of it was a turn of its own, and each bullet says the one it took
        let one = |b: &&&str| b.contains(", 1 turn: ");
        assert_eq!(bullets.iter().filter(one).count(), steps, "{task}");
        // each round has its script, its edit, its check, its wait and its odd tool
        assert_eq!(bullets.len(), steps, "{task}");
        assert!(!task.lines().any(|l| l.contains(" other ")), "{task}");
        told += 1;
    }
    // the 90th percentile of five is the slowest, told once
    assert_eq!(told, 3, "{said}");
}

// THE USER, 2026-12-30: "the whole point is to be able to see where the time goes", of a run of 5-second steps whose turns no bullet told (S3101).
// Catches a turn told on no step or on two, and a step of a turn already told given one of its own.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn every_turn_is_told_on_one_step() {
    let turn = |from: f64, at: f64| Turn {
        from,
        at,
        to: at,
        ..Turn::default()
    };
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        // a read and an edit, a script and a check in one command, and the last words
        turns: vec![
            turn(0.0, 4.0),
            turn(5.0, 9.0),
            turn(10.0, 14.0),
            turn(40.0, 45.0),
        ],
        calls: vec![
            at(4.0, 5.0, "Read", "src/a.rs"),
            at(9.0, 10.0, "Edit", "src/a.rs"),
            at(14.0, 40.0, "Bash", "./go.sh; make rust-test"),
        ],
    };
    let step = Step {
        span: (24.0, 39.9),
        step: "test".to_owned(),
        make: "rust-test".to_owned(),
        ..Step::default()
    };
    let told = story::stretches(&agent, &[&step], &[], (&Scripts::new(), &Helps::new()));
    let answers = Answers::new();
    let mut teller = parts::Teller::new(true, &answers);
    let all = told.iter().flat_map(|s| teller.steps(s));
    let got: Vec<(usize, String)> = all.map(|p| (p.turns, p.words())).collect();
    let want = [
        (1, "reading the task and the code"),
        (1, "first version of the change"),
        (1, "running a script (`go.sh`)"),
        (0, "running the project's checks"),
        (1, "telling the scheduler and the session how it went"),
    ];
    assert_eq!(got, want.map(|w| (w.0, w.1.to_owned())));
}

// THE GM, 2026-12-30: "I'd like to see parallel items show up as subbullets" and of a line of several small steps "Similarly, these should be
// subbullets".
// Catches steps that overlapped told as if one came after the other, a second of theirs told in the group and again beside it, a step that
// ran alone laid to the group, two runs of one name at once told as one, a run told as a part of
// another because it lies wholly inside its time, a part of a step told as if beside it, two steps in
// a row told as side by side, two groups of the same steps told as two, and a short step with no bullet.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_together_stands_together.
#[test]
fn what_ran_side_by_side_is_one_group_and_each_short_step_a_bullet() {
    let step = |a: f64, b: f64, step: &str| Step {
        span: (a, b),
        step: step.to_owned(),
        make: "quick".to_owned(),
        ..Step::default()
    };
    let tested = |a: f64, b: f64, of: &str| Step {
        crates: vec![of.to_owned()],
        ..step(a, b, "test")
    };
    let steps = [
        step(0.0, 0.03, "base"),
        step(0.03, 0.5, "run-start"),
        // three that overlap in a chain, then two of them again
        step(1.0, 3.0, "format"),
        step(2.0, 5.0, "reach-pick"),
        step(4.0, 6.0, "unwired"),
        step(6.0, 7.0, "format"),
        step(8.0, 10.0, "format"),
        step(9.0, 12.0, "reach-pick"),
        step(13.0, 14.0, "format"),
        step(13.5, 15.0, "reach-pick"),
        // two of one name, and two of one name and one crate
        tested(16.0, 18.0, "rust/lane"),
        tested(17.0, 19.0, "rust/plan"),
        tested(19.0, 20.0, "rust/lane"),
        tested(19.5, 22.0, "rust/lane"),
        step(22.0, 40.0, "build"),
        // one whole inside another's time: of one name, and of two
        tested(40.0, 50.0, "rust/lane"),
        tested(42.0, 44.0, "rust/plan"),
        step(46.0, 47.0, "green-tree"),
        // a part of a step, by its name or by what it waits for
        step(50.0, 59.0, "check"),
        step(51.0, 52.0, "slot-wait"),
        step(53.0, 54.0, "check:md-size"),
        // one after another, the second's start written a thousandth early
        step(58.999, 60.0, "unwired"),
    ];
    let agent = Agent {
        head: Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn {
            to: 60.0,
            ..Turn::default()
        }],
        calls: vec![at(0.0, 60.0, "Bash", "make quick")],
    };
    let steps: Vec<&Step> = steps.iter().collect();
    let told = story::stretches(&agent, &steps, &[], (&Scripts::new(), &Helps::new()));
    assert_eq!(told.len(), 1);
    let mut out = String::new();
    rows(&mut out, 1, (&told[0].rows, &told[0].sides), &told[0]);
    let want = "  * 18.0 s: compiling
  * 10.0 s, side by side:
    * 10.0 s: running the tests of lane
    * 2.0 s: running the tests of plan
    * 1.0 s: recording which version of the files is being checked
  * 7.0 s: compiling the crates that use the changed code
  * 6.0 s, side by side:
    * 4.5 s: working out which tests the change affects
    * 3.0 s: formatting
  * 5.0 s, side by side:
    * 3.0 s: working out which tests the change affects
    * 2.0 s: formatting
    * 2.0 s: looking for Rust files that nothing uses
  * 3.0 s, side by side:
    * 2.0 s: running the tests of lane
    * 2.0 s: running the tests of plan
  * 3.0 s, side by side:
    * 2.5 s: running the tests of lane (2 of 2)
    * 1.0 s: running the tests of lane (1 of 2)
  * 2.0 s: unaccounted for, in 2 places
  * 1.0 s: looking for Rust files that nothing uses
  * 1.0 s: checking that no document is too long
  * 1.0 s: formatting
  * 1.0 s: starting the tests
  * 1.0 s: waiting for a turn to compile (only so many compiles run at once)
  * 0.5 s: starting the `make` command
  * 0.5 s: checking for a saved result of this same command on unchanged code
  * under 0.1 s: finding the commit to compare the change against
";
    assert_eq!(whole::shown(&out), want);
}

// Catches a group whose own part is one row told a level too deep, one whose own part is itself a group with a member lost, and a run beside
// two steps in a row told twice.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_run_beside_a_step_stands_at_its_level() {
    let agent = |kind: &str, calls: Vec<Call>| Agent {
        head: Head::Other,
        kind: kind.to_owned(),
        sid: String::new(),
        turns: vec![Turn {
            to: 50.0,
            ..Turn::default()
        }],
        calls,
    };
    let builder = agent(
        "",
        vec![
            at(0.0, 50.0, "Bash", "python3 /tmp/x.py"),
            at(0.0, 9.0, "Agent", ""),
        ],
    );
    let of = |others: &[&Agent]| {
        let told = story::stretches(&builder, &[], others, (&Scripts::new(), &Helps::new()));
        let mut out = String::new();
        for s in &told {
            rows(&mut out, 0, (&s.rows, &s.sides), s);
        }
        whole::shown(&out)
    };
    let head = "* 50.0 s, side by side:\n";
    let own = "  * 50.0 s: running a script of its own (`x.py`)\n";
    let sent = "  * 9.0 s: starting the reviewer\n";
    assert_eq!(of(&[]), format!("{head}{own}{sent}"));
    let helper = agent("helper", Vec::new());
    let beside = "  * 50.0 s: the agent `helper`, 1 turn in all\n";
    assert_eq!(of(&[&helper]), format!("{head}{own}{beside}{sent}"));
}

// THE GM, 2026-12-30 (S3108), of `2.1 s: check run (0 turns)`: "how would it be 0 turns?" and of the page: "lines like `keeping its output for that` are
// confusing even when reading the bulleted items above and below".
// Catches a step of no turn on either report, turns that do not come to the total, a make's step whose name nobody wrote, and a title cut.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn each_step_has_a_turn_a_name_and_the_turns_add_up() {
    let known = known();
    let (page, lists) = (
        known.full(&some_sizes),
        known.ask(&["--lists"], &some_sizes).stdout,
    );
    let all = |text: &str, from: &str, what: &str| -> usize {
        let one = section(text, from).lines().filter(|l| l.contains("**"));
        let said = one.map(|l| {
            assert!(!l.contains(" 0 turns") && !l.contains("same turn"), "{l}");
            let words: Vec<&str> = l.split([' ', '(']).collect();
            assert!(words.iter().any(|w| w.starts_with("turn")), "{l}");
            let at = words
                .iter()
                .position(|w| w.trim_matches(|c| "s,):".contains(c)) == what);
            at.map_or(0, |at| {
                words[..at]
                    .iter()
                    .rev()
                    .find_map(|w| w.parse::<usize>().ok())
                    .unwrap()
            })
        });
        said.sum()
    };
    let (on_page, listed) = ("2 min 30 s: F494", "2m 30s: F494");
    // `compile` alone: `compiling` is a title's word
    for (what, n) in [("turn", 9), ("compile", 2), ("run", 1)] {
        let got = (all(&page, on_page, what), all(&lists, listed, what));
        assert_eq!(got, (n, n), "{what}");
    }
    for whole in ["2 compiles", "1 test run"] {
        let held = section(&lists, listed).contains(&format!("\n- {whole}\n"));
        assert!(held, "{whole}");
    }
    let titles = "\n> a tool, made faster: and more words\n";
    assert!(page.contains(titles) && lists.contains(titles));
    assert_eq!(ids_of("F532.T48,T49"), ["F532.T48", "F532.T49"]);
    assert_eq!(ids_of("S1,S2"), ["S1", "S2"]);
    let whole = page::link(Path::new("/karo/.git/a.html"));
    assert_eq!(whole, "file:///home/eli/l7r/karo/.git/a.html");
    let other = page::link(Path::new("/diagram/.git/a.html"));
    assert_eq!(other, "file:///home/eli/l7r/diagram/.git/a.html");
    assert_eq!(
        page::link(Path::new("/elsewhere/a.html")),
        "file:///elsewhere/a.html"
    );
    // the first step stands with the next where no turn began in it
    assert_eq!(
        by_turn(vec![0, 2, 0, 1], |n| Some(*n)),
        [vec![0, 2, 0], vec![1]]
    );
    // every step that a make's own code names
    let gate = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let named = [
        "crates/measure_time",
        "crates/plan",
        "crates/split",
        "crates/task_add",
        "programs/common",
    ];
    let mut dirs: Vec<PathBuf> = named.iter().map(|d| gate.join(d).join("src")).collect();
    let mut found = 0;
    while let Some(dir) = dirs.pop() {
        for at in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if at.is_dir() {
                dirs.push(at);
                continue;
            }
            let text = std::fs::read_to_string(at).unwrap_or_default();
            for step in text.split("steps::at(\"").skip(1) {
                let step = step.split('"').next().unwrap();
                let said = name(step, step.split(':').next().unwrap());
                assert!(!said.contains("its part"), "{step}: {said}");
                found += 1;
            }
        }
    }
    assert!(found > 20, "{found}");
}
