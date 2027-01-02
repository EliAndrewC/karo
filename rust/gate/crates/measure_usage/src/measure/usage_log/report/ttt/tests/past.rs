// A stretch that is over: what was begun since is read only where a task of the stretch was worked on again.

use std::time::{Duration, UNIX_EPOCH};

use super::*;
use karo_text::names::POOL_LOG;

const DAY_S: u64 = 86_400;

fn secs_of(at: u64) -> f64 {
    f64::from(u32::try_from(at).unwrap())
}

impl World {
    // The transcript `name` as if last written at `at`.
    fn dated(&self, name: &str, at: u64) -> PathBuf {
        let path = self.dir.join("home/.claude/projects/-karo-b2").join(name);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(UNIX_EPOCH + Duration::from_secs(at))
            .unwrap();
        path
    }
}

// Would catch every transcript begun since a stretch long over opened for it (534 T13: 37,000 for the 1,500 of one nine days old).
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_past_stretch_is_told_with_none_of_the_transcripts_begun_since() {
    let w = known();
    w.dated("s1.jsonl", T0 + 150);
    w.dated("s1/subagents/agent-r.jsonl", NOW + 9 * DAY_S);
    let home = w.dir.join("home");
    let homes = (home.join(".claude/projects"), home.as_path());
    let reviewed = |until: &str| {
        let (sizes, again): (Sizes, Recompiled) = (&no_sizes, &recompiled);
        let asked = Asked { sizes, again };
        let root = w.dir.join("root");
        let now = NOW + 10 * DAY_S;
        let since = utc(NOW - DAY_S);
        let made = run(&root, (&since, until), (&homes.0, homes.1), asked, now);
        made.unwrap()
            .full
            .unwrap()
            .contains("the reviewers they started")
    };
    assert_eq!(
        [utc(NOW), String::new()].map(|t| reviewed(&t)),
        [false, true]
    );
}

// Would catch a task worked on again days after the stretch told without that work, which its totals hold; the days between read for it; and another
// task's line, or one within the stretch, taken for its own.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn work_after_the_stretch_is_looked_for_from_its_brief_to_its_line() {
    let dir = TempDir::new("ttt-later");
    let brief = |at: u64, tasks: &str| json!({"utc": utc(at), "event": "brief", "tree": "/t/b2", "detail": tasks});
    let (again, other) = (NOW + 3 * DAY_S, NOW + DAY_S);
    let pool = [
        brief(NOW - 50, "494 T1"),
        brief(other, "494 T2"),
        brief(again, "494-lane T1"),
        brief(again + 10, "494 T1"),
        brief(again + 5000, "494 T1"),
    ];
    let pool: Vec<String> = pool.iter().map(|l| format!("{l}\n")).collect();
    let task = |id: &str| Task {
        name: format!("494 {id}"),
        key: format!("494 {id}"),
        mem: None,
        size: None,
        kind: String::new(),
        mends: Vec::new(),
        known: Known::Whole,
        sum: super::super::super::Sum::default(),
    };
    let known = [task("T1"), task("T3")];
    let known: Vec<&Task> = known.iter().collect();
    let line = |at: u64, id: &str, after: bool| {
        let mut row = line_of(at, "494", &[id], 5.0, 1);
        if after {
            row["after"] = utc(at - 9).into();
        }
        row.as_object().unwrap().clone()
    };
    let ask = |rows: &[Row]| later(&dir, rows, &known, secs_of(NOW));
    let within = [line(NOW - 9, "T1", false), line(NOW + 9, "T2", false)];
    assert_eq!(ask(&within), []);
    // with no brief known its work may have begun at the stretch's end
    let rows = [
        line(again + 110, "T1", true),
        line(NOW - 9, "T1", false),
        line(again + 100, "T1", false),
        line(NOW + 60, "T3", true),
    ];
    let of = |a: u64, b: u64| (secs_of(a), secs_of(b));
    let end = of(NOW, NOW + 60);
    assert_eq!(
        ask(&rows),
        [of(NOW, again + 100), of(again + 100, again + 110), end]
    );
    put(&dir.join(POOL_LOG), &pool.concat());
    assert_eq!(
        ask(&rows),
        [of(again, again + 100), of(again + 100, again + 110), end]
    );
}

// Would catch the event logs read for the days between two builders, as they were up to the last one's end, and no further than a brief before the first.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_logs_are_read_while_the_transcripts_were_written() {
    let w = known();
    w.transcript("s8.jsonl", "");
    let (long, day) = (brief::LONG_S, secs_of(DAY_S));
    let [first, second] =
        [("s1.jsonl", NOW), ("s8.jsonl", NOW + 5 * DAY_S)].map(|(n, t)| w.dated(n, t));
    let (now, since) = (secs_of(NOW), secs_of(NOW - 9 * DAY_S));
    let late = now + 5.0 * day;
    let more = [(now - 60.0, now + 60.0)];
    let got = read_in(since, &[&second, &first], &more);
    assert_eq!(
        got,
        [(now - day - long, now + 60.0), (late - day - long, late)]
    );
    // one gone since is looked for to this day
    let gone = read_in(since, &[&first.with_extension("no")], &[]);
    assert!(gone.len() == 1 && gone[0].0 <= since && gone[0].1 > late);
}
