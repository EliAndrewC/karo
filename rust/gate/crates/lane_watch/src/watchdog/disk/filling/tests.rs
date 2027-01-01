// A disk under its floor, or falling toward it from day to day, is a finding, for each disk once and then hourly; one that only breathes
// is none. A sweep that reached no build folder is said first.

use std::fmt::Write as _;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{found, Bounds, IMAGE_FLOOR_GB, KIND, TMP_LOW_GB};

const HOUR: f64 = 3600.0;
const BOUNDS: (f64, f64) = (3.0 * HOUR, HOUR);

fn start() -> f64 {
    karo_os::iso::parse("2026-12-24T00:00:00Z").unwrap()
}

// A sweep's line `hour` hours in: the gigabytes each disk was freed and has left.
fn sweep(hour: f64, image: (f64, f64), tmp: (f64, f64)) -> Value {
    json!({
        "utc": super::stamp(start() + hour * HOUR),
        "secs": 681,
        "cut": false,
        "folders": {"reached": 9, "of": 9},
        "freed": {"image": image.0 * 1e9, "tmp": tmp.0 * 1e9},
        "free_after": image.1 * 1e9,
        "tmp_free_after": tmp.1 * 1e9,
        "passed": {
            "image": {"largest": [{"folder": "b3", "bytes": 8.1e9, "why": "its own build runs"}], "unsized": 2},
            "tmp": {"largest": [], "unsized": 0},
        },
    })
}

// One that ran out of time with none of its nine folders reached.
fn unreached(hour: f64, free: f64) -> Value {
    let mut line = sweep(hour, (0.0, free), (0.0, 90.0));
    line["cut"] = json!(true);
    line["folders"]["reached"] = json!(0);
    line
}

// Sweeps of an image left with each of `free`, `step` hours apart.
fn image(step: f64, free: &[f64]) -> Vec<Value> {
    let hours = (0..free.len()).map(|i| step * f64::from(u32::try_from(i).unwrap()));
    let lines = hours.zip(free);
    lines
        .map(|(h, free)| sweep(h, (0.0, *free), (0.0, 90.0)))
        .collect()
}

// The findings `hour` hours in on a record of `lines`, the watchdog's log being `log`.
fn ask(lines: &[Value], log: &[Value], hour: f64) -> Vec<super::Finding> {
    let common = TempDir::new("watchdog-filling");
    std::fs::create_dir_all(common.join("karo-lane")).unwrap();
    let text: String = lines.iter().fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    });
    std::fs::write(common.join("karo-lane/disk-sweep.jsonl"), text).unwrap();
    let now = start() + hour * HOUR;
    found(&common, log, now, BOUNDS, &Bounds::of(&|_| None))
}

fn said(finding: &super::Finding) -> Value {
    json!({"event": "wake", "found": [{"kind": KIND, "evidence": finding.evidence}]})
}

// Catches a short disk left unsaid, whatever its last sweep freed, or said without its space or what fills it.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_disk_under_its_floor_is_said_with_its_space_and_what_was_passed_over() {
    let short = sweep(10.0, (0.2, IMAGE_FLOOR_GB - 9.0), (0.0, 90.0));
    let got = ask(std::slice::from_ref(&short), &[], 10.1);
    assert_eq!(got.len(), 1);
    for part in [
        "output) has 21.0 GB free, under 30 GB; the disk sweep ended at 2026-12-24T10:00:00Z freed 0.2 GB",
        "b3 8.1 GB (its own build runs); 2 more not sized, as of 2026-12-24T10:00:00Z - ",
    ] {
        assert!(got[0].line.contains(part), "{part}: {}", got[0].line);
    }
    // a sweep that freed something, and left more than the one before, sized nothing: the folders are the last sized
    let mut freed = sweep(11.0, (5.0, 26.0), (0.0, 90.0));
    freed["passed"] = json!({});
    let more = [short.clone(), freed.clone()];
    // once an hour, counted from the first such sweep, whatever sweeps end meanwhile
    assert!(ask(&[short], &[said(&got[0])], 10.9).is_empty());
    let again = ask(&more, &[said(&got[0])], 11.1);
    assert!(again[0].line.contains("as of 2026-12-24T10:00:00Z"));
    assert!(ask(&[freed], &[], 11.1)[0].line.contains("none sized - "));
    // `/tmp` by its own bound
    let tmp = ask(
        &[sweep(10.0, (0.0, 90.0), (0.0, TMP_LOW_GB - 1.0))],
        &[],
        10.1,
    );
    assert!(
        tmp[0].line.contains("/tmp has 19.0 GB free") && tmp[0].line.contains("none sized, as")
    );
}

// Catches the finding of 2026-12-26 and 2026-12-27 come back: builds took over 20 GB in three sweeps, and gave them back.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_disk_that_only_breathes_says_nothing() {
    let day = [106.9, 98.0, 95.1, 84.8, 107.7, 113.7, 85.9, 95.6];
    let days = image(3.0, &[day, day, day].concat());
    for n in 1..=days.len() {
        let at = 3.0 * f64::from(u32::try_from(n).unwrap()) - 2.9;
        assert_eq!(ask(&days[..n], &[], at), [], "after {n} sweeps");
    }
}

// Catches the warnings of 2026-12-29: one log took /tmp from 48.0 to 22.9 GB free, and with the space given back by 07:14 the disk was
// still said to fill, hourly for a day, a second smaller dip at 10:50 among them.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_dip_given_back_is_not_forecast_from() {
    let record = [
        (0.0, 55.0),
        (24.0, 51.9),
        (52.85, 48.0),
        (53.85, 22.9),
        (55.23, 43.7),
        (55.83, 42.9),
        (58.83, 36.0),
    ]
    .map(|(h, free)| sweep(h, (0.0, 160.0), (0.0, free)));
    assert_eq!(ask(&record[..4], &[], 53.9).len(), 1);
    for (n, at) in [(5, 55.3), (6, 55.9), (7, 58.9)] {
        assert_eq!(ask(&record[..n], &[], at), [], "after {n} sweeps");
    }
}

// Catches a forecast that did not come true told again, or one kept quiet though the disk went lower since, or a short disk kept quiet.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_forecast_that_did_not_come_true_is_not_told_again() {
    let fall = image(12.0, &[90.0, 80.0, 70.0, 70.0, 45.0]);
    let told = ask(&fall, &[], 48.1);
    let log = [said(&told[0])];
    // its time was 07:12 of the third day: at 08:00 the disk stands no lower
    let then = |free: &[(f64, f64)]| {
        let later = free
            .iter()
            .map(|(h, free)| sweep(*h, (0.0, *free), (0.0, 90.0)));
        fall.iter().cloned().chain(later).collect::<Vec<_>>()
    };
    // fails with: no fall in the last hours
    assert_eq!(ask(&then(&[(56.0, 45.0)]), &[], 56.1), []);
    let again = then(&[(54.0, 48.0), (56.0, 45.0)]);
    assert_eq!(ask(&again, &[], 56.1).len(), 1);
    assert_eq!(ask(&again, &log, 56.1), []);
    assert_eq!(
        ask(&then(&[(54.0, 48.0), (56.0, 40.0)]), &log, 56.1).len(),
        1
    );
    assert_eq!(ask(&then(&[(56.0, 29.0)]), &log, 56.1).len(), 1);
}

// Catches a disk filling from day to day said only once it is short, or said where it recovers, has too short a record, or would take
// longer than a day.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_low_point_that_falls_to_the_floor_within_a_day_is_said_with_when() {
    // the low point of the first day 70 GB, of the second 45: 15 more at 25 a day is 14.4 hours
    let fall = image(12.0, &[90.0, 80.0, 70.0, 60.0, 45.0]);
    let got = ask(&fall, &[], 48.1);
    assert_eq!(got.len(), 1);
    let when = "45.0 GB free, under 30 GB by 2026-12-26T12:00:00Z at this rate: it fell from 60.0 GB at 2026-12-25T12:00:00Z, and the low \
                point of the day before was 70.0 GB;";
    assert!(got[0].line.contains(when), "{}", got[0].line);
    for (step, free, why) in [
        (12.0, [90.0, 80.0, 70.0, 45.0, 46.0], "it left more free"),
        (11.0, [90.0, 80.0, 70.0, 60.0, 45.0], "under two days"),
        (12.0, [90.0, 80.0, 60.0, 50.0, 46.0], "over a day off"),
        (12.0, [90.0, 80.0, 70.0, 29.0, 29.0], "under it now"),
        (12.0, [90.0, 40.0, 40.0, 60.0, 50.0], "no fall"),
    ] {
        let got = ask(&image(step, &free), &[], step * 4.0 + 0.1);
        let trend = got.iter().any(|f| f.line.contains("at this rate"));
        assert!(!trend, "{why}");
    }
    // a disk that has stood since it fell is not filling
    let flat = image(12.0, &[90.0, 80.0, 70.0, 45.0, 45.0]);
    assert_eq!(ask(&flat, &[], 48.1), []);
    // a dip under the floor was said as it stood: the disk back above it is not falling
    let dip = image(10.0, &[90.0, 80.0, 70.0, 60.0, 29.0, 60.0, 50.0]);
    assert_eq!(ask(&dip, &[], 60.1), []);
}

// Catches a sweep that came to no build folder left unsaid while the disk has room, said again each hour while its mend is on the way, or
// said after the disk's own finding.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_that_reached_no_build_folder_is_said_first_and_then_daily() {
    let lines = [
        sweep(3.0, (2.0, 100.0), (0.0, 90.0)),
        unreached(4.0, 96.4),
        unreached(5.0, 82.6),
    ];
    let first = ask(&lines[..2], &[], 4.1);
    assert_eq!(first.len(), 1);
    let line = "ended at 2026-12-24T04:00:00Z reached none of the 9 build folders: its 681 s ran out first, so it gave none of their \
                space back (96.4 GB free) - ";
    assert!(first[0].line.contains(line), "{}", first[0].line);
    let log = [said(&first[0])];
    assert_eq!(ask(&lines, &log, 5.1), []);
    let next = [lines.to_vec(), vec![unreached(28.0, 80.0)]].concat();
    assert_eq!(ask(&next, &log, 28.1).len(), 1);
    let short = ask(&[unreached(4.0, 9.0)], &[], 4.1);
    assert_eq!(short.len(), 2);
    assert!(short[0].line.contains("reached none") && short[1].line.contains("under 30 GB"));
    // one that ended too long ago, that had time left, that found no folder to reach, or whose line has no count
    assert_eq!(ask(&lines[..2], &[], 7.1), []);
    let mut others = [
        unreached(4.0, 96.4),
        unreached(4.0, 96.4),
        unreached(4.0, 96.4),
    ];
    others[0]["cut"] = json!(false);
    others[1]["folders"]["of"] = json!(0);
    others[2]["folders"] = Value::Null;
    for other in others {
        assert_eq!(ask(&[other], &[], 4.1), []);
    }
}

// Catches a lost `builds` setting that leaves every build folder unswept with nothing said, or a project that never had one told of it.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_that_found_no_build_folder_where_others_did_is_said_once_a_day() {
    let bare = |hour: f64, outside: Value| {
        let mut line = sweep(hour, (0.0, 96.4), (0.0, 90.0));
        line["folders"] = json!({"reached": 0, "of": 0});
        line["outside"] = outside;
        line
    };
    let before = sweep(3.0, (2.0, 100.0), (0.0, 90.0));
    let lines = [before.clone(), bare(4.0, json!({})), bare(5.0, json!({}))];
    let first = ask(&lines[..2], &[], 4.1);
    assert_eq!(first.len(), 1);
    let line = "ended at 2026-12-24T04:00:00Z found no build folder, where sweeps before it did, so it gave none of their space back \
                (96.4 GB free) - see that `builds` of [folders]";
    assert!(first[0].line.contains(line), "{}", first[0].line);
    assert_eq!(ask(&lines, &[said(&first[0])], 5.1), []);
    // a project with no folder never had one found, and folders all on the external drive are found
    assert_eq!(ask(&lines[1..], &[], 5.1), []);
    let drive = bare(4.0, json!({"/ext/builds": 0, "/ext/builds/scratch": 0}));
    assert_eq!(ask(&[before.clone(), drive], &[], 4.1), []);
    // the drive's scratch is swept with the setting lost too, as karo's own record would have it
    let scratch = bare(4.0, json!({"/ext/builds/scratch": 0}));
    assert_eq!(ask(&[before, scratch], &[], 4.1).len(), 1);
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn no_record_an_old_sweep_and_a_line_without_the_figures_say_nothing() {
    assert!(ask(&[], &[], 10.0).is_empty());
    let short = sweep(10.0, (0.0, 9.0), (0.0, 9.0));
    assert_eq!(ask(std::slice::from_ref(&short), &[], 10.1).len(), 2);
    // past the bound the missing sweep is what is said, and a clock behind the sweep's says nothing
    assert!(ask(std::slice::from_ref(&short), &[], 13.0).is_empty());
    assert!(ask(&[short], &[], 9.0).is_empty());
    let bare = json!({"utc": "2026-12-24T10:00:00Z", "free_after": 1});
    assert!(ask(&[bare], &[], 10.1).is_empty());
}

// Catches the free space of another disk taken as the low point of the day before, which hides the image's own fall: a line with no
// build folder written before lines named their disk, or one naming another disk than the last does. Before the fall nothing is said.
// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn the_forecast_takes_the_image_s_rows_of_one_disk_alone() {
    let roomy = image(12.0, &[160.0, 159.0, 158.0, 157.0, 156.0]);
    let mut old = sweep(20.0, (0.0, 45.0), (0.0, 90.0));
    old["folders"] = json!({"reached": 0, "of": 0});
    let mut other = sweep(21.0, (0.0, 45.0), (0.0, 90.0));
    other["disk"] = json!(57);
    let mut last = sweep(52.0, (0.0, 155.0), (0.0, 90.0));
    last["disk"] = json!(1809);
    // each alone would hide the fall
    for foreign in [old, other] {
        let mut lines = [&roomy[..2], &[foreign], &roomy[2..]].concat();
        lines.push(last.clone());
        assert!(ask(&lines, &[], 52.1).is_empty());
        let mut fallen = last.clone();
        fallen["utc"] = json!(super::stamp(start() + 53.0 * HOUR));
        fallen["free_after"] = json!(50.0e9);
        lines.push(fallen);
        let got = ask(&lines, &[], 53.1);
        assert!(
            got.iter()
                .any(|f| f.line.contains("has 50.0 GB free, under 30 GB by")),
            "{got:?}"
        );
    }
}
