// The builder count's own step on fixture histories, and its record written where the queue's count reads it.

use serde_json::{json, Value};

use super::{seen, Adjuster, Seen, PIDS_UP_S, SLOT_RATE_S, STEP_GAP_S};
use karo_lane::builder_auto;

const GIB: u64 = 1 << 30;

// A history of samples every ten seconds over `secs`, ending at `end`, `slots` of 2048 process slots in use at each.
fn hist(end: u64, secs: u64, slots: impl Fn(u64) -> u64) -> Vec<Seen> {
    let at = |i| end - secs + i * 10;
    (0..=secs / 10)
        .map(|i| seen(&row(slots(at(i))), at(i)))
        .collect()
}

// A calm row with the process slots at `current` of 2048.
fn row(current: u64) -> Value {
    json!({"host": {"io_full": [0.0, 0.0, 1.0]}, "others": [], "held": ["a", "b"],
        "pids": {"current": current, "max": 2048}})
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_step_is_written_where_the_queue_reads_it_and_on_the_lane_s_log() {
    let dir = karo_os::tempdir::TempDir::new("adjust-write");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let mut a = Adjuster::new();
    let mut hot = row(1500);
    let said = a.after(&common, &mut hot, 1_795_694_400, 4, 10).unwrap();
    assert_eq!(said, "2026-11-26T12:00:00Z builders 4 -> 3 (ceiling 4): the container's process slots: 1500 of 2048 tasks in use (pids.current), over 0.7 of pids.max (1433)");
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(
        (
            rec["count"].as_u64(),
            rec["from"].as_u64(),
            rec["at"].as_u64()
        ),
        (Some(3), Some(4), Some(1_795_694_400))
    );
    let lane: Value = serde_json::from_str(
        std::fs::read_to_string(karo_lane::lane_log::write::path(&common))
            .unwrap()
            .trim(),
    )
    .unwrap();
    assert_eq!(
        (
            lane["event"].as_str(),
            lane["knob"].as_str(),
            lane["from"].as_str(),
            lane["to"].as_str()
        ),
        (Some("knob"), Some("builders-auto"), Some("4"), Some("3"))
    );
    assert_eq!(lane["figures"]["pids"]["current"], 1500);
    // inside the gap: nothing; past it, still short: down to the floor, and at the floor nothing more
    assert_eq!(a.after(&common, &mut hot, 1_795_694_410, 4, 10), None);
    assert!(a
        .after(&common, &mut hot, 1_795_694_400 + STEP_GAP_S, 4, 10)
        .unwrap()
        .contains("builders 3 -> 2"));
    assert_eq!(
        a.after(&common, &mut hot, 1_795_694_400 + 3 * STEP_GAP_S, 4, 10),
        None
    );
    // the history is kept to its window
    assert!(a.hist.first().unwrap().at >= 1_795_694_400 + 3 * STEP_GAP_S - PIDS_UP_S - 10);
    // the lane's log unwritable: the step still lands, and its line says so
    let blocked = dir.join("blocked");
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("karo-lane"), "a file where the folder goes").unwrap();
    let said = Adjuster::new()
        .after(&blocked, &mut hot, 1_795_694_400, 4, 10)
        .unwrap();
    assert!(said.contains(" (the lane's log: "), "{said}");
    assert_eq!(builder_auto::record(&blocked).unwrap()["count"], 3);
}

// The clone `common` with a pool of `trees` (each held by `461 T1`) and an event log `log` holding `lines`.
fn pool_with(common: &std::path::Path, trees: &[&str]) {
    std::fs::create_dir_all(common.join("karo-events")).unwrap();
    let trees: Vec<Value> = trees
        .iter()
        .map(|t| json!({"tree": format!("/c/{t}"), "feature": "461", "tasks": ["T1"], "since": ""}))
        .collect();
    std::fs::write(
        common.join(karo_text::builder_pool::FILE),
        json!({ "trees": trees }).to_string(),
    )
    .unwrap();
}

fn wait_line(tree: &str, t0: &str, t1: &str, scratch: bool) -> String {
    let mut v = json!({"ev": "Phase", "src": "rust", "step": "slot-wait", "t0": t0, "t1": t1, "clone": format!("/c/{tree}")});
    if scratch {
        v["scratch"] = Value::Bool(true);
    }
    format!("{v}\n")
}

fn append(path: &std::path::Path, text: &str) {
    use std::io::Write as _;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    f.write_all(text.as_bytes()).unwrap();
}

#[test]
fn a_sample_reads_the_pool_trees_slot_waits_a_tree_hour_from_the_event_logs_as_they_grow() {
    // 2026-11-26T12:00:00Z
    let t = 1_795_694_400;
    let dir = karo_os::tempdir::TempDir::new("adjust-slots");
    let common = dir.join("git");
    pool_with(&common, &["c-t1", "c-t2"]);
    let log = common.join("karo-events/461-landing-lane.jsonl");
    // a wait written before the sampler started is not read back, since the logs are too large to read whole
    append(
        &log,
        &wait_line(
            "c-t1",
            "2026-11-26T11:59:00Z",
            "2026-11-26T11:59:50Z",
            false,
        ),
    );
    let mut a = Adjuster::new();
    let mut row = json!({"held": ["461 T1", "461 T2"]});
    a.after(&common, &mut row, t, 4, 10);
    assert_eq!(row["slot_wait"]["wait_min"], 0.0);
    // within the window: a pool tree's two minutes, plus half of one straddling the window's start; the lane's tree, a scratch
    // hold, another event and a line not yet ended are not counted - in a new log as in the old
    append(
        &log,
        &wait_line(
            "c-t1",
            "2026-11-26T12:00:10Z",
            "2026-11-26T12:02:10Z",
            false,
        ),
    );
    append(
        &log,
        &wait_line(
            "karo-backlog-lane",
            "2026-11-26T12:00:10Z",
            "2026-11-26T12:09:10Z",
            false,
        ),
    );
    append(
        &log,
        &wait_line("c-t2", "2026-11-26T12:00:10Z", "2026-11-26T12:09:10Z", true),
    );
    append(
        &log,
        "{\"ev\":\"Phase\",\"step\":\"build\",\"note\":\"slot-wait\"}\n",
    );
    let other = common.join("karo-events/464-three-tiers.jsonl");
    append(
        &other,
        &wait_line(
            "c-t2",
            "2026-11-26T11:59:00Z",
            "2026-11-26T12:01:00Z",
            false,
        ),
    );
    append(
        &other,
        "{\"ev\":\"Phase\",\"step\":\"slot-wait\",\"t0\":\"2026-11-26T12:00:00Z\"",
    );
    let mut at = t;
    for _ in 0..60 {
        at += 10;
        row = json!({"held": ["461 T1", "461 T2"]});
        a.after(&common, &mut row, at, 4, 10);
    }
    // 10 min of samples at two trees: 1/3 tree-hour; the waits inside the window from 12:00:00 to 12:10:00: 2 + 1 min
    let r = &row["slot_wait"];
    assert_eq!(r["wait_min"], 3.0, "{r}");
    assert_eq!(
        r["tree_h"].as_f64().map(|h| (h * 3.0 * 100.0).round()),
        Some(100.0),
    );
    assert_eq!(r["per_tree_hour"].as_f64().map(f64::round), Some(9.0),);
    // the half line ended: read once it is whole; ten seconds on, the window from 12:00:10 holds 120 + 50 + 50 s of the three
    append(
        &other,
        ",\"t1\":\"2026-11-26T12:01:00Z\",\"clone\":\"/c/c-t2\"}\n",
    );
    row = json!({"held": ["461 T1", "461 T2"]});
    a.after(&common, &mut row, at + 10, 4, 10);
    assert_eq!(row["slot_wait"]["wait_min"], 220.0 / 60.0,);
    // past the window the waits are gone; no tree held is no reading
    row = json!({"held": []});
    let late = at + SLOT_RATE_S + 200;
    a.hist.clear();
    a.after(&common, &mut row, late, 4, 10);
    assert_eq!(row["slot_wait"]["per_tree_hour"], Value::Null);
    assert_eq!(row["slot_wait"]["wait_min"], 0.0);
}

#[test]
fn a_log_is_read_only_by_its_whole_lines_and_again_from_its_start_once_rewritten_shorter() {
    let dir = karo_os::tempdir::TempDir::new("adjust-slot-logs");
    let common = dir.join("git");
    pool_with(&common, &["c-t1"]);
    let mut w = super::slots::Waits::default();
    w.scan(&common);
    let log = common.join("karo-events/461-landing-lane.jsonl");
    let line = wait_line(
        "c-t1",
        "2026-11-26T12:00:00Z",
        "2026-11-26T12:01:00Z",
        false,
    );
    // a first line not yet ended: nothing taken
    append(&log, line.trim_end());
    w.scan(&common);
    assert!(w.waits.is_empty());
    append(&log, "\n");
    // a torn line naming a wait is no wait
    append(&log, "{\"step\":\"slot-wait\",\"t0\n");
    w.scan(&common);
    assert_eq!(w.waits.len(), 1);
    // rewritten shorter: read from its start
    std::fs::write(&log, "{}\n").unwrap();
    w.scan(&common);
    append(&log, &line);
    w.scan(&common);
    assert_eq!(w.waits.len(), 2);
    assert!((w.within(1_795_694_400.0, 1_795_694_430.0) - 60.0).abs() < 1e-6);
    w.prune(1_795_694_461.0);
    assert!(w.waits.is_empty());
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_sampler_re_run_takes_its_history_back_from_its_own_samples_file() {
    let dir = karo_os::tempdir::TempDir::new("adjust-seed");
    let file = dir.join("mem-samples.jsonl");
    let end: u64 = 1_796_200_000;
    let mut text = String::from("{\"utc\": \"a partial line\"\n");
    // a row older than the window is left; a row without a time is skipped
    for at in (end - PIDS_UP_S - 600..end).step_by(10) {
        let utc = super::super::utc(at);
        text +=
            &json!({"utc": utc, "host": {"io_full": [0.0, 0.0, 0.5]}, "others": [], "held": ["a"]})
                .to_string();
        text.push('\n');
    }
    text += "{\"host\": {}}\nnot json\n";
    std::fs::write(&file, text).unwrap();
    let a = Adjuster::seeded(&file, end, 10);
    assert_eq!(a.hist.first().map(|s| s.at), Some(end - PIDS_UP_S - 10));
    assert_eq!(a.hist.last().map(|s| s.at), Some(end - 10));
    assert_eq!(a.hist[0].held, 1);
    // a fresh adjuster has none, so without the seed a step up would wait its 10 minutes after every re-run
    assert!(Adjuster::new().hist.is_empty());
    // a missing file seeds nothing
    assert!(Adjuster::seeded(&dir.join("none"), end, 10).hist.is_empty());
}

mod climb;
mod limit;
mod lines;
mod pids;
mod reported;
