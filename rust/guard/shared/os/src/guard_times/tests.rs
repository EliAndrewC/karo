use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{add, middle, read, size, BARE, BESIDE, COUNTS, DIR, KEEP, RECORD, SIZES};

// 2026-12-09T06:33:18Z
// PROCESS: NONE
const AT: u32 = 1_796_797_998;

fn at() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(u64::from(AT))
}

// All that was counted: the event, the guard, the milliseconds and how many.
fn told(log: &std::path::Path) -> Vec<(String, String, String, u32)> {
    let mut all: Vec<_> = read(log, (0.0, 1e12))
        .into_iter()
        .map(|c| (c.event, c.guard, format!("{:.1}", c.secs * 1e3), c.runs))
        .collect();
    all.sort();
    all
}

fn is(event: &str, guard: &str, ms: &str, runs: u32) -> (String, String, String, u32) {
    (event.to_owned(), guard.to_owned(), ms.to_owned(), runs)
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a time told further from what it was than the line a flag is raised by, and one outside the sizes that stops the hook.
#[test]
fn a_time_is_told_within_a_sixteenth() {
    for secs in [0.000_011, 0.000_4, 0.02, 0.06, 1.3, 9.9] {
        let said = middle(u32::try_from(size(secs)).unwrap());
        assert!((said / secs - 1.0).abs() < 0.0625, "{secs} {said}");
    }
    assert_eq!([0.0, 1e-9, 99.0].map(size), [0, 0, SIZES - 1]);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a file that grows by a row a call, a guard's events told as one, and a slot read that was not asked for.
#[test]
fn runs_are_counted_in_their_place_and_read_back() {
    let d = crate::tempdir::TempDir::new("guard-times-count");
    add(
        d.path(),
        "PreToolUse",
        &[("a-hooks", 0.02, 0.01), ("b-hooks", 0.02, 0.01)],
        at(),
    );
    let file = d.join(DIR).join("2026-12-09T06:30:00Z.0");
    // what a write cut short left behind
    let mut cut = std::fs::read(&file).unwrap();
    assert_eq!(cut.len(), 2 * RECORD);
    cut.extend(b"PreToolUse b");
    std::fs::write(&file, cut).unwrap();
    // past a byte's 255
    add(
        d.path(),
        "PreToolUse",
        &vec![("b-hooks", 0.02, 0.01); 299],
        at(),
    );
    add(d.path(), "PostToolUse", &[("b-hooks", 0.06, 0.01)], at());
    std::fs::write(d.join(DIR).join("other"), "").unwrap();
    assert_eq!(
        told(d.path()),
        [
            is("PostToolUse", "b-hooks", "59.6", 1),
            is("PreToolUse", "a-hooks", "21.1", 1),
            is("PreToolUse", "b-hooks", "21.1", 300),
        ]
    );
    let began = f64::from(AT - 198);
    assert_eq!(read(d.path(), (began, began + 1.0)).len(), 3);
    assert_eq!(read(d.path(), (began + 1.0, 1e12)), []);
    assert_eq!(read(d.path(), (0.0, began)), []);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a hook that waits for another's lock, a run lost to one that is held, and files that pile up for good.
#[test]
fn a_held_file_is_passed_over_and_an_old_one_removed() {
    let d = crate::tempdir::TempDir::new("guard-times-held");
    let run = |now| add(d.path(), "PreToolUse", &[("a-hooks", 0.02, 0.01)], now);
    run(at() - KEEP - Duration::from_secs(600));
    run(at() - KEEP);
    run(at());
    let all = std::fs::read_dir(d.join(DIR)).unwrap();
    let mut names: Vec<_> = all.map(|f| f.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, ["2026-11-24T06:30:00Z.0", "2026-12-09T06:30:00Z.0"]);
    let held = |n: usize| {
        let name = d.join(DIR).join(format!("2026-12-09T06:30:00Z.{n}"));
        let file = std::fs::File::options()
            .append(true)
            .create(true)
            .open(name);
        let file = file.unwrap();
        assert!(crate::tool::flock(&file, "-n"));
        file
    };
    let one = held(0);
    run(at());
    assert_eq!(
        told(d.path()),
        vec![is("PreToolUse", "a-hooks", "21.1", 1); 3]
    );
    // all of them held: nothing is counted and nothing waits
    let rest: Vec<_> = (1..BESIDE).map(held).collect();
    run(at());
    assert_eq!(told(d.path()).len(), 3);
    drop((one, rest));
    // a file where the directory should be
    std::fs::write(d.join("plain"), "").unwrap();
    add(
        &d.join("plain"),
        "PreToolUse",
        &[("a-hooks", 0.02, 0.01)],
        at(),
    );
    assert_eq!(read(&d.join("plain"), (0.0, 1e12)), []);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Would catch a guard's processor seconds lost or given to another, and a file of an older guard passed over, misread or kept for good.
#[test]
fn a_guard_s_processor_seconds_are_kept_by_their_record() {
    let d = crate::tempdir::TempDir::new("guard-times-cpu");
    let run = |timings: &[_]| add(d.path(), "PreToolUse", timings, at());
    run(&[("a-hooks", 0.02, 0.019), ("b-hooks", 0.02, 0.001)]);
    run(&[("a-hooks", 0.06, 0.055)]);
    let told = |guard: &str| {
        let all = read(d.path(), (0.0, 1e12)).into_iter();
        let its = all.filter(|c| c.guard == guard);
        its.map(|c| c.cpu).sum::<Option<f64>>()
    };
    assert!((told("a-hooks").unwrap() - 0.074).abs() < 1e-9);
    assert!((told("b-hooks").unwrap() - 0.001).abs() < 1e-9);
    let (name, file) = ("2026-12-09T06:30:00Z.0", d.join(BARE));
    std::fs::create_dir_all(&file).unwrap();
    let all = std::fs::read(d.join(DIR).join(name)).unwrap();
    std::fs::write(file.join(name), all[..COUNTS].repeat(2)).unwrap();
    let all = read(d.path(), (0.0, 1e12));
    assert_eq!(all.iter().filter(|c| c.cpu.is_none()).count(), 4);
    add(
        d.path(),
        "Stop",
        &[],
        at() + KEEP + Duration::from_secs(600),
    );
    assert!(!file.join(name).exists());
}
