use super::read::tests::{read_of, record};
use super::*;
use karo_gate_core::origin;

const NOW: i64 = 100 * DAY;

// A task filed and ended so many tenths of a day ago; `said` is its `origin` field, and `follows` what that names.
fn task(id: &str, (filed, ended): (i64, Option<i64>), said: &str, follows: &[&str]) -> Task {
    Task {
        id: id.to_owned(),
        title: format!("the title of {id}"),
        kind: "local/tooling".to_owned(),
        bug: true,
        filed: Some(NOW - filed * DAY / 10),
        ended: ended.map(|e| NOW - e * DAY / 10),
        end: if ended.is_some() {
            End::Done
        } else {
            End::Open
        },
        asked: !said.is_empty(),
        said: origin::parse(said).ok(),
        follows: follows.iter().map(|f| (*f).to_owned()).collect(),
        split: false,
    }
}

// The line of `text` that opens with `name`, its words parted by one space.
fn line(text: &str, name: &str) -> String {
    let found = text.lines().find(|l| l.trim_start().starts_with(name));
    assert!(found.is_some(), "{name} in {text}");
    let words = found.unwrap_or_default();
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

// Does `text` have a line that opens with `want`, its words parted by one space?
fn has(text: &str, want: &str) {
    let squeezed = |l: &str| l.split_whitespace().collect::<Vec<_>>().join(" ");
    let held = text.lines().any(|l| squeezed(l).starts_with(want));
    assert!(held, "{want} in {text}");
}

// Would catch: a task too young to judge counted as one that brought nothing, a follow-up filed past the age counted for an older task and
// not for a newer, a half-done task counted as a bug, a withdrawn bug counted as fixed, and what the ages leave out not told.
// Also a day's bugs counted on its neighbour, the pile's growth laid to the wrong kind, and a fix that brought several not told from other work.
// Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
// Asserts PROCESS_REVIEWED_DAILY.bugs_against_fixes.
#[test]
fn what_came_of_ten_is_judged_at_one_age_and_the_young_are_told() {
    let mut withdrawn = task("S8", (60, Some(50)), "old", &[]);
    withdrawn.end = End::Apart;
    let all = vec![
        // finished 10 days ago: S2 and S3 came within 2 days, S4 within 7, S6 later
        task("S1", (200, Some(100)), "old", &[]),
        task("S2", (90, None), "recent S1", &["S1"]),
        task("S3", (90, Some(10)), "unfinished S1", &["S1"]),
        task("S4", (40, None), "recent S1", &["S1"]),
        task("S6", (5, None), "recent S1", &["S1"]),
        task("S5", (190, Some(40)), "new", &[]),
        withdrawn,
    ];
    let text = report(&record(all, &[]), (NOW, 7));
    for want in [
        "bugs filed 1 1 3 2",
        "bugs fixed 0 1 2 1",
        "bugs withdrawn or built in another task 0 0 1 0",
        "bugs open at the end 3 3 3 3",
        "bugs filed for every ten fixed - 10.0 15.0 20.0",
        "1970-04-11 1 0 3",
        "1970-04-10 0 1 2",
        "1970-04-05 1 0 4",
        "open bugs: 3 seven days ago, 3 three days ago, 3 now: +0 and +0",
        "local/tooling 3 3 3 3 +0",
        "what came of the bugs fixed, at 2 days",
        "judged 0 0 1 1",
        "too young to judge 0 1 1 0",
        "new bugs, for every ten judged - - 0.0 10.0",
        "what came of the tasks finished, of any kind, at 7 days",
        "judged 0 0 0 1",
        "new bugs, for every ten judged - - - 20.0",
        "left half done, for every ten judged - - - 10.0",
        "Of 4 follow-ups whose task is known, 2 were filed by 2 days and 3 by 7;",
        "the 7 days to 1970-04-04 1 20.0 1 30.0",
        "S1, a bug's fix: 4 - S2, S3, S4, S6 (the title of S1)",
        "rust/a 1 3 1 40.0",
        "local/tooling 3 3 1 13.3",
        "follow-ups that name their task: 2",
        "origin not told: 0 in 100 of the 3 tasks",
    ] {
        has(&text, want);
    }
    assert!(text.contains("filed against finished is no verdict"));
}

// Would catch: a bug filed with no origin counted for nobody though blame knows its cause, one of long standing laid to a recent task, and a
// filer's `old` taken for so though blame says otherwise; also a task laid to one that was finished after it was filed.
// Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
#[test]
fn blame_tells_the_origin_that_the_filer_did_not() {
    let all = vec![
        task("S1", (900, Some(400)), "new", &[]),
        task("S2", (390, None), "", &[]),
        task("S3", (50, None), "unknown", &[]),
        task("S4", (60, None), "old", &[]),
        task("S5", (40, None), "", &[]),
        task("S6", (950, Some(160)), "new", &[]),
        // filed before S1, which its mend touched, was finished
        task("S7", (450, None), "", &[]),
    ];
    let kept: [(&str, &[&str]); 4] = [
        ("S2", &["S1"]),
        ("S3", &["S1"]),
        ("S4", &["S6"]),
        ("S7", &["S1"]),
    ];
    let held = record(all, &kept);
    let of = |n: usize| held.from(&held.tasks[n]);
    assert_eq!([of(0), of(1), of(2)], [From::New, From::Recent, From::Old]);
    assert_eq!(
        [of(3), of(4), of(6)],
        [From::Old, From::Untold, From::Untold]
    );
    let text = report(&held, (NOW, 7));
    let held_2 = text.contains("laid by blame to a recent task: 1 S4\n");
    assert!(held_2, "{text}");
    assert_eq!(held.followed(&held.tasks[0], NOW), [("S2", false)]);
}

// Would catch: a long table that drops its tail in silence, and a report of a clone with no task that fails.
// Asserts NEW_TASKS_COUNTED_BY_KIND.nothing_dropped.
#[test]
fn rows_past_the_list_are_told_and_an_empty_record_reports() {
    let mut all: Vec<Task> = (1..=12)
        .map(|n| task(&format!("S{n}"), (90, Some(40)), "old", &[]))
        .collect();
    for (n, t) in all.iter_mut().enumerate() {
        t.kind = format!("kind-{n}");
    }
    let text = report(&record(all, &[]), (NOW, 7));
    assert!(text.contains("and 2 more with 0 follow-ups"), "{text}");
    // a regression's tag is older than the field, and starts no count of it
    let mut tagged = task("S1", (60, None), "recent S9", &["S9"]);
    tagged.asked = false;
    let since = vec![
        tagged,
        task("S2", (50, None), "", &[]),
        task("S3", (40, None), "unknown", &[]),
    ];
    let since = report(&record(since, &[]), (NOW, 7));
    let held = since.contains("origin not told: 100 in 100 of the 1 tasks");
    assert!(held, "{since}");
    let none = report(&record(read_of("", ""), &[]), (NOW, 7));
    let held_2 = none.contains("origin not told: 0 in 100 of the 0 tasks");
    assert!(held_2, "{none}");
}

// Would catch: the tasks that brought several told in another order than by how many each brought.
// Asserts NEW_TASKS_COUNTED_BY_KIND.nothing_dropped.
#[test]
fn the_tasks_that_brought_several_are_told_the_most_first() {
    let mut all = vec![
        task("S1", (90, Some(40)), "old", &[]),
        task("S2", (90, Some(40)), "old", &[]),
    ];
    for (id, of) in [
        ("S3", "S1"),
        ("S4", "S1"),
        ("S5", "S2"),
        ("S6", "S2"),
        ("S7", "S2"),
    ] {
        all.push(task(id, (30, None), &format!("recent {of}"), &[of]));
    }
    let text = report(&record(all, &[]), (NOW, 7));
    let rows = text.split("brought several: 2").nth(1).unwrap();
    let held = rows.find("S2, a bug's fix: 3").unwrap() < rows.find("S1, a bug's fix: 2").unwrap();
    assert!(held, "{text}");
}

// Would catch: the kinds that grew the pile told after those that did not, the rest of them dropped, and work that is no bug in the pile.
// Asserts PROCESS_REVIEWED_DAILY.bugs_against_fixes.
#[test]
fn the_pile_of_open_bugs_is_told_by_the_kind_that_grew_it() {
    let of = |id: &str, times: (i64, Option<i64>), kind: &str| {
        let mut t = task(id, times, "new", &[]);
        t.kind = kind.to_owned();
        t
    };
    let mut all: Vec<Task> = (1..=10)
        .map(|n| {
            of(
                &format!("S{n}"),
                (90, Some(20)),
                &format!("shrinking-{n:02}"),
            )
        })
        .collect();
    all.push(of("S11", (30, None), "growing"));
    all.push(of("S12", (20, None), "growing"));
    let mut plan = of("S13", (20, None), "a plan");
    plan.bug = false;
    all.push(plan);
    let text = report(&record(all, &[]), (NOW, 7));
    let pile = text.split("open bugs: ").nth(1).unwrap();
    let mut lines = pile.lines();
    let sum = "10 seven days ago, 11 three days ago, 2 now: -8 and -9";
    assert_eq!(lines.next(), Some(sum));
    assert_eq!(line(pile, "growing"), "growing 2 0 0 2 +2");
    assert!(lines.nth(1).unwrap().contains("growing"), "{pile}");
    has(pile, "and 1 more kinds, -1 together");
    let kinds = pile.split("all tasks").next().unwrap();
    assert!(!kinds.contains("a plan"), "{kinds}");
}

// Would catch: a field of a task's file, or a time of its commits, that the report reads otherwise than git gives it.
// Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
// Asserts FILE_LINE_CAP.place_is_a_setting.
#[test]
fn the_report_is_read_from_the_repository() {
    use karo_gate_core::ci::fixtures::{git, put, repo};
    let dir = repo("task-origins");
    let root: &Path = &dir;
    let file = |more: &str| {
        format!(
            "---\nid: S\ntitle: a lamp\ntype: Lane\nkind: local/tooling\n{more}---\n\ntitle: no\n"
        )
    };
    put(
        root,
        "specs/open/standalone-tasks/S2.md",
        &file("bugfix: yes\n"),
    );
    put(
        root,
        "specs/closed/standalone-tasks/S1.md",
        &file("origin: new\n"),
    );
    put(root, "rust/a/src/lib.rs", "// a\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "S1: a lamp"]);
    let day = root
        .join(".git")
        .join(super::super::bug_origins::DIR)
        .join("2026-12-25");
    std::fs::create_dir_all(&day).unwrap();
    let mend = r#"{"task": "S2", "brought_by": [{"subject": "S1: a lamp"}]}"#;
    std::fs::write(day.join("S2.json"), mend).unwrap();
    std::fs::write(day.join("no-bug.tsv"), "S3\tno\n").unwrap();
    let at = git(root, &["log", "-1", "--format=%ct"]);
    let now = at.trim().parse::<u64>().unwrap() + 3 * 86_400;
    let said = cli(&[], root, now);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("rust/a "), "{}", said.stdout);
    assert_eq!(
        line(&said.stdout, "a fault a recent"),
        "a fault a recent task brought in 0 0 1 0"
    );
    assert!(said.stdout.contains("read up to no day yet"));
    let sha = git(root, &["log", "-1", "--format=%h"]);
    let mend = file(&format!("regresses: {}\n", sha.trim()));
    put(root, "specs/open/standalone-tasks/S3.md", &mend);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "S3: a mend"]);
    let last = r#"{"utc": "2026-12-26T00:00Z", "develop": "abc1234"}"#;
    std::fs::write(day.with_file_name("last.json"), last).unwrap();
    let read = Record::read(root).unwrap();
    let three = read.tasks.iter().find(|t| t.id == "S3").unwrap();
    assert_eq!(three.follows, ["S1"]);
    let later = cli(&[], root, now);
    assert!(
        later.stdout.contains("read up to 2026-12-26T00:00Z"),
        "{}",
        later.stdout
    );
    let bad = cli(&["--age".to_owned(), "1".to_owned()], root, now);
    assert_eq!(bad.code, 2);
    assert!(bad.stderr.contains("AGE=1: give whole days, 3 to 14"));
    // a split of a long file is set apart, and told, only while the line bar is asked at validation
    let split = file("bugfix: yes\nrule: serves FILE_LINE_CAP.split_into_directory\n");
    put(root, "specs/open/standalone-tasks/S4.md", &split);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "S4: a split"]);
    let mend = r#"{"task": "S3", "instead": "seam the queue and the lane"}"#;
    std::fs::write(day.join("S3.json"), mend).unwrap();
    for (at, splits) in [("promotion", 0), ("validation", 1)] {
        let list = format!(
            r#"{{"line-bar-at": {{"takes": ["promotion", "validation"], "default": "{at}"}}}}"#
        );
        put(root, ".settings/knobs.json", &list);
        let read = Record::read(root).unwrap();
        assert_eq!(read.splits, splits, "{at}");
        assert_eq!(read.instead.len(), 1);
        let told = cli(&[], root, now).stdout;
        assert_eq!(told.contains("only split a file"), splits == 1, "{told}");
    }
    let nowhere = karo_os::tempdir::TempDir::new("task-origins-none");
    assert_eq!(cli(&[], &nowhere, now).code, 2);
}

// Would catch: a bug that no commit brought counted as a recent task's fault or as not told, the reader's answer passed over, one overriding
// the filer's own, and the words of what fits no grouping not listed.
// Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
#[test]
fn a_standard_a_seam_and_what_fits_none_are_counted_apart_and_the_last_is_listed() {
    let all = vec![
        task("S1", (90, None), "standard the lint refuses it now", &[]),
        task("S2", (80, None), "seam the queue and the lane", &[]),
        task("S3", (70, None), "other a fault of the weather", &[]),
        task("S4", (60, None), "unknown", &[]),
        task("S5", (50, None), "old", &[]),
        task("S6", (40, None), "other a later fault", &[]),
    ];
    let mut held = record(all, &[]);
    let read = |w: &str| origin::parse(w).unwrap();
    held.instead.insert("S4".to_owned(), read("seam a and b"));
    held.instead.insert("S5".to_owned(), read("seam c and d"));
    let from: Vec<From> = held.tasks.iter().map(|t| held.from(t)).collect();
    let want = [
        From::Standard,
        From::Seam,
        From::Other,
        From::Seam,
        From::Old,
        From::Other,
    ];
    assert_eq!(from, want);
    let text = report(&held, (NOW, 7));
    for want in [
        "a standard raised 0 0 0 1",
        "parts that do not fit together 0 0 1 1",
        "of no grouping here, in their words: 2",
        "S3: a fault of the weather",
        "follow-ups that name their task: 0",
    ] {
        has(&text, want);
    }
    // the latest filed first
    let listed = |words: &str| text.find(words).unwrap();
    assert!(listed("S6: a later fault") < listed("S3: a fault of the weather"));
}
