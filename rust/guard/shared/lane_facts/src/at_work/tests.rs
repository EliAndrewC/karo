// Builders' starts and ends, over transcripts written here. A test's times are seconds after [`T`].

use std::fs::File;
use std::time::{Duration, UNIX_EPOCH};

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::*;

const T: u64 = 1_797_688_800;

fn after(at: u64) -> f64 {
    iso::epoch(&iso::utc(T + at))
}

// How long after its last dated line [`put`] writes a transcript's undated one.
const LATE: u64 = 1000;

// The transcript `file` under the projects of `dir`, of the agent `agent`, its dated lines `from` and `to`, and an undated one longer
// than [`TAIL`] written [`LATE`] after them.
fn put(dir: &TempDir, file: &str, agent: &str, (from, to): (u64, u64)) {
    let long = usize::try_from(3 * TAIL).unwrap();
    let path = dir.join("projects").join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let lines = [
        json!({"type": "agent-setting", "agentSetting": agent}),
        json!({"type": "user", "timestamp": iso::utc(T + from)}),
        json!({"type": "assistant", "timestamp": iso::utc(T + to)}),
        json!({"type": "last-prompt", "text": "a".repeat(long)}),
    ];
    std::fs::write(&path, lines.map(|l| format!("{l}\n")).concat()).unwrap();
    let file = File::options().write(true).open(&path).unwrap();
    file.set_modified(UNIX_EPOCH + Duration::from_secs(T + to + LATE))
        .unwrap();
}

// Catches a builder left out for who launched it, one at work till an undated line written after its end, and another agent, another tree or another clone counted.
#[test]
fn a_builder_is_each_builder_s_transcript_in_a_pool_tree_of_the_clone() {
    let dir = TempDir::new("at-work");
    let common = Path::new("/w/x/.git");
    put(&dir, "-w-x--worktrees-b1/two.jsonl", "builder", (300, 700));
    put(&dir, "-w-x--worktrees-b1/one.jsonl", "builder", (10, 200));
    put(&dir, "-w-x--worktrees-light2/a.jsonl", "builder", (20, 90));
    put(&dir, "-w-x--worktrees-b1/c.jsonl", "plan-review", (0, 50));
    put(&dir, "-w-x--worktrees-b1/notes.txt", "builder", (0, 50));
    put(&dir, "-w-x--worktrees-b/a.jsonl", "builder", (0, 50));
    put(&dir, "-w-x--worktrees-bench/a.jsonl", "builder", (0, 50));
    put(&dir, "-w-x--worktrees-lane/a.jsonl", "builder", (0, 50));
    put(&dir, "-w-y--worktrees-b1/a.jsonl", "builder", (0, 50));
    let got = read(common, &dir.join("projects"), (0.0, f64::MAX));
    let stay = |tree: &str, from: u64, to: u64| Stay {
        tree: tree.to_owned(),
        from: after(from),
        to: after(to),
    };
    let want = [
        stay("b1", 10, 200),
        stay("light2", 20, 90),
        stay("b1", 300, 700),
    ];
    assert_eq!(got.stays, want);
    let light: Vec<bool> = got.stays.iter().map(Stay::light).collect();
    assert_eq!(light, [false, true, false]);
    // the first written last is the first Claude Code deletes
    assert!((got.since - after(90 + LATE)).abs() < 1e-9);
    // none kept: every time is before what is known
    let none = read(common, &dir.join("gone"), (0.0, f64::MAX));
    assert!(none.stays.is_empty() && none.since.is_infinite());
}

// Catches every builder begun since a stretch long over opened for it (534 T13), or ended before it (S3586), and one of it left out.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn of_a_stretch_no_builder_begun_later_or_ended_before_is_read() {
    let dir = TempDir::new("at-work-past");
    put(&dir, "-w-x--worktrees-b1/one.jsonl", "builder", (0, 200));
    let late = 10 * 86_400;
    let span = (late, late + 200);
    put(&dir, "-w-x--worktrees-b1/two.jsonl", "builder", span);
    let read = |since, until| {
        let span = (since, until);
        read(Path::new("/w/x/.git"), &dir.join("projects"), span)
    };
    let from = |r: Read| r.stays.iter().map(|s| s.from).collect::<Vec<_>>();
    assert_eq!(from(read(0.0, after(300))), [after(0)]);
    assert_eq!(from(read(0.0, after(late))), [after(0), after(late)]);
    assert_eq!(from(read(after(200), after(late))), [after(0), after(late)]);
    let later = read(after(late), after(late));
    assert!((later.since - after(200 + LATE)).abs() < 1e-9);
    assert_eq!(from(later), [after(late)]);
    // of a stretch before all of them none is read, and from when they stand is known still
    let none = read(0.0, after(0) - 2.0 * 86_400.0);
    assert!(none.stays.is_empty() && (none.since - after(200 + LATE)).abs() < 1e-9);
}

// Catches the builders of before the project's folder was renamed passed over, as `make throttle-spend` did over every hour before
// 2026-12-29T19:25Z, and one whose transcript was copied to the new name taken for two.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_builder_is_found_by_either_name_of_the_project_and_once() {
    let dir = TempDir::new("at-work-renamed");
    put(&dir, "-diagram--worktrees-b1/old.jsonl", "builder", (0, 50));
    put(&dir, "-diagram--worktrees-b2/on.jsonl", "builder", (60, 90));
    put(&dir, "-karo--worktrees-b2/on.jsonl", "builder", (60, 90));
    put(&dir, "-karo--worktrees-b1/new.jsonl", "builder", (100, 150));
    let all = (0.0, f64::MAX);
    let got = read(Path::new("/karo/.git"), &dir.join("projects"), all);
    let trees: Vec<(&str, f64)> = got.stays.iter().map(|s| (&*s.tree, s.from)).collect();
    let want = [("b1", after(0)), ("b2", after(60)), ("b1", after(100))];
    assert_eq!(trees, want);
    assert!((got.since - after(50 + LATE)).abs() < 1e-9);
}

// Catches a tree counted twice at one time, and time outside the stretch counted.
#[test]
fn a_tree_counts_once_at_a_time_and_only_inside_the_stretch() {
    let stay = |tree: &str, from: f64, to: f64| Stay {
        tree: tree.to_owned(),
        from,
        to,
    };
    let all = [
        stay("a", 0.0, 50.0),
        stay("a", 10.0, 30.0),
        stay("b", 20.0, 40.0),
        stay("a", 40.0, 70.0),
        stay("b", 90.0, 200.0),
    ];
    let of = |lo: f64, hi: f64| seconds(&all, (lo, hi));
    assert!((of(10.0, 100.0) - 90.0).abs() < 1e-9);
    assert!(of(70.0, 90.0).abs() < 1e-9 && of(300.0, 400.0).abs() < 1e-9);
}
