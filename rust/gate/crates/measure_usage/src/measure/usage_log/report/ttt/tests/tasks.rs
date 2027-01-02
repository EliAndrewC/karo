// The report of whole tasks: its table, each builder, what it lacks and says so of, the page it is, and few tasks told by number.

use super::*;

// Catches a second told twice or lost, a row called other, a compile taken for reading, a crate fetched told as compiled, a gap with no place,
// a step of another run added to the one it ran beside, and a turn or a step that could go with others not told.
// Would catch too a second that the cache's span over the build alone covers told as the cache's start or stop (S3502).
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_task_is_told_from_start_to_end_with_every_second_in_its_place() {
    let got = known().full(&some_sizes);
    let want = "\
2 min 30 s: F494.T1 (2 crates changed; 30 lines of code in 3 files, 40 of tests in 4 files, 5 other)

The task, as it was filed:

> a tool, made faster: and more words

What it took:

* 10 turns of the model: 9 of the task's builders, told below, and 1 of the reviewers they started
* 3.00 million tokens
* 1.00 points of the week's usage limit, of 100
* 2 compiles
* 4 crates compiled
* 1 crate taken ready-made from the shared cache
* 1 test run
* 15 programs at a time ran or waited to run on average, on 22 cores
* 10.0 GB of memory was in use on average
* 30% of the time some program waited for the processor
* 0.5% of the time every program waited for the disk
* the processor ran at 1.5 GHz

What happened, in order:

* **18.0 s: reading the task and the code** (3 turns)
  * 9.0 s: reading and searching files
  * 9.0 s: the model working out what to read, and writing the commands
* **1 min 27 s: first version of the change, then compiling and running 12 tests** (2 turns, 1 compile, 1 test run)
  * 27.0 s: first version of the change
    * 22.0 s: the model writing a.rs
    * 4.0 s: the model writing the edits
    * 1.0 s: saving the edits
  * 1 min 0 s: compiling and running 12 tests
    * 1 min 0 s, side by side:
      * 1 min 0 s: the builder's own steps, one after another, at the same time as what stands below them:
        * 30.0 s: compiling
        * 8.0 s: running the tests
        * 5.0 s: unaccounted for
        * 5.0 s: waiting for a turn to compile (only so many compiles run at once)
        * 3.0 s: saving this command's result, to reuse if it is run again on unchanged code
        * 2.0 s: saving the edits and starting the `make` command
        * 2.0 s: starting the `make` command
        * 2.0 s: starting the tests
        * 2.0 s: the command's output going back to the model
        * 1.0 s: checking for a saved result of this same command on unchanged code
      * 2.0 s: formatting
    * `make rust-test`: 12 tests ran
* **23.0 s: compiling the code (it found faults)** (1 turn, 1 compile)
  * 20.0 s, side by side:
    * 20.0 s: the builder's own steps, one after another, at the same time as what stands below them:
      * 10.0 s: compiling
      * 4.0 s, side by side:
        * 3.0 s: looking for Rust files that nothing uses
        * 2.0 s: formatting
      * 3.0 s: the command's output going back to the model
      * 2.0 s: starting the `make` command
      * 1.0 s: unaccounted for
    * 10.0 s: the agent `plan-review`, 1 turn in all
  * 3.0 s: the model writing the command that starts the tests or checks
  * `make builder-checks` came back red after 20.0 s: FAILED: one test
* **4.0 s: running the project's checks (this code was tested before, so no test ran)** (1 turn)
  * 2.0 s: running `make builder-checks`, its part `part`
  * 2.0 s: the model writing the command that starts the tests or checks
  * `make builder-checks`: no test ran, this code was tested before
* **8.0 s: handing in** (1 turn)
  * 3.0 s: applying the change to the newest staging code
  * 3.0 s: committing
  * 2.0 s: the model writing the commit message and the command that hands in
  * `make builder-done` was cut off at its time limit after 6.0 s; its check went on
* **10.0 s: telling the scheduler and the session how it went** (1 turn)
  * 10.0 s, side by side:
    * 10.0 s: the model telling the scheduler and the session how it went
    * 2.0 s: starting the program that promotes staging to develop

Turns that could have been one with the turn before, in one command: 2 of 7 (by rule: they use nothing that its answer first showed)

* turn 3: reading `other.md`; it could have gone with the turn before
* turn 5: running tests; it could have gone with the turn before
* the others could not go with the turn before:
  * turn 2: reading `one_file.md`; it waited for a name that the turn before first showed
  * turn 4: writing a.rs; it waited for what it had read
  * turn 6: running the checks; it waited for the end of `make rust-test`
  * turn 7: running the checks; it waited for the answer of `make builder-checks`, which had failed
  * turn 8: handing in; it waited for the end of `make builder-checks`

Steps inside one command that ran one at a time, and could have run at the same time as others (each added up over the builder's commands):

* 1.0 s: formatting
* 2.0 s: looking for Rust files that nothing uses
* the others could not, for each needs what comes before it:
  * 3.0 s, waits for the check that the task may be handed in: applying the change to the newest staging code
";
    let told = section(&got, "2 min 30 s: F494.T1");
    assert!(told.starts_with(want), "{told}");
    assert!(told.contains(
        "\n  * 2.0 s, what it waits for is not known: running `make builder-checks`, its part `part`\n"
    ));
    assert!(!told.contains("other categor") && !told.contains(": other"));
    // of 150 s, 6 in the first check and 6 in the second
    assert!(got.ends_with(
        "\nTime that no step logged, known only by what came before and after it: 12.7% of these tasks' time, 19.0 s, of which 6.0 s is unaccounted for.\n"
    ));
}

// Catches one task's figure in another's column, a needless row lost, and a task with no transcript told as one that
// compiled nothing.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_table_has_a_column_for_each_of_few_tasks_and_names_what_it_lacks() {
    let w = known();
    let got = w.full(&some_sizes);
    for want in [
        "# The time, turns and tokens of the 3 tasks finished 2026-12-18T14:00:00Z to 2026-12-19T14:00:00Z\n",
        "in no figure below (`make usage-fill`): F494.T3.\n",
        "are of the tasks whose builder's transcript is found, 1 of 2.\n",
        "| each task | F494.T1 | F494.T2 |\n|---|---|---|\n| time | 2 min 30 s | 9 min 0 s |\n",
        "| tokens, millions | 3.00 | 6.00 |\n| points of the week's usage limit, of 100 | 1.00 | 2.00 |\n| compiles | 2 | - |\n",
        "| crates compiled, a crate twice counted twice | 4 | - |\n| crates taken ready-made from the shared cache | 1 | - |\n",
        "| handing in | 8.0 s | - |\n| reading and writing code | 45.0 s | - |\n",
        "| lines of code changed | 30 | - |\n| files of code changed | 3 | - |\n| lines of tests changed | 40 | - |\n| files of tests changed | 4 | - |\n| lines changed that are not code, documents mostly | 5 | - |\n",
        "| NEEDED AGAIN: crates compiled again, a library that they use having changed | 3 | - |\n| NEEDED AGAIN: time compiling crates for that reason, each crate's own added up | 9.0 s |",
        "| NEEDLESS: crates compiled again in the same tree, they and every library under them unchanged | 1 | - |\n| NEEDLESS: time compiling them again, each crate's own added up | 35.0 s |",
        "not found in the shared cache (at least) | 2 | - |\n| NEEDLESS: time compiling what another builder had compiled, each crate's own added up | 0.5 s |",
        "## 2 min 30 s: F494.T1 (",
        "## 9 min 0 s: F494.T2 (its commits not found)\n\nWhat it took:\n\n* 5 turns of the model\n* 6.00 million tokens\n* 2.00 points of the week's usage limit, of 100\n\n\
         No transcript of its builder is found, so it cannot be told.\n",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
    // no build in the logs: no needless row
    put(&w.common().join("karo-events/494.jsonl"), "");
    let got = w.full(&some_sizes);
    assert!(
        got.contains("| crates changed | 2 | - |")
            && !got.contains("| compiles |")
            && !got.contains("NEEDLESS")
    );
    assert!(!got.contains("NEEDED AGAIN"));
}

// Catches a task that two builders worked told as one, a clock that does not fit the log's with no word of it, and a check whose tests
// are guessed.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn each_builder_of_a_task_is_told_and_what_is_not_known_is_said() {
    let got = two_builders().full(&no_sizes);
    let told = section(&got, "1 min 52 s: F494.T4 (its commits not found)");
    for want in [
        "\n* how busy the machine was: no sample of it was kept\n\nWhat happened",
        "\nBuilder 1, 32.0 s:\n\n* **20.0 s: sending the plan to its review** (1 turn)\n  * 10.0 s: the model writing to the reviewer, and reading its answer\n  * 10.0 s, side by side:\n    * 10.0 s: running a script of its own (`x.py`)\n    * 2.0 s: starting the reviewer\n",
        "* **12.0 s: filing tasks for what it found and left** (1 turn)\n  * 10.0 s: the model writing the titles of the tasks it files\n  * 2.0 s: filing a task (`make task-add`)\n",
        "\nBuilder 2, 1 min 20 s, taking over from builder 1, which had filled its context, 1 min 8 s after it ended (time that no figure counts):\n\n* **10.0 s: writing the documents: the model writing a.md** (2 turns)\n",
        "* **15.0 s: waiting for an earlier command to end** (1 turn)\n  * 10.0 s: the model writing a command that waits for an earlier one to end\n  * 5.0 s: waiting for an earlier command to end\n",
        "  * 10.0 s: waiting for the plan review\n",
        "  * `make static`: tests ran; its output does not say how many\n",
        "  * `make hooks-test`: no test ran; its output does not say why\n",
        "  * 2.0 s: the model telling the scheduler and the session how it went\n  * 1.0 s: saving the edits\n",
        "  * 3.0 s: the model writing how it went, for the scheduler and the session, and the command that hands in\n",
        "in one command: 0 of 1 (by rule: they use nothing that its answer first showed)\n\n* the others could not go with the turn before:\n  * turn 2: filing a task; it waited for the end of the command before\n",
    ] {
        assert!(told.contains(want), "{want}\n{told}");
    }
    assert!(!told.contains("`make quick`:"), "{told}");
}

// Catches a stretch of time that holds no task, or that runs backward, answered with a table of nothing; and a failure told as a report.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn what_cannot_be_told_is_said_with_its_reason() {
    let w = World::new(&["T1"], &[]);
    let got = w.ask(&[], &no_sizes);
    assert!(
        got.code == 0
            && got
                .stdout
                .ends_with("(`make usage-fill`): F494.T1.\n\nNo task to tell.\n")
    );
    let (now, early) = (utc(NOW), utc(NOW - 9000));
    for (args, code, why) in [
        (&["--nope"][..], 2, "usage: karo-gate measure ttt "),
        (&["--since", "xh"], 1, "<N>h or an ISO time"),
        (&["--since", "soon"], 1, "Invalid isoformat"),
        (&["--until", "soon"], 1, "Invalid isoformat"),
        (
            &["--since", &now, "--until", &early],
            1,
            "is not before its end",
        ),
    ] {
        let got = w.ask(args, &no_sizes);
        assert_eq!((got.code, got.stdout.as_str()), (code, ""), "{args:?}");
        assert!(got.stderr.contains(why), "{}", got.stderr);
    }
    let got = known().ask(&[], &|_, _, _| Err("no git".to_owned()));
    assert_eq!((got.code, got.stderr.as_str()), (1, "ttt: no git\n"));
}

// Catches a page that loses a line of the report, shows its marks, or runs what a command's text holds; an old page kept; and a page that
// cannot be written told as one that was.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_full_report_is_a_page_the_short_one_names() {
    let text = "# A `b`\n\nwords & <c>\n\n| x | y |\n|---|---|\n| 1 | 2 |\n\n## T\n* **1 s: d** e\n  * f\n    * h\n* g\n";
    let page = page::html(text, &look::Look::default());
    let want = "</p>\n<h1>A <code>b</code></h1>\n<p>words &amp; &lt;c&gt;</p>\n<table>\n<tr><th>x</th><th>y</th></tr>\n<tr><td>1</td><td>2</td></tr>\n</table>\n\
        <h2>T</h2>\n<ul>\n<li><b><span class=\"t t2\">1 s</span>: d</b> e</li>\n<ul>\n<li>f</li>\n<ul>\n<li>h</li>\n</ul>\n</ul>\n<li>g</li>\n</ul>\n</body>\n</html>\n";
    assert!(page.ends_with(want), "{page}");
    let w = known();
    let old = w.common().join("karo-ttt-pages/old.html");
    put(&old, "x");
    let long_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(30 * 86_400);
    let file = std::fs::File::options().write(true).open(&old).unwrap();
    file.set_modified(long_ago).unwrap();
    let said = w.ask(&[], &some_sizes).stdout;
    let at = said.trim_end().rsplit("file://").next().unwrap();
    let page = std::fs::read_to_string(at).unwrap();
    assert!(page.contains("<h2><span class=\"t t4\">2 min 30 s</span>: F494.T1") && !old.exists());
    std::fs::remove_dir_all(w.common().join("karo-ttt-pages")).unwrap();
    put(&w.common().join("karo-ttt-pages"), "a file");
    let said = w.ask(&[], &some_sizes).stdout;
    assert!(said.contains("every step told: not written, "), "{said}");
}

// THE FAULT OF 2026-12-29 (S3017): the log's line of F532.T48 lacked its first builder, 1 h 6 min, and the report laid that to idle time.
// Catches a task whose line in the log lacks a builder ranked and told with no word of it.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn work_that_the_usage_log_lacks_is_said() {
    let w = World::new(&["T1"], &[line_of(NOW - 700, "494", &["T1"], 1.0, 1)]);
    w.transcript("s1.jsonl", &known_case());
    let got = w.full(&no_sizes);
    for want in [
        "too low by it: F494.T1 (1 min 30 s).\n",
        "| time | 2 min 30 s |",
        "## 2 min 30 s: F494.T1 (",
        "NOT ALL OF IT IS IN THE USAGE LOG: its builders' own clocks, told below, come to 2 min 30 s, 1 min 30 s more than",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
    assert!(!got.contains("lay idle"));
    let whole = known().full(&no_sizes);
    assert!(!whole.contains("lacks work") && !whole.contains("NOT ALL"));
}

// The report in short and in full of the first `n` of four tasks, each shorter than the one before it.
fn told_of(n: usize) -> (String, String) {
    let ids = &["T1", "T2", "T3", "T4"][..n];
    let minutes = [40.0, 30.0, 20.0, 10.0];
    let line = |(id, m): (&&str, f64)| line_of(NOW - 700, "494", &[id], m, 1_000_000);
    let log: Vec<Value> = ids.iter().zip(minutes).map(line).collect();
    let w = World::new(ids, &log);
    (w.ask(&["--lists"], &no_sizes).stdout, w.full(&no_sizes))
}

fn heads(text: &str) -> Vec<String> {
    let of = text.lines().filter_map(|l| l.strip_prefix("## "));
    of.map(str::to_owned).collect()
}

// THE GM, 2026-12-30: "in cases where we have fewer than 4 things, the TTT report shouldn't list both e.g. `10th percentile, median` in the header
// and shouldn't show the same data in multiple columns".
// Catches a rank or a repeated figure among 1, 2 or 3 tasks, one of them not told, and the ranks lost from 4 on.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn one_or_two_tasks_are_told_by_number_and_not_by_rank() {
    told_by_number(1, "| each task | F494.T1 |", "39m: F494.T1 (");
    told_by_number(2, "| each task | F494.T2 | F494.T1 |", "29m: F494.T2 (");
}

// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn three_tasks_are_told_by_number_and_not_by_rank() {
    let columns = "| each task | F494.T3 | F494.T2 | F494.T1 |";
    told_by_number(3, columns, "19m: F494.T3 (");
}

// Of `n` tasks the table has `columns`, and the first task told begins with `first`.
fn told_by_number(n: usize, columns: &str, first: &str) {
    let finished = format!("the {n} task{} finished", if n == 1 { "" } else { "s" });
    let (short, full) = told_of(n);
    for text in [&short, &full] {
        let headed = text.contains(&format!("\n\n{columns}\n"));
        assert!(text.contains(&finished) && headed, "{text}");
        assert_eq!(heads(text).len(), n, "{text}");
        for rank in [
            "percentile",
            "median",
            "middle",
            "slowest",
            "greatest",
            "ranked",
        ] {
            assert!(!text.contains(rank), "{rank}\n{text}");
        }
    }
    assert!(heads(&short)[0].starts_with(first), "{short}");
    // nothing of steps none of whose transcripts is found
    assert!(!short.contains("What stood out"), "{short}");
}

// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn four_tasks_are_told_by_rank() {
    let (short, full) = told_of(4);
    for text in [&short, &full] {
        assert!(text
            .contains("| each task | 10th percentile | middle | 90th percentile | greatest |\n"));
        assert!(text.contains("Each row is ranked by itself, so a column is not one task."));
    }
    let held = short.contains("| time | 9m | 19m | 39m | 39m |\n");
    assert!(held, "{short}");
    let ranks = [
        "9m: F494.T4, 10th percentile (",
        "19m: F494.T3, median (",
        "39m: F494.T1, 90th percentile, and the slowest (",
    ];
    for (head, rank) in heads(&short).iter().zip(ranks) {
        assert!(head.starts_with(rank), "{head}");
    }
    let first = "\n## 9 min 0 s: F494.T4, 10th percentile (";
    assert!(full.contains(first), "{full}");
    let stood_out =
        "\nWhat stood out: the slowest task took 2.1 times the median.\n\nTime that no step logged";
    assert!(short.contains(stood_out), "{short}");
}

// Catches a run of two crates' tests counted as two, a compile whose every crate the shared cache had ready counted as one, and two runs that
// carry no number taken for the same.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_compile_and_a_test_run_are_each_counted_once_where_they_began() {
    let step = |at: f64, step: &str, run: Option<u64>, compiled: u64, hits: u64| Step {
        span: (at, at + 1.0),
        step: step.to_owned(),
        run,
        compiled,
        hits,
        ..Step::default()
    };
    let steps = [
        step(1.0, "build", Some(1), 3, 0),
        step(1.0, "shared-build", Some(1), 0, 2),
        step(2.0, "test", Some(1), 0, 0),
        step(3.0, "test", Some(1), 0, 0),
        step(4.0, "build", Some(2), 2, 0),
        step(4.0, "shared-build", Some(2), 0, 2),
        step(5.0, "test", None, 0, 0),
        step(6.0, "test", None, 0, 0),
    ];
    let mut told: Vec<(f64, u64, u64)> = made(&steps.iter().collect::<Vec<_>>())
        .into_iter()
        .map(|(at, m)| (at, m.compiles, m.tests))
        .collect();
    told.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(told, [(1.0, 1, 0), (2.0, 0, 1), (5.0, 0, 1), (6.0, 0, 1)]);
}

// Catches an evening's times told with nothing that says the processor was held to half its speed (2026-12-31, 8:00 to 11:20 PM), on the page, on the
// screen or where no task was done.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn the_processor_s_speed_temperature_and_cap_stand_near_the_top() {
    let w = known();
    let at = (NOW / HOUR_S - 3) * HOUR_S;
    let line = |n: u64| {
        let (ghz, temp, cap) = [(1.4, 81.0, 25.0), (0.6, 82.0, 17.5)][usize::from(n >= 60)];
        json!({"utc": utc(at + 60 * n), "load1": 9.0, "cpu_ghz": ghz, "cpu_temp_c": temp, "cpu_limit_w": cap}).to_string() + "\n"
    };
    let file = w.common().join(samples::DIR).join(samples::FILE);
    put(&file, &(0..120).map(line).collect::<String>());
    let whole = "The processor, at the mean of 2.0 h: 1.00 GHz, 82 C, power cap 21.2 W; 1.0 h at a cap of 20 W or less.";
    let [one, two, three] = [0, 1, 2].map(|n| utc(at + n * HOUR_S));
    let fast = format!("{one} to {two}: 1.40 GHz, 81 C, power cap 25.0 W");
    let slow = format!("{two} to {three}: 0.60 GHz, 82 C, power cap 17.5 W");
    let made = w.made(&no_sizes);
    let (page, screen) = (made.full.unwrap(), made.short);
    let listed = format!("Z\n\n{whole}\n\n* {fast}\n* {slow}\n\nA line");
    assert!(page.contains(&listed), "{page}");
    let inline = format!("Z\n\n{whole} {fast}; {slow}.\n\n");
    assert!(screen.contains(&inline), "{screen}");
    put(&file, "");
    let none = "The processor: no sample of its speed, temperature and power cap was kept.";
    let idle = World::new(&["T3"], &[]).made(&no_sizes).short;
    assert!(w.full(&no_sizes).contains(none) && idle.contains(none));
}

// Catches a task's many coverage runs passing unseen: not named on the screen, on the page or in its checklist; a refused run or a run
// of another task counted; a task within what it owes named.
// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
#[test]
fn a_task_with_more_coverage_runs_than_it_owes_is_named() {
    let w = known();
    let run =
        |task: &str, refused: bool| format!("{}\n", json!({"task": task, "refused": refused}));
    let log = [
        run("494 T1", false).repeat(19),
        run("494 T1", true),
        run("494 T2", false).repeat(3),
        run("", false).repeat(5),
    ]
    .concat();
    put(&w.common().join("karo-events/cover-runs.jsonl"), &log);
    let got = w.made(&some_sizes);
    let page = whole::shown(&got.full.unwrap());
    let named = "F494.T1, 19.";
    assert!(
        page.contains(named) && !page.contains("F494.T2, "),
        "{page}"
    );
    assert_eq!(
        got.lines.matches("coverage runs, more than the 3").count(),
        1,
        "{}",
        got.lines
    );
    assert!(got.lines.contains("; 19 coverage runs"), "{}", got.lines);
    assert!(
        got.short
            .contains("- coverage runs: 19, more than the 3 it owes"),
        "{}",
        got.short
    );
}

// Would catch the slowest task left out where no rank falls on it, a help cut short in a line left cut, the words' own check silent of a
// tree it passes, and a note of a template that does not read left off the report.
// SLOW: a whole report of twelve tasks, asked three times
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_slowest_of_many_is_told_and_a_cut_help_is_given_whole() {
    let ids: Vec<String> = (1..=12).map(|n| format!("T{n}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let minutes = (1..=12).rev().map(|m| f64::from(m) * 3.0);
    let line = |(id, m): (&&str, f64)| line_of(NOW - 700, "494", &[id], m, 1_000_000);
    let log: Vec<Value> = ids.iter().zip(minutes).map(line).collect();
    let w = World::new(&ids, &log);
    let short = w.ask(&["--lists"], &no_sizes).stdout;
    assert!(short.contains("the slowest"), "{short}");
    put_in(&w.dir.join("root"), ".settings/ttt/words.toml", "[broken\n");
    let noted = w.ask(&["--lists"], &no_sizes).stdout;
    assert!(noted.contains("does not read"), "{noted}");
    let root = w.dir.join("root").display().to_string();
    let checked = cli_of(&["--check", "--root", &root]);
    assert!(checked.stderr.contains("ttt: "), "{checked:?}");
    let row = format!(
        "{{\"utc\": \"{}\", \"event\": \"take\", \"builders\": 2}}\n",
        karo_os::iso::utc(NOW - 600)
    );
    put_in(&w.dir.join("root"), ".git/builder-pool.log", &row);
    let told = w.ask(&["--lists"], &no_sizes);
    assert_eq!(told.code, 0, "{told:?}");
}

// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_target_s_help_cut_in_a_line_is_kept_whole_behind_it() {
    let help = "measuring the whole of every program that the machine runs while a long build is at work beside them";
    let cut = crate::measure::usage_log::report::ttt::calls::short(help, short::NAME);
    let line = super::super::words::put(
        "commands",
        "unknown-make-help",
        &[("make", &"x"), ("help", &cut.as_str())],
    );
    let helps = names::Helps::from([("x".to_owned(), help.to_owned())]);
    let out = with_helps(line.clone(), &helps);
    assert_ne!(out, line);
}

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_session_s_agent_has_no_tree_and_a_task_known_in_part_is_named_as_lacking() {
    let other = crate::measure::usage_log::read::Agent {
        head: crate::measure::usage_log::read::Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: Vec::new(),
        calls: Vec::new(),
    };
    assert_eq!(tree_of(&other), "");
    let task = crate::measure::usage_log::report::Task {
        name: "9 T1".to_owned(),
        key: String::new(),
        mem: None,
        size: None,
        kind: String::new(),
        mends: Vec::new(),
        known: crate::measure::usage_log::report::Known::Totals,
        sum: Default::default(),
    };
    assert_eq!(
        lacking_of(&["9 T2".to_owned()], &[task]),
        ["F9.T2", "F9.T1"]
    );
}

// Would catch a turn that only read said to be something else, and a red call's words lost where no line of it names a fault.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_reading_turn_and_a_red_answer_of_no_known_words_are_told() {
    let turn = |t: f64| Turn {
        at: t,
        to: t + 5.0,
        ..Turn::default()
    };
    let call = |t: f64, id: &str, command: &str| Call {
        id: id.to_owned(),
        ..at(t + 1.0, t + 2.0, "Bash", command)
    };
    let agent = Agent {
        head: crate::measure::usage_log::read::Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![turn(0.0), turn(10.0)],
        calls: vec![call(0.0, "a", "ls"), call(10.0, "b", "ls")],
    };
    let turns = story::turns(&agent, &Answers::new(), &Default::default());
    assert_eq!(turns.len(), 1, "{turns:?}");
    let red = Answers::from([("m".to_owned(), ("Exit code 2\nboom".to_owned(), true))]);
    let mut stretch = story::Stretch::new(Kind::Check, (0.0, 9.0));
    stretch.calls = vec![call(0.0, "m", "make builder-checks")];
    let mut out = String::new();
    super::super::told::notes(&mut out, 0, &stretch, &red);
    assert!(out.contains("boom"), "{out}");
}

// Would catch an edit made beside a `make` told by another purpose than its command.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn an_edit_beside_a_make_is_said_to_be_by_command() {
    let command = "perl -pi -e s/a/b/ src/a.rs; make rust-test CRATE=rust/gate/crates/plan";
    let agent = Agent {
        head: crate::measure::usage_log::read::Head::Other,
        kind: String::new(),
        sid: String::new(),
        turns: vec![Turn::default()],
        calls: vec![at(1.0, 60.0, "Bash", command)],
    };
    let step = Step {
        span: (2.0, 50.0),
        step: "test".to_owned(),
        make: "rust-test".to_owned(),
        ..Step::default()
    };
    let told = story::stretches(&agent, &[&step], &[], (&Scripts::new(), &Helps::new()));
    let all = format!("{:?}", told.iter().map(|s| &s.rows).collect::<Vec<_>>());
    let by = super::super::words::said("purposes", "by-command");
    assert!(all.contains(by), "{by}: {all}");
}
