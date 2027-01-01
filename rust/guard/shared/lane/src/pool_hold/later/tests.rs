// Which waits are not soon, on values: a tree of task files, the holds and switches beside it, and what is left of a feature.

use super::*;
use crate::pool_hold::{self, run};
use karo_os::tempdir::TempDir;

const FAR: &str = "description: it is counted once. (waits: 2999-01-01T00:00Z)\n";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The task `id`, done where its name says so, with `fields` beside its title.
fn task(root: &Path, id: &str, fields: &str) {
    let dir = match (id.strip_prefix('F'), fields.contains("verify:")) {
        (Some(_), true) => "specs/open/features/9-x/tasks/closed",
        (Some(_), false) => "specs/open/features/9-x/tasks",
        _ => "specs/open/standalone-tasks",
    };
    // a task open with no type is no task file
    let typed = match fields.contains("type:") {
        true => "",
        false => "type: Lane\nkind: local/tooling\n",
    };
    let text = format!("---\nid: {id}\ntitle: the work\n{typed}{fields}---\n\nIt.\n");
    put(root, &format!("{dir}/{id}.md"), &text);
}

fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let root = TempDir::new(&format!("later-{tag}"));
    let common = root.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    put(&root, "specs/open/features/9-x/spec.md", "# X\n");
    let d = root.join("specs/open/features/9-x");
    (root, common, d)
}

fn hold(common: &Path, name: &str, until: Option<u64>, on: &[&str]) {
    let on: Vec<String> = on.iter().map(|w| (*w).to_owned()).collect();
    let by = ("the reason", "2026-12-31T00:00:00Z");
    pool_hold::set_as(common, &[name.to_owned()], by, (until, &on)).unwrap();
}

fn days(n: u64) -> u64 {
    let now = std::time::SystemTime::now();
    let now = now.duration_since(std::time::UNIX_EPOCH).unwrap();
    now.as_secs() + n * 86_400 + 60
}

// The GM's four cases of 2026-12-31: one left and held, one left that can be worked, several left and all held, and a feature never begun.
// Asserts FEATURE_TASK_CAP.moved_only_at_close.
#[test]
fn a_feature_is_named_only_where_all_it_has_left_waits_for_something_not_soon() {
    let (root, common, d) = world("four");
    let said = || idle(&root, Some(&common)).pop().map(|i| i.said);
    task(&root, "F9.T01", "");
    hold(&common, "9 T01", None, &["session"]);
    assert_eq!(said(), None, "never begun");
    task(&root, "F9.T02", "verify: done 2026-12-31\n");
    let one = said().unwrap();
    assert!(one.starts_with("9-x has nothing left to work now: T01, held on session (the reason). Where its goal is met"), "{one}");
    let held_2 = one.contains("without asking: make task-move F=9 TO=standalone");
    assert!(held_2, "{one}");
    task(&root, "F9.T03", FAR);
    let two = said().unwrap();
    let held_3 =
        two.contains("T01, held on session (the reason); T03, it waits until 2999-01-01T00:00");
    assert!(held_3, "{two}");
    task(&root, "F9.T04", "");
    assert_eq!(said(), None, "T04 can be worked");
    // held for a month it waits too, and one that a builder has is at work, whatever its hold says
    hold(&common, "9 T04", Some(days(30)), &[]);
    let ids = idle(&root, Some(&common)).pop().unwrap().ids;
    assert_eq!(ids, ["T01", "T03", "T04"]);
    let pool = |tasks: &str| {
        let row = format!("{{\"trees\": [{{\"tree\": \"/nowhere/b1\", \"feature\": \"9-x\", \"tasks\": [{tasks}], \"since\": \"2026-12-31T00:00:00Z\"}}]}}");
        put(&root, ".git/builder-pool.json", &row);
    };
    pool("\"T04\"");
    assert_eq!(said(), None, "a builder has T04");
    pool("");
    // what waits on a task is as late as it
    task(&root, "F9.T05", "waits-on: F9.T04\n");
    task(&root, "F9.T06", "waits-on: F9.T05\n");
    assert_eq!(Look::with_waiters(&d, "T4"), ["T04", "T05", "T06"]);
    // a phase of its shape not ended is the first thing the close asks for
    put(
        &root,
        "specs/open/features/9-x/spec.md",
        "# X\n\n**Shape**: Overhaul\n",
    );
    let gated = said().unwrap();
    let held_4 = gated.contains(
        "make feature-shape F=9 GATE=1 (its phase `design` is not ended), then make task-move",
    );
    assert!(held_4, "{gated}");
}

// Catches a wait that ends soon, or that the pool's own state makes, read as one that is not; a wait on a late task read as none; and two tasks
// that wait on each other followed for ever.
// Asserts FEATURE_TASK_CAP.late_task_split_out.
#[test]
fn what_is_late_what_is_only_held_and_what_is_soon() {
    let (root, common, _) = world("kinds");
    let wait = |id: &str| {
        let look = Look::new(&root, Some(&common));
        let task = look.open(id).unwrap();
        look.wait(&task)
    };
    let late = |id: &str| matches!(wait(id), Some(Wait::Late(_)));
    let held = |id: &str| matches!(wait(id), Some(Wait::Held(_)));
    task(&root, "S1", FAR);
    task(&root, "S2", "waits-on: S1\n");
    task(&root, "S3", "waits-on: S4\n");
    task(&root, "S4", "waits-on: S3\n");
    assert!(late("S1") && late("S2"));
    assert_eq!(
        wait("S2").unwrap().why(),
        "it waits on S1: it waits until 2999-01-01T00:00:00Z"
    );
    assert_eq!(wait("S3"), None);
    for id in ["S5", "S6", "S7", "S8", "S9"] {
        task(&root, id, "");
    }
    hold(&common, "standalone S5", Some(days(2)), &[]);
    hold(&common, "standalone S6", Some(days(DAYS)), &[]);
    hold(&common, "standalone S7", None, &["run"]);
    hold(&common, "standalone S8", None, &["GM:Q7"]);
    hold(&common, "standalone S9", None, &["F12"]);
    assert_eq!((wait("S5"), wait("S7")), (None, None));
    assert!(late("S6") && held("S8") && held("S9"));
    // held itself, and waiting on one that is late: late
    task(&root, "S8", "waits-on: S9, S1\n");
    assert!(late("S8"));
    task(&root, "S10", "waits-on: S9\n");
    assert!(held("S10"));
    assert!(run::list(&common).is_none());
}

// Catches the map's own feature losing its tasks while map work is off: they are late, and nothing of it is other work.
// Asserts FEATURE_TASK_CAP.late_task_split_out.
#[test]
fn a_task_of_a_kind_on_hold_is_late_and_its_own_kind_is_no_other_work() {
    let (root, common, d) = world("category");
    let off =
        r#"{"map-work": {"state": "off", "why": "tooling first", "utc": "2026-12-17T00:00:00Z"}}"#;
    karo_os::testkit::knobs::write(&root, off);
    task(&root, "F9.T01", "type: Lane, Map\nkind: local/map\n");
    task(
        &root,
        "F9.T02",
        "type: Map\nkind: local/map\nverify: done 2026-12-31\n",
    );
    let look = Look::new(&root, Some(&common));
    let why = look.wait(&look.open("F9.T01").unwrap()).unwrap();
    let held = matches!(&why, Wait::Late(w) if w.contains("the category map is on hold"));
    assert!(held, "{why:?}");
    assert!(!look.other_work(&d, "T01", false));
    task(
        &root,
        "F9.T03",
        "type: Lane\nkind: local/tooling\nverify: done 2026-12-31\n",
    );
    assert!(look.other_work(&d, "T01", false));
    assert!(!look.other_work(&d, "T01", true), "none is open");
    task(&root, "F9.T04", "type: Lane\nkind: local/tooling\n");
    assert!(look.other_work(&d, "T01", true));
}

// Would catch a waiting hand-in counted under another feature, or with other tasks.
// Asserts FEATURE_TASK_CAP.moved_only_at_close.
#[test]
fn a_hand_in_is_read_by_its_feature_and_tasks() {
    let h = crate::lane_log::HandIn {
        feature: "900".to_owned(),
        tasks: vec!["T1".to_owned()],
        commit: "abc".to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    assert_eq!(super::of_hand_in(&h), (&h.feature, &h.tasks));
}
