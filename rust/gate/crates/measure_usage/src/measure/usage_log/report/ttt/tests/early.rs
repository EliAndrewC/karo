// Would catch: a task whose clock begins at its builder's first word; its brief or its start told in the first step of the builder, or as `0 turns`; a
// second builder's brief told as time that no figure counts; and the usage log said to lack work that it never had.

use super::*;

// `w` with briefs of the tree b2, each from and to so many seconds from T0.
fn briefed(w: &World, each: &[(i64, i64)]) {
    let when = |s: i64| utc(T0.checked_add_signed(s).unwrap());
    let pool = |(from, _): &(i64, i64)| json!({"utc": when(from + 1), "event": "brief", "tree": "/t/b2", "detail": "494 T1"});
    let runs = each.iter().map(|(from, to)| {
        json!({"ev": "Phase", "sid": "runner", "step": "run", "make": "builder-brief", "t0": when(*from), "t1": when(*to), "t": when(*to)})
    });
    let lines = |all: Vec<Value>| -> String { all.iter().map(|l| format!("{l}\n")).collect() };
    put(
        &w.common().join("builder-pool.log"),
        &lines(each.iter().map(pool).collect()),
    );
    put(
        &w.common().join("karo-events/other.jsonl"),
        &lines(runs.collect()),
    );
}

// What `full` tells of the task `name`.
fn task<'a>(full: &'a str, name: &str) -> &'a str {
    let each = full.split("\n## ").skip(1);
    let own = each.filter(|t| t.lines().next().unwrap().contains(name));
    own.last().unwrap()
}

const BRIEF: &str =
    "preparing the task: its working folder made ready, the builder's instructions written";
const START: &str = "starting the builder, up to its first word";

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_task_begins_with_its_brief_and_its_start() {
    let w = known();
    briefed(&w, &[(-9, -2)]);
    let made = w.made(&no_sizes);
    let marked = made.full.unwrap();
    let full = whole::shown(&marked);
    let own = task(&full, "T1");
    assert!(own.starts_with("2 min 39 s"), "{own}");
    let head = format!(
        "* **7.0 s: {BRIEF}** (before the model began)\n* **2.0 s: {START}** (before the model began)\n* **"
    );
    let first = own.split_once("What happened, in order:").unwrap().1;
    assert!(first.trim_start().starts_with(&head), "{first}");
    // the first step of its builder's own stands as it was
    let first = "* **18.0 s: reading the task and the code** (3 turns)";
    assert!(own.contains(first), "{own}");
    let lists = whole::shown(&made.short);
    let head = format!(
        "- **7s, before the model began: {BRIEF}**\n- **2s, before the model began: {START}**\n"
    );
    assert!(lists.contains(&head), "{lists}");
    let text = text::form(&marked, "x", ("", true)).unwrap();
    assert!(
        text.contains(&format!("\n1. 7.0s: {BRIEF}\n2. 2.0s: {START}\n3. ")),
        "{text}"
    );
}

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn each_builder_of_a_task_has_its_own() {
    let w = two_builders();
    // 1 min 8 s lie between the two builders, 20 s of them the second's brief and start
    briefed(&w, &[(-5, -1), (80, 98)]);
    let full = w.full(&no_sizes);
    let own = task(&full, "T4");
    assert_eq!(own.matches(BRIEF).count(), 2, "{own}");
    assert!(own.contains("48.0 s after it ended"), "{own}");
}

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_usage_log_that_starts_at_the_first_word_lacks_nothing() {
    let log = [line_of(NOW - 700, "494", &["T1"], 2.5, 1_500_000)];
    let w = World::new(&["T1"], &log);
    w.transcript("s1.jsonl", &known_case());
    briefed(&w, &[(-9, -2)]);
    let full = w.full(&no_sizes);
    assert!(
        task(&full, "T1").starts_with("2 min 39 s") && !full.contains("USAGE LOG:"),
        "{full}"
    );
}
