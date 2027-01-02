use karo_os::tempdir::TempDir;

use super::{first_briefs, section, Told, KEPT};

fn git(root: &std::path::Path, date: &str, args: &[&str]) {
    let out = karo_gate_task_base::git_command()
        .current_dir(root)
        .env("GIT_COMMITTER_DATE", date)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}");
}

fn task(id: &str, fields: &str) -> String {
    format!("---\nid: {id}\ntitle: a task\ntype: Check\n{fields}---\n")
}

// Catches a wait counted in anything but tasks finished since the filing, a newer task's finish not told apart, and a start not ending a
// wait.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn each_kind_waits_in_tasks_finished_and_newer_ones_pass_it() {
    let dir = TempDir::new("waits-by-kind");
    let root = dir.path();
    let open = root.join("specs/open/standalone-tasks");
    let closed = root.join("specs/closed/standalone-tasks");
    std::fs::create_dir_all(&open).unwrap();
    std::fs::create_dir_all(&closed).unwrap();
    assert_eq!(section(root, &root.join(".git"), 2e9), "");
    git(root, "", &["init", "-q", "-b", "staging"]);
    let commit = |day: &str| {
        git(root, day, &["add", "-A"]);
        git(root, day, &["commit", "-q", "-m", "c"]);
    };
    let bug = "bugfix: yes\nseverity: critical 2026-12-31\n";
    std::fs::write(open.join("S1.md"), task("S1", bug)).unwrap();
    std::fs::write(open.join("S2.md"), task("S2", "")).unwrap();
    commit("2027-01-01T00:00:00Z");
    std::fs::write(open.join("S3.md"), task("S3", "")).unwrap();
    commit("2027-01-02T00:00:00Z");
    for (day, id) in [
        ("2027-01-03T00:00:00Z", "S3"),
        ("2027-01-05T00:00:00Z", "S2"),
    ] {
        std::fs::rename(
            open.join(format!("{id}.md")),
            closed.join(format!("{id}.md")),
        )
        .unwrap();
        commit(day);
    }
    let brief =
        "{\"utc\":\"2027-01-04T00:00:00Z\",\"event\":\"brief\",\"detail\":\"standalone S2\"}\n";
    std::fs::write(root.join(".git/builder-pool.log"), brief).unwrap();
    let said = section(
        root,
        &root.join(".git"),
        karo_os::iso::epoch("2027-01-06T00:00:00Z"),
    );
    let bug_waits = "  critical bug: 1 waiting, 2 at the middle, 2 longest; 1 passed by newer, 1 of them at the middle, 1 at the most\n";
    assert!(said.contains(bug_waits), "{said}");
    let held = said.contains("queue: 2 tasks finished since the number ordered it");
    assert!(held, "{said}");
    let stuck = "  critical bug: 1 filed, 0 started, 2 at the middle; 0 waited over 50";
    assert!(said.contains(stuck), "{said}");
    let held_2 =
        said.contains("  other work: 2 filed, 1 started, 1 at the middle; 0 waited over 50");
    assert!(held_2, "{said}");
}

// Catches a batch's brief read as one feature's, and a later brief taken for the first.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn the_first_brief_of_each_task_is_its_start() {
    let row = |h: u32, d: &str| {
        format!("{{\"utc\":\"2027-01-01T0{h}:00:00Z\",\"event\":\"brief\",\"detail\":\"{d}\"}}\n")
    };
    let log = row(1, "502 T061,T62")
        + &row(2, "batch 503:T4")
        + &row(3, "502 T62")
        + &row(4, "main")
        + "\"event\":\"brief\" torn\n";
    let got = first_briefs(&karo_lane::lane_log::parse_lines(&log));
    let ids: Vec<&str> = got.keys().map(String::as_str).collect();
    assert_eq!(ids, ["F502.T61", "F502.T62", "F503.T4"]);
    assert!(got["F502.T62"] < got["F503.T4"] + 1.0 && got["F502.T62"] < got["F503.T4"]);
}

// Would catch a header printed over no kind at all.
#[test]
fn a_history_with_nothing_waiting_says_nothing() {
    let none = std::collections::BTreeMap::new();
    assert_eq!(super::report(&[], &none, 0.0), "");
}

// Would catch a feature's task counted under its bare number, so that two features' `T01` read as one.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_feature_s_task_is_counted_by_its_feature_and_number() {
    let dir = TempDir::new("waits-by-kind-feature");
    let root = dir.path();
    git(root, "", &["init", "-q", "-b", "staging"]);
    let home = root.join("specs/open/features/9001-x/tasks");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("F9001.T01.md"), task("F9001.T01", "")).unwrap();
    git(root, "2027-01-01T00:00:00Z", &["add", "-A"]);
    git(root, "2027-01-01T00:00:00Z", &["commit", "-q", "-m", "c"]);
    let now = karo_os::iso::epoch("2027-01-02T00:00:00Z");
    let said = super::section(root, &root.join(".git"), now);
    assert!(said.contains("other work: 1 waiting"), "{said}");
}

// Catches the history walked whole at each ask, a kept walk that differs from a whole one, and one gone on with where the branch was moved
// to another line.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
// SLOW: whether a branch's line goes on is git's to say, of commits it made
#[test]
fn the_history_is_kept_and_gone_on_from_where_it_was_read() {
    let dir = TempDir::new("waits-by-kind-kept");
    let root = dir.path();
    let common = root.join(".git");
    let open = root.join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&open).unwrap();
    git(root, "", &["init", "-q", "-b", "staging"]);
    let file = |id: &str| {
        std::fs::write(open.join(format!("{id}.md")), task(id, "")).unwrap();
        git(root, "2027-01-01T00:00:00Z", &["add", "-A"]);
        git(root, "2027-01-01T00:00:00Z", &["commit", "-q", "-m", id]);
    };
    let now = karo_os::iso::epoch("2027-01-06T00:00:00Z");
    let ask = || section(root, &common, now);
    let kept =
        || -> Told { serde_json::from_slice(&std::fs::read(common.join(KEPT)).unwrap()).unwrap() };
    let ids = |t: &Told| t.lives.keys().cloned().collect::<Vec<_>>().join(" ");
    file("S1");
    assert!(ask().contains("  other work: 1 waiting"));
    // a life the history does not hold stays through the next walk only where that walk goes on from the last
    let mut told = kept();
    let marked = told.lives["S1"].clone();
    told.lives.insert("S9".to_owned(), marked);
    std::fs::write(common.join(KEPT), serde_json::to_vec(&told).unwrap()).unwrap();
    file("S2");
    assert!(ask().contains("  other work: 3 waiting"));
    assert_eq!(ids(&kept()), "S1 S2 S9");
    // what another reading of the history left is not gone on with
    told = kept();
    assert_eq!(
        told.by,
        super::reader(karo_records::features::lookup::ID_RULE)
    );
    told.by = super::reader("another rule of a task's id");
    std::fs::write(common.join(KEPT), serde_json::to_vec(&told).unwrap()).unwrap();
    assert!(ask().contains("  other work: 2 waiting"));
    assert_eq!(ids(&kept()), "S1 S2");
    assert_eq!(ask(), ask());
    // another line, whose tip came of the same start
    git(root, "", &["reset", "-q", "--hard", "HEAD~1"]);
    file("S3");
    assert!(ask().contains("  other work: 2 waiting"));
    assert_eq!(ids(&kept()), "S1 S3");
    let on = kept();
    std::fs::remove_file(common.join(KEPT)).unwrap();
    let _ = ask();
    assert_eq!(kept(), on, "a walk gone on with is the whole one's");
}
