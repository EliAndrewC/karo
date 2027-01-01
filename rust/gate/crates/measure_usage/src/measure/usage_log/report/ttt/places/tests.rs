// Would catch: a minute of the builders' time that is in no part of the account or in two; one put under another cause than the runner's line gives; a
// repair, a light builder or a stopped task's tree counted as a place; and time from before the window counted in it.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::super::super::tests::put;
use super::super::words::Files;
use super::*;

// The window's first second, 2026-12-31T09:00:00Z.
const LO: u64 = 1_798_707_600;
const NO_TASK: &str = "no task can start: each ranked one waits, overlaps one at work, is at work or was refused (make builder-next names them)";

struct World {
    dir: TempDir,
    pool: Vec<String>,
    lane: Vec<String>,
    runs: Vec<(f64, f64)>,
}

// The time `min` minutes into the window, or before it.
fn when(min: i64) -> String {
    utc(LO.checked_add_signed(min * 60).unwrap())
}

impl World {
    fn new() -> Self {
        Self {
            dir: TempDir::new("ttt-places"),
            pool: Vec::new(),
            lane: Vec::new(),
            runs: Vec::new(),
        }
    }

    fn log(&mut self, min: i64, event: &str, tree: &str, detail: &str, more: &Value) {
        let mut row = json!({"utc": when(min), "event": event, "tree": format!("/karo/.worktrees/{tree}"), "detail": detail});
        for (k, v) in more.as_object().into_iter().flatten() {
            row[k] = v.clone();
        }
        self.pool.push(row.to_string());
    }

    // A builder at `detail` in `tree` between two minutes of the window, its brief marked with `more`.
    fn builder(&mut self, (tree, detail): (&str, &str), (from, to): (i64, i64), more: &Value) {
        self.log(from, "brief", tree, detail, more);
        let said = [from, to]
            .map(|m| json!({"agentSetting": "builder", "timestamp": when(m)}).to_string() + "\n");
        let dir = self.dir.join("root/.worktrees").display().to_string();
        let dir = format!("{}-{tree}", dir.replace(['/', '.'], "-"));
        // each session has a name of its own
        let file = self.dir.join("projects").join(dir);
        let file = file.join(format!("{tree}-{from}.jsonl"));
        put(&file, &said.concat());
        // no transcript is older than the window's, so none is missing
        let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(LO - 3600);
        let file = std::fs::File::options().write(true).open(&file).unwrap();
        file.set_modified(long_ago).unwrap();
    }

    fn places(&mut self, min: i64, why: &str, more: &Value) {
        let mut row = json!({"utc": when(min), "event": "move", "move": "run-places", "empty": 1, "builders": 3, "why": why});
        for (k, v) in more.as_object().into_iter().flatten() {
            row[k] = v.clone();
        }
        self.lane.push(row.to_string());
    }

    // The account of the window's first `min` minutes.
    fn account(&self, min: i64, done: &[(&str, &str)]) -> Option<Account> {
        let common = self.dir.join("root/.git");
        put(&common.join(POOL_LOG), &self.pool.join("\n"));
        put(&common.join("karo-lane/lane.jsonl"), &self.lane.join("\n"));
        let at = |m: i64| ts(&when(m)).unwrap();
        let done = done.iter().map(|(f, t)| ((*f).to_owned(), (*t).to_owned()));
        let done: Vec<(String, String)> = done.collect();
        let window = ((at(0), at(min)), at(-600), at(min + 60));
        account(
            &common,
            &[self.dir.join("projects")],
            window,
            &done,
            &Briefs::read(&common, 0.0, self.runs.clone()),
        )
    }
}

// The account `a` as the page has it.
fn page(a: &Account, told: Option<(&Ids, f64)>) -> String {
    Files::default().report("top", json!({"account": a.told(told)}))
}

// The account in the screen's one line.
fn line(a: &Account) -> String {
    let data = json!({"account": a.told(None), "all": 1, "found": 1});
    let said = Files::default().report("top", data);
    said.trim_end().lines().last().unwrap().to_owned()
}

// The lines of `text` that are bullets, without their marks.
fn bullets(text: &str) -> Vec<&str> {
    let each = text
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("* "));
    each.collect()
}

// THE KNOWN CASE, two hours of 3 places, so 360 minutes: 80 finished, 20 handed in, 10 not finished, 15 on a repair at a place, 25 withdrawn, and 210 empty.
fn known() -> World {
    let mut w = World::new();
    let none = json!({});
    w.places(-30, "", &none);
    // begun 10 minutes before the window, then the next in 1 minute
    w.builder(("b1", "494 T1"), (-10, 50), &none);
    w.log(50, "done", "b1", "494 T1", &none);
    w.log(50, "release", "b1", "494 T1", &json!({"builders": 3}));
    w.builder(("b1", "standalone S7"), (51, 71), &none);
    w.log(71, "done", "b1", "standalone S7", &none);
    w.log(71, "release", "b1", "standalone S7", &none);
    w.builder(("b2", "494 T2"), (0, 30), &none);
    // stopped, its tree kept till it is freed for good
    w.builder(("b3", "494 T3"), (0, 10), &none);
    w.log(10, "builder-ended", "b3", "494 T3", &none);
    w.log(40, "release", "b3", "494 T3", &none);
    let early = json!({"utc": when(11), "event": "move", "move": "run-early", "task": "494 T3", "why": "NOT met", "after": "standalone S9"});
    w.lane.push(early.to_string());
    w.log(30, "release", "b2", "494 T2", &none);
    w.builder(("b2", "main r8"), (60, 75), &json!({"repair": "r8"}));
    w.log(75, "release", "b2", "main r8", &none);
    w.builder(("b2", "494 T5"), (80, 105), &none);
    w.log(105, "withdrawn", "b2", "494 T5", &none);
    w.log(105, "release", "b2", "494 T5", &none);
    // in no part of it
    w.builder(
        ("b4", "main r9"),
        (20, 40),
        &json!({"repair": "r9", "outside": true}),
    );
    w.log(40, "release", "b4", "main r9", &none);
    w.builder(("light1", "494 T6"), (5, 12), &none);
    w.log(12, "release", "light1", "494 T6", &none);
    let held = json!({"held": ["494 T8 overlaps 494 T1's held tree at docs/a.md"], "left": {"overlaps": 1, "waits": 1, "gm": 0, "held": 0, "refused": 0}});
    w.places(10, NO_TASK, &held);
    w.places(60, "no room in memory for one more start", &none);
    w.places(90, "the pool is paused", &none);
    w
}

// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn the_parts_of_a_known_window_come_to_the_minutes_laid_out_by_hand() {
    let w = known();
    let a = w
        .account(120, &[("494-lane", "T1"), ("494-lane", "T2")])
        .unwrap();
    let told = page(&a, Some((&ids("494 T1,T2"), 90.0 * 60.0)));
    let said = bullets(&told);
    let expected = [
        "**360 min in all**: 3 places for builders, over 120 min",
        "**150 min at work**:",
        "80 min on the tasks finished in this time, those of the next table",
        "20 min on tasks handed in that were not on `develop` yet by the end of it",
        "10 min on tasks not finished by the end of it",
        "15 min on repairs of work that failed a check after its hand-in",
        "25 min on tasks given up, as their work was found done already or not needed",
        "**210 min with a place empty** (in brackets, the longest time without a break):",
        "75 min the builders were paused (30 min)",
        "54 min the machine had no memory free for one more builder (30 min)",
        "50 min a task was left, but it changes files of a task at work (50 min)",
        "50 min by `docs/a.md`",
        "30 min a task was left, but it waits for another task to be done (30 min)",
        "1 min between two tasks: the free place noticed and the next task chosen, within 2 min (1 min)",
        "The parts add up to the whole",
        "An empty place is no loss by itself: work started only to fill one gains nothing",
        "Not counted above: 20 min of builders started beyond the places, 20 min of it on repairs",
        "Not counted above: 7 min of builders of documents alone, which take no place",
        "The tasks of the next table took 90 min in all: 80 min is counted above, 10 min before this time began, so cut off here",
        "Stopped tasks kept their working folders for 30 min: no place stood empty for it, another task took it",
        "30 min F494.T3: it waits for S9",
    ];
    assert_eq!(said, expected);
    let rows: Vec<&str> = told.lines().filter(|l| l.starts_with("| 2026")).collect();
    let hours = [
        "| 2026-12-31T09:00:00Z | 180 min | 99 min | 81 min | tasks changing the same files |",
        "| 2026-12-31T10:00:00Z | 180 min | 51 min | 129 min | paused |",
    ];
    assert_eq!(rows, hours);
    let line = line(&a);
    assert!(line.starts_with("Of the builders' 360 min, 150 min went on work and in 210 min a place stood empty (most of it, 75 min: paused)"), "{line}");
    assert!(line.ends_with("empty for a cause not known: 0%."), "{line}");
}

// Each reason that the runner writes, and what a line of before S3347 cannot tell.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn each_line_of_the_runner_s_gives_its_own_cause() {
    let whys = |why: &str, held: &[&str], left: Option<Value>, empty: usize| {
        let said = Said {
            at: 0.0,
            why: why.to_owned(),
            held: held.iter().map(|h| (*h).to_owned()).collect(),
            left: left.map(|l| serde_json::from_value(l).unwrap()),
        };
        let whys = said.whys(empty);
        whys.iter().map(|w| w.0).collect::<Vec<_>>()
    };
    let one = |why: &str| whys(why, &[], None, 1)[0];
    assert_eq!(one(""), Why::Silent);
    assert_eq!(
        one("freed since the sweep's last pick; the next sweep picks for it"),
        Why::Silent
    );
    assert_eq!(one("no room in memory for one more start"), Why::Memory);
    assert_eq!(one("the lane is held (by the coordinator)"), Why::Paused);
    assert_eq!(one("the lane is wound down"), Why::Paused);
    assert_eq!(
        one("494 T1 started no builder: refused: no disk"),
        Why::Refused
    );
    assert_eq!(
        one("no tree is free and the pool may make none"),
        Why::Other
    );
    let overlap = ["494 T8 overlaps 494 T1's held tree at docs/a.md"];
    let old = whys(NO_TASK, &overlap, None, 2);
    assert_eq!(old, [Why::Overlaps, Why::Untold]);
    // a task a place, and no task for the rest
    let left = json!({"overlaps": 1, "waits": 1, "gm": 1, "held": 1, "refused": 1, "offered": 1});
    let all = whys(NO_TASK, &overlap, Some(left.clone()), 7);
    let each = [
        Why::Offered,
        Why::Refused,
        Why::Overlaps,
        Why::Waits,
        Why::Gm,
        Why::Held,
        Why::Nothing,
    ];
    assert_eq!(all, each);
    assert_eq!(whys(NO_TASK, &overlap, Some(left), 1), [Why::Offered]);
    // the line of 2027-01-01T02:51:48Z, of before S3511: no start had failed
    let old = json!({"overlaps": 11, "waits": 14, "gm": 0, "held": 20, "refused": 48});
    assert_eq!(whys(NO_TASK, &overlap, Some(old), 1), [Why::Offered]);
    // the template has the words of each, in full and in the table's few: of an unknown key it prints none
    let mut a = known().account(120, &[]).unwrap();
    let rest = [
        Why::Between,
        Why::Memory,
        Why::Paused,
        Why::Untold,
        Why::Silent,
        Why::Other,
    ];
    for why in each.iter().chain(&rest) {
        let stood = Stood {
            secs: 60.0,
            longest: 60.0,
            run: (0.0, 0.0),
        };
        a.empty = [(*why, stood)].into();
        a.hours[0].empty = [(*why, 60.0)].into();
        let told = page(&a, None);
        let full = told
            .lines()
            .find_map(|l| l.strip_prefix("  * 1 min ")?.strip_suffix(" (1 min)"));
        assert!(full.is_some_and(|f| f.len() > 9), "{why:?}: {told}");
        let row = told.lines().find(|l| l.starts_with("| 2026")).unwrap();
        let brief = row
            .split(" | ")
            .last()
            .unwrap()
            .trim_end_matches('|')
            .trim();
        assert!(brief.len() > 5, "{why:?}: {row}");
    }
}

// A builder in a long check has written nothing for minutes, and one past the count takes no place.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_silent_builder_is_at_work_yet_and_one_past_the_count_takes_no_place() {
    let mut w = World::new();
    assert!(w.account(60, &[]).is_none());
    let none = json!({});
    w.places(-30, "", &json!({"builders": 1}));
    w.builder(("b1", "494 T1"), (0, 55), &none);
    w.builder(("b2", "494 T2"), (30, 40), &none);
    w.log(40, "builder-ended", "b2", "494 T2", &none);
    // the same tree's next begins before the last word of the one before
    w.builder(("b2", "494 T2"), (39, 45), &none);
    w.log(45, "builder-ended", "b2", "494 T2", &none);
    let common = w.dir.join("root/.git");
    assert!(w.account(60, &[]).is_some());
    let at = |m: i64| ts(&when(m)).unwrap();
    let window = |now: i64| ((at(0), at(60)), at(-600), at(now));
    let of = |now: i64| {
        account(
            &common,
            &[w.dir.join("projects")],
            window(now),
            &[],
            &Briefs::default(),
        )
        .unwrap()
    };
    let told = page(&of(60), None);
    let said = bullets(&told);
    assert_eq!(
        said[0],
        "**60 min in all**: 1 place for builders, over 60 min"
    );
    assert_eq!(said[1], "**60 min at work**:");
    let past =
        "Not counted above: 15 min of builders started beyond the places, 0 min of it on repairs";
    assert!(said.contains(&past), "{told}");
    // one that stopped, and that nobody has noted yet
    let later = page(&of(120), None);
    assert!(later.contains("**55 min at work**"), "{later}");
    let held = later.contains("5 min F494.T1: the log does not say what it waits for");
    assert!(held, "{later}");
}

// What stood kept and could not be told whole: the rest is summed, never dropped; a sum that fails is said.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
// SLOW: it makes an account from logs and fills the page's own template with it
#[test]
fn what_is_past_the_names_is_summed_and_a_sum_that_fails_is_said() {
    let mut a = known().account(120, &[]).unwrap();
    let kept = |n: usize| Kept {
        task: format!("S{n}"),
        secs: 60.0,
        on: (On::After, "S9".to_owned()),
    };
    a.kept = (0..10).map(kept).collect();
    a.files = (0..10).map(|n| (format!("f{n}"), 60.0)).collect();
    a.whole = 400.0 * 60.0;
    a.missing = Some(a.span.0);
    // 14 minutes that no transcript tells
    let told = page(&a, Some((&ids("494 T1,T2"), 104.0 * 60.0)));
    for said in [
        "    * 2 min by 2 other paths",
        "  * 2 min by 2 more",
        "* The parts come to 360 min, which is not the whole",
        "* Builders from before 2026-12-31T09:00:00Z are missing: what they wrote is deleted by now",
        "14 min of which no builder is found",
    ] {
        assert!(told.contains(said), "{said}: {told}");
    }
    a.kept.clear();
    a.empty.clear();
    a.hours[0].empty.clear();
    let told = page(&a, None);
    let held = !told.contains("Stopped tasks") && told.contains("| 0 min | - |");
    assert!(held, "{told}");
    assert!(line(&a).contains("in 0 min a place stood empty; empty for"));
}

// A week has a row a day, and a count that moved is told from the least to the most.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_long_window_has_a_row_a_day_and_a_task_held_until_a_time_says_so() {
    let mut w = World::new();
    w.places(-30, NO_TASK, &json!({"builders": 1}));
    w.places(60, NO_TASK, &json!({"builders": 2}));
    let none = json!({});
    for (n, (id, more)) in [
        ("T1", json!({"until": "2027-01-02T00:00:00Z"})),
        ("T2", json!({"why": "needs `Opus`"})),
    ]
    .iter()
    .enumerate()
    {
        let (tree, detail) = (format!("b{}", n + 1), format!("494 {id}"));
        w.builder((&tree, &detail), (0, 10), &none);
        w.log(10, "builder-ended", &tree, &detail, &none);
        let mut early =
            json!({"utc": when(11), "event": "move", "move": "run-early", "task": detail});
        for (k, v) in more.as_object().unwrap() {
            early[k] = v.clone();
        }
        w.lane.push(early.to_string());
    }
    let told = page(&w.account(3 * 1440, &[]).unwrap(), None);
    assert!(told.contains("1 to 2 places for builders"), "{told}");
    let held = told.contains("F494.T1: it waits until 2027-01-02T00:00:00Z");
    assert!(held, "{told}");
    let held_2 = told.contains("F494.T2: its builder said: needs Opus");
    assert!(held_2, "{told}");
    let rows: Vec<&str> = told.lines().filter(|l| l.starts_with("| 202")).collect();
    assert_eq!(rows.len(), 4);
    let held_3 = rows[1].starts_with("| 2027-01-01T00:00:00Z | 2880 min");
    assert!(held_3, "{told}");
    assert!(told.contains("| from, by the day |"));
}

// Would catch: hours in which the runner had stopped told as the change between two tasks, as those of 2026-12-29T17:00Z were.
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn hours_after_the_runner_s_last_word_are_a_cause_not_known() {
    let mut w = World::new();
    let none = json!({});
    w.places(-30, "", &json!({"builders": 1}));
    w.builder(("b1", "494 T1"), (0, 10), &none);
    w.log(10, "release", "b1", "494 T1", &none);
    w.places(
        10,
        "freed since the sweep's last pick; the next sweep picks for it",
        &json!({"builders": 1}),
    );
    let a = w.account(130, &[]).unwrap();
    let told = page(&a, None);
    assert!(!told.contains("between two tasks"), "{told}");
    assert!(told.contains("120 min the log gives no cause"), "{told}");
    assert!(line(&a).ends_with("empty for a cause not known: 100%."));
}

// Would catch: the seconds in which a task was briefed and its builder started told as a place that stood empty; and those of a builder whose first
// word came after the window's end lost to it.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn a_builder_is_at_work_from_its_brief_on() {
    let mut w = World::new();
    let none = json!({});
    w.places(-30, "", &none);
    w.builder(("b1", "494 T1"), (0, 20), &none);
    w.builder(("b1", "494 T2"), (24, 40), &none);
    w.builder(("b2", "494 T3"), (62, 70), &none);
    let least = |w: &World| {
        let said = w.account(60, &[]).unwrap().told(None);
        said["at_work"].as_str().unwrap().to_owned()
    };
    assert_eq!(least(&w), "36 min");
    // each brief's line stands in the middle of its run; the last began in the window, and its first word came after it
    w.pool.retain(|l| !l.contains("T2") && !l.contains("T3"));
    w.log(21, "brief", "b1", "494 T2", &none);
    w.log(59, "brief", "b2", "494 T3", &none);
    let at = |m: i64| ts(&when(m)).unwrap();
    w.runs = vec![(at(21) - 10.0, at(23)), (at(59) - 0.5, at(61))];
    // 20 and 16 minutes as before, 3 min 10 s of the second's brief and start, and 1 min of the third's
    assert_eq!(least(&w), "40 min");
}
