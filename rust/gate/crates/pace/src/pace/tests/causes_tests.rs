// PROCESS: `FILE_LINE_CAP.over_bar_refused`
// What a look counts of a finished task's builds, commits and rows: the night's causes and the work done again for nothing.

use super::*;

// Catches a crate that the change needed counted as waste, one that it did not need counted as its own, and a cause of the night not named.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_night_s_two_causes_are_named_and_the_change_s_own_crates_are_not() {
    let w = World::new("pace-night");
    let commit = night(&w);
    let look = w.look(T0);
    let task = &look["tasks"][0];
    assert_eq!(
        (&task["task"], &task["commit"], &task["crates"]),
        (&json!("standalone S1"), &json!(commit), &json!(1))
    );
    // the section is no code
    assert_eq!(task["files"], 1);
    let f = figures(&look);
    // the guard crate's text was new to all, so its 90 s were due
    assert_eq!(f[NEW_TEXT], 90.0);
    assert!(line(&look).contains("others-new-text-s 90.0"));
    // the five that were compiled to their end, the outside crate among them
    assert_eq!(f[COMPILED], 5.0);
    assert!(line(&look).contains("compiled-crates 5.0"));
    assert_eq!((&f[MOVED], &f[KNOWN]), (&json!(70.0), &json!(70.0)));
    assert_eq!((&f[OPTIMIZED], &f[EACH]), (&json!(90.0), &json!(3.0)));
    assert_eq!((&f[TURNS], &f[PAPER]), (&json!(20.0), &json!(4.0)));
    assert_eq!(
        look["past"],
        json!({MOVED: 1, KNOWN: 1, OPTIMIZED: 1, EACH: 1})
    );
    let page = w.page(T0);
    for has in [
        "## optimized-s",
        "What it is; a change needs none, its limit is 30.",
        "- karo_guard: 90 s in 1 tasks; cargo's reasons: none: same 1",
        "- karo_guard: 60 s in 1 tasks; cargo's reasons: none: same 1",
        "- standalone S1 (",
        "): 3; 1 files, 1 crates changed, 1 code lines and 0 of tests",
        "- karo_text: 70 s in 1 tasks; cargo's reasons: DeclaredFeaturesChanged 1",
        "): 70; 1 files, 1 crates changed, 1 code lines and 0 of tests",
        "the oldest first: none yet",
    ] {
        assert!(page.contains(has), "{has}\n{page}");
    }
    assert!(!page.contains("karo_low") && !page.contains("## turns\n"));
}

// Catches work done again for nothing left uncounted, and an edit's own build taken for it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn what_was_done_again_for_nothing_is_counted_and_an_edit_s_build_is_not() {
    let w = World::new("pace-again");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("S1: low");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let own = |text: &str| json!({"units": [unit("karo_low", text, "opt 0", 5.0, "file")]});
    let s1 = ("S1", "b2");
    w.line(s1, "build", 1, &own("1"));
    // an edit, then the same text again, then a run that compiled nothing
    w.line(s1, "build", 2, &own("2"));
    w.line(s1, "build", 3, &own("2"));
    w.line(s1, "build", 4, &json!({"units": [], "code": 101}));
    w.line(s1, "test", 5, &json!({"code": 101}));
    w.line(s1, "slot-wait", 6, &json!({}));
    w.line(s1, "tool-build", 7, &json!({"rebuilt": ["karo-low"]}));
    w.line(s1, "tool-build", 8, &json!({"rebuilt": ["karo_text"]}));
    // neither the lane's tree nor another task's is its
    w.line(("S1", "check"), "test", 9, &json!({"code": 1}));
    w.line(("S2", "b2"), "test", 9, &json!({"code": 1}));
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    assert_eq!((of(TWICE), of(IDLE), of(TOOLS)), (1.0, 1.0, 1.0));
    assert_eq!((of(REDS), of(WAIT), of(MOVED)), (2.0, 60.0, 0.0));
}

// Catches a task of one feature given another's commit, a filing's subject, or the turns of a row that no builder made.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_is_given_its_own_commits_and_all_its_rows() {
    let w = World::new("pace-finished");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("503 T01: another feature's");
    w.file("rust/guard/src/lib.rs", "// one\n");
    w.commit("529 T01: its own");
    w.file("rust/guard/src/x.rs", "// one\n");
    let last = w.commit("529 T01 repair: its own too");
    git(&w.place.tree, &["branch", "staging"]).unwrap();
    w.finished("529-learn", "T01", "2026-12-26T07:10:00Z", 20);
    // a hand-in made again tells the whole again, and the row after it what came later
    w.finished("529-learn", "T01", "2026-12-26T07:20:00Z", 30);
    w.add("usage/usage.jsonl", &json!({"utc": "2026-12-26T07:25:00Z", "after": "2026-12-26T07:20:00Z", "feature": "529-learn", "tasks": ["T01"], "turns": 20, "parts": []}));
    w.add("usage/usage.jsonl", &json!({"utc": "2026-12-26T07:30:00Z", "feature": "x", "tasks": ["S5"], "turns": 2, "parts": []}));
    w.add(
        "usage/usage.jsonl",
        &json!({"utc": "2026-12-26T07:30:00Z", "percent": 4}),
    );
    let look = w.look(T0);
    assert_eq!(look["tasks"].as_array().unwrap().len(), 1);
    let task = &look["tasks"][0];
    assert_eq!((&task["commit"], &task["files"]), (&json!(last), &json!(2)));
    assert_eq!(figures(&look)[TURNS], 50.0);
    // it ran nothing, so it has its turns alone, and past their limit
    assert!(figures(&look)[MOVED].is_null());
    assert_eq!(look["past"], json!({TURNS: 1}));
    // the next look begins where this one ended, and with nothing past it has no page
    let next = w.look("2026-12-26T12:00:00Z");
    assert_eq!((&next["since"], &next["past"]), (&json!(T0), &json!({})));
    assert!(!page_of(&w.place.common, "2026-12-26T12:00:00Z").exists());
}

// Catches the look of 2026-12-27T22:19Z: a task's closing turns, logged after the look that counted it, taken for a finished task of their own.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn closing_turns_in_the_look_after_make_no_second_task() {
    let w = World::new("pace-closing");
    let seen = |utc: &str| {
        let look = w.look(utc);
        let tasks = look["tasks"].as_array().unwrap().len();
        (tasks, figures(&look)[TURNS].clone())
    };
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 40);
    assert_eq!(seen(T0), (1, json!(40.0)));
    let closing = json!({"utc": "2026-12-26T09:00:00Z", "after": "2026-12-26T07:50:00Z", "feature": "standalone", "tasks": ["S1"], "turns": 2, "parts": [{"type": "builder", "activity": {"hand-in": 2}}]});
    w.add("usage/usage.jsonl", &closing);
    w.finished("standalone", "S2", "2026-12-26T09:10:00Z", 50);
    assert_eq!(seen("2026-12-26T12:00:00Z"), (1, json!(50.0)));
}

// Catches the look of 2026-12-26T16:38Z: a run of many crates counted once a crate, a crate built again over a changed one below it called a repeat,
// and a tool's call that compiled nothing called a build.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_run_is_counted_once_and_a_crate_over_a_changed_one_is_due_again() {
    let w = World::new("pace-runs");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.file("rust/gate/top/src/lib.rs", "// one\n");
    w.commit("S1: low and top");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let s1 = ("S1", "b2");
    let built = |at: u32, run: u32, name: &str, text: &str| {
        let units = [unit(name, text, "opt 0", 5.0, "file")];
        w.line(s1, "build", at, &json!({"run": run, "units": units}));
    };
    built(1, 7, "karo_low", "1");
    built(2, 7, "karo_top", "1");
    // `low` is edited: `top` is due again, in the same run and on a line of its own
    built(3, 8, "karo_top", "1");
    built(4, 8, "karo_low", "2");
    built(5, 8, "karo_top", "1");
    // nothing is new: one run without an edit, two crates again from the same text
    built(6, 9, "karo_low", "2");
    built(7, 9, "karo_top", "1");
    // an edit of `low` taken back is an edit: both are due
    built(12, 12, "karo_low", "1");
    built(13, 12, "karo_top", "1");
    // two crates red in one run, and one in another
    for (at, run) in [(8, 10), (9, 10), (10, 11)] {
        w.line(s1, "test", at, &json!({"run": run, "code": 101}));
    }
    w.line(s1, "tool-build", 11, &json!({"rebuilt": []}));
    // a program that is not named as its crate is
    let program = [unit("karo_low", "2", "opt 0", 5.0, "none")];
    w.line(
        s1,
        "tool-build",
        14,
        &json!({"rebuilt": ["karo-rust"], "units": program}),
    );
    // an optimized build of a scratch copy, which tells no crate: its minute counts
    w.line(s1, "build", 15, &json!({"name": "placed-cargo-optimized"}));
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    assert_eq!(of(OPTIMIZED), 60.0);
    // line 3's `top` stood on the old `low` still
    assert_eq!((of(TWICE), of(IDLE)), (3.0, 1.0));
    assert_eq!((of(REDS), of(TOOLS)), (2.0, 0.0));
}

// Catches a program built again because a crate it stands on is the task's counted as none of its own (S90 of 2026-12-26: `archive` changed, and
// five builds of the programs over it counted), one that the launcher marked needless passed over, and a build line, whose reasons are a
// list, no longer read.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_program_over_a_changed_crate_is_the_task_s_own_and_one_beside_it_is_not() {
    let w = World::new("pace-tools");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("S1: low");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let s1 = ("S1", "b2");
    let tool = |at: u32, fields: &Value| w.line(s1, "tool-build", at, fields);
    let elsewhere = "newer: rust/guard/src/lib.rs";
    // told by a crate it lists, by the crate of a program of another name, and by the file alone
    tool(1, &json!({"rebuilt": ["karo_top"], "wide": elsewhere}));
    let program = [unit("karo_top", "1", "opt 0", 5.0, "none")];
    tool(
        2,
        &json!({"rebuilt": ["karo-rust"], "units": program, "wide": elsewhere}),
    );
    let low = "newer: rust/gate/low/src/lib.rs";
    tool(3, &json!({"rebuilt": ["karo-rust"], "wide": low}));
    // none of these is the task's: another crate's file, a crate below the changed one, a reason that names no file, and none
    tool(4, &json!({"rebuilt": ["karo_guard"], "wide": elsewhere}));
    tool(
        5,
        &json!({"rebuilt": ["karo_text"], "wide": "newer: rust/Cargo.lock"}),
    );
    tool(
        6,
        &json!({"rebuilt": ["karo-rust"], "wide": "a listed source is gone"}),
    );
    tool(7, &json!({"rebuilt": ["karo-rust"], "wide": null}));
    // the launcher had a kept build for it: the task's by its crates and counted, unless its builder gave a reason
    let marked = "own build asked (tool unchanged)";
    tool(9, &json!({"rebuilt": ["karo_top"], "kept_why": marked}));
    let reason = "own build asked (tool unchanged, built for: a timing)";
    tool(10, &json!({"rebuilt": ["karo_top"], "kept_why": reason}));
    let units = [unit("karo_low", "1", "opt 0", 5.0, "file")];
    w.line(s1, "build", 8, &json!({"units": units, "wide": ["a: b"]}));
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    assert!((of(TOOLS) - 5.0).abs() < 1e-9);
}

// Catches a crate the shared cache served counted as one compiled (S1506's run 1020049 of 2026-12-26: 29 served and no miss, read as 181 s), a
// run that was only served called a build, and a crate over a served one of a new text called a repeat.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_crate_the_cache_served_is_in_no_figure_and_its_text_still_counts() {
    let w = World::new("pace-served");
    w.file("rust/gate/top/src/lib.rs", "// one\n");
    w.commit("S1: top");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 20);
    let built = |at: u32, run: u32, crates: &[(&str, &str, bool)]| {
        let one = |(name, text, served): &(&str, &str, bool)| {
            let mut unit = unit(name, text, "opt 1", 5.0, "none");
            unit["served"] = json!(served);
            unit
        };
        let units: Vec<Value> = crates.iter().map(one).collect();
        let more = json!({"run": run, "units": units});
        w.line(("S1", "b2"), "build", at, &more);
    };
    // `low` usually takes less, and would raise the figure if it were in it
    let usual = [("karo_low", 1.0), ("karo_top", 2.0)];
    others(
        &w,
        &usual.map(|(c, secs)| unit(c, "z", "opt 1", secs, "none")),
    );
    built(1, 1, &[("karo_low", "1", true), ("karo_top", "1", false)]);
    // all served: no build at all
    built(2, 2, &[("karo_low", "1", true)]);
    // `low` moved below `top`, which is due again; no text of the task's own is new
    built(3, 3, &[("karo_low", "2", true), ("karo_top", "1", false)]);
    // the task's own text is new in a run all served, and compiled in the next
    built(4, 4, &[("karo_top", "2", true)]);
    built(5, 5, &[("karo_top", "2", false)]);
    let look = w.look(T0);
    let f = figures(&look);
    let of = |k: &str| f[k].as_f64().unwrap();
    assert_eq!((of(MOVED), of(KNOWN), of(OPTIMIZED)), (0.0, 0.0, 15.0));
    assert_eq!((of(EACH), of(TWICE), of(IDLE)), (2.5, 0.0, 1.0));
}

// Catches a small task named for the size of the one crate it tested (S1192's one build of `claims`, 57 s, on 2026-12-26), the library's time taken
// for its tests', a task's own slow builds taken for the usual, and a crate hardly built by others judged all the same.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_crate_is_held_against_its_own_usual_time() {
    let w = World::new("pace-usual");
    w.file("rust/gate/low/src/lib.rs", "// one\n");
    w.commit("S1: low");
    let tests = |secs: f64| {
        let mut unit = unit("karo_low", "1", "opt 0", secs, "none");
        unit["kind"] = json!("test-karo_low");
        unit
    };
    others(
        &w,
        &[unit("karo_low", "1", "opt 0", 2.0, "none"), tests(50.0)],
    );
    let task = |id: &str, tree: &str, units: &[Value]| {
        w.finished("standalone", id, "2026-12-26T07:50:00Z", 20);
        for (n, u) in (10..).zip(units) {
            w.line((id, tree), "build", n, &json!({"units": [u]}));
        }
    };
    task("S1", "b2", &[tests(60.0)]);
    // four builds of its own outnumber the three of others, and S1's
    let slow = [150.0, 150.0, 150.0, 150.0].map(tests);
    task("S2", "b3", &slow);
    task("S3", "b4", &[unit("karo_top", "1", "opt 0", 90.0, "none")]);
    let look = w.look(T0);
    let each: Vec<Value> = (0..3)
        .map(|n| look["tasks"][n]["figures"][EACH].clone())
        .collect();
    // S1's usual is the middle of 50, 50, 50 and S2's four; S2's that of 50, 50, 50 and 60
    assert_eq!(each, [json!(0.4), json!(3.0), Value::Null]);
    assert_eq!(look["past"][EACH], 1);
    // its mean is of the two that have it
    let mean = "A task, over those that have it: 1.7 now";
    assert!(w.page(T0).contains(mean) && line(&look).contains("crate-times-usual 1.7"));
}
