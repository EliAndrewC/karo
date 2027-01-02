// The queue of a project whose tree nobody moves: the tree stands at an old commit while `staging` and `develop` go on.

use super::*;

use crate::testkit::git;

// The open standalone tasks and features of the tree, committed, and the branches `on` moved onto them.
fn commit(clone: &Path, on: &[&str]) {
    git(clone, &["add", "-A"]);
    git(clone, &["commit", "-q", "-m", "the record"]);
    for branch in on {
        git(
            clone,
            &["update-ref", &format!("refs/heads/{branch}"), "HEAD"],
        );
    }
}

fn task(clone: &Path, at: &str, id: &str, header: &str) {
    let own = format!("---\nid: {id}\ntitle: own work\ntype: Lane\n{header}---\n\nWhy.\n");
    let file = clone.join(format!("specs/{at}/standalone-tasks/{id}.md"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, own).unwrap();
}

fn close(clone: &Path, id: &str) {
    std::fs::remove_file(clone.join(format!("specs/open/standalone-tasks/{id}.md"))).unwrap();
    task(clone, "closed", id, "");
}

fn standalone(r: &Ranking) -> Vec<String> {
    let all = names(&r.work).into_iter();
    all.filter(|n| n.starts_with("standalone ")).collect()
}

const BOTH: [&str; 2] = ["staging", "develop"];

// The case of 2026-12-31: S1 was closed on `develop`, and S2 stood as waiting on it until the tree was moved by hand. Would catch a wait
// read from the tree, one met by `staging` alone, and a task, a home or a feature the tree lacks never offered.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_tree_that_stands_behind_holds_no_task_back_and_hides_none() {
    let (_dir, clone) = world("behind", "");
    answered(&clone);
    commit(&clone, &BOTH);
    let old = git(&clone, &["rev-parse", "HEAD"]);
    task(&clone, "open", "S1", "");
    task(&clone, "open", "S2", "waits-on: S1\n");
    task(&clone, "open", "S3", "waits-on: F9101\n");
    let at = clone.join("specs/open/features/9101-new");
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("spec.md"), crate::testkit::OPEN_SPEC).unwrap();
    karo_os::testkit::tasks::put(&at, "- [ ] T1 its work\n");
    commit(&clone, &BOTH);
    let ranks = || {
        let tip = git(&clone, &["rev-parse", "HEAD"]);
        git(&clone, &["checkout", "-q", "--detach", &old]);
        assert!(!clone.join("specs/open/standalone-tasks").exists());
        let r = ranked(&clone, "");
        git(&clone, &["checkout", "-q", "--detach", &tip]);
        r
    };
    let r = ranks();
    assert_eq!(standalone(&r), ["standalone S1"]);
    assert!(names(&r.work).contains(&"9101 T1".to_owned()));
    // closed on staging alone: the wait stands till its promotion
    close(&clone, "S1");
    commit(&clone, &["staging"]);
    assert_eq!(standalone(&ranks()), Vec::<String>::new());
    // its done commit there, S2's tree starts at staging's tip, which holds it
    let subject = "S1: built";
    git(&clone, &["commit", "-q", "--allow-empty", "-m", subject]);
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(standalone(&ranks()), ["standalone S2"]);
    let tasks = ["S2".to_owned()];
    let start = super::super::super::staging_start::staging_start(&clone, "standalone", &tasks);
    assert!(start.unwrap().contains("whose done commit"));
    git(&clone, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert_eq!(standalone(&ranks()), ["standalone S2"]);
    // a feature its Status closes, then one in the closed folder
    let done = crate::testkit::OPEN_SPEC.replace("Open", "Done");
    std::fs::write(at.join("spec.md"), done).unwrap();
    commit(&clone, &BOTH);
    let r = ranks();
    assert_eq!(standalone(&r), ["standalone S2", "standalone S3"]);
    assert!(!names(&r.work).contains(&"9101 T1".to_owned()));
}

// The tree put at `old` while `ask` is asked, then back at the newest commit.
fn from<T>(clone: &Path, old: &str, ask: impl FnOnce() -> T) -> T {
    let tip = git(clone, &["rev-parse", "HEAD"]);
    git(clone, &["checkout", "-q", "--detach", old]);
    let said = ask();
    git(clone, &["checkout", "-q", "--detach", &tip]);
    said
}

// Would catch a setting, a label, a move, a ruling or what the project has wait followed only once the tree is moved, and a ruling written in
// the tree and not yet committed passed over.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_tree_that_stands_behind_follows_the_settings_rulings_and_moves_of_staging() {
    use crate::builder_queue::{parked, policy, readings::holds, repairs};
    use karo_lane::task_refs::{self, TaskRef};
    use karo_records::features::moved::{moves, newest, resolve_by};
    let (_dir, clone) = world("behind-settings", "");
    answered(&clone);
    commit(&clone, &BOTH);
    let old = git(&clone, &["rev-parse", "HEAD"]);
    let add = |rel: &str, text: &str| put(&clone.join(rel), text);
    add(
        ".settings/builder-policy.toml",
        "[[class]]\nname = \"perf\"\nnote = \"the GM: so\"\n",
    );
    add(
        ".settings/task-labels.toml",
        "[[label]]\nname = \"ttt\"\nnames = [\"ttt\"]\n",
    );
    karo_os::testkit::tasks::moved(&clone, "461 T76\tS7\n");
    crate::testkit::parks(&clone, "printf 'phase: ways\\tit waits\\n'");
    let row = |utc: &str, what: &str| {
        format!("{{\"trigger\": \"ask:set-down-461-x\", \"ruling\": \"accept\", \"utc\": \"{utc}\", \"what\": \"{what}\"}}\n")
    };
    let rulings = "specs/open/features/461-landing-lane/rulings/x.jsonl";
    add(rulings, &row("2026-12-30T00:00:00Z", "set 461 down"));
    commit(&clone, &BOTH);
    let list = clone.join(".settings/parks.sh");
    let script = std::fs::read_to_string(&list).unwrap();
    let repair = r#"{"utc": "2026-12-30T00:00:00Z", "repair": "r1", "feature": "461-landing-lane", "tasks": ["T76"], "kind": "fix", "ejected": ["aaa"], "batch": "b", "why": "arbiter", "units": ["continue: x"], "attempt": "ask:set-down-461-x"}"#;
    let eject = r#"{"utc": "2026-12-30T00:00:01Z", "event": "eject", "of_batch": "b", "change": "aaa", "repair": "r1", "why": "arbiter"}"#;
    add(".git/karo-lane/repairs.jsonl", &format!("{repair}\n"));
    add(".git/karo-lane/lane.jsonl", &format!("{eject}\n"));
    let common = clone.join(".git");
    git(&clone, &["update-ref", "refs/karo/done/461-T76", "HEAD"]);
    from(&clone, &old, || {
        assert!(!clone.join(rulings).exists());
        let read = policy::read(&clone);
        assert_eq!((read.absent, read.why.as_str()), (false, ""));
        assert_eq!(read.policy.classes.len(), 1);
        assert_eq!(read.policy.labels.0.len(), 1);
        let now = resolve_by(&newest(&clone), "461", "T76");
        assert_eq!(now, ("standalone".to_owned(), "S7".to_owned()));
        // a command in the tree goes by the tree's own headers, as by its own task files
        assert!(moves(&clone).is_empty());
        let named = |refs: Result<Vec<TaskRef>, String>| refs.unwrap().remove(0).name;
        assert_eq!(named(task_refs::read_newest(&clone)), "standalone-S7");
        assert_eq!(named(task_refs::read(&clone)), "461-T76");
        // its program is the tree's own, put there as one that stood before
        put(&list, &script);
        assert_eq!(parked::of(&clone).why("phase: ways"), Some("it waits"));
        std::fs::remove_file(&list).unwrap();
        let held = || holds::held(&clone, "461-landing-lane");
        assert_eq!(held().as_deref(), Some("ask:set-down-461-x"));
        let named = &repairs::open(&common)[0].ruling;
        assert_eq!(*named, format!("{rulings} line 1 at `staging`"));
        // one written in the tree alone ends the hold
        put(
            &clone.join(rulings),
            &row("2026-12-31T00:00:00Z", "go on with it"),
        );
        assert_eq!(held(), None);
        let named = &repairs::open(&common)[0].ruling;
        assert_eq!(*named, format!("{rulings} line 1"));
        std::fs::remove_file(clone.join(rulings)).unwrap();
    });
}

// Would catch two tasks of a crate that the tree lacks told not to overlap, a target taken out since still read as built, one the tree adds
// not, and a plan's heading or a preferred feature looked for in the tree.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_tree_that_stands_behind_reads_staging_s_crates_targets_and_headings() {
    use crate::builder_queue::policy::{held::Crates, unpromoted::known};
    karo_project::testkit::shop();
    let (_dir, clone) = world("behind-code", "");
    answered(&clone);
    put(&clone.join("Makefile"), "gone-since:\n\ttrue\n");
    let build = "[package]\nmarker = \"Cargo.toml\"\nline = \"[package]\"\n\n[kinds]\ncode = [\".rs\"]\nother = [\"docs/\"]\n";
    put(&clone.join(karo_project::build::FILE), build);
    commit(&clone, &BOTH);
    let old = git(&clone, &["rev-parse", "HEAD"]);
    put(&clone.join("Makefile"), "stands:\n\ttrue\n");
    let at = clone.join("rust/fresh");
    put(&at.join("Cargo.toml"), "[package]\nname = \"karo_fresh\"\n");
    for file in [
        "rust/fresh/src/walk.rs",
        "rust/target/x/src/walk.rs",
        "docs/a/walk.rs",
    ] {
        put(&clone.join(file), "");
    }
    let new = clone.join("specs/open/features/901-new");
    karo_os::testkit::tasks::put(&new, "- [ ] T1 its work\n");
    put(&new.join("spec.md"), crate::testkit::OPEN_SPEC);
    let own = karo_os::testkit::tasks::path(&new, "T1", true);
    let text = std::fs::read_to_string(&own).unwrap();
    put(&own, &(text + "\n### T1 Performance checklist (prompts)\n"));
    // a ruling asked of the feature that the tree lacks
    let rulings = "specs/open/features/901-new/rulings/x.jsonl";
    let row = r#"{"trigger": "ask:901-x", "ruling": "accept", "utc": "2026-12-30T00:00:00Z"}"#;
    put(&clone.join(rulings), &format!("{row}\n"));
    commit(&clone, &BOTH);
    from(&clone, &old, || {
        assert!(!at.exists() && !new.exists());
        let crates = Crates::newest(&clone);
        let line = "- [ ] T1 fresh::walk and walk.rs";
        let named = crate::builder_queue::policy::held::named_in(line, &crates);
        assert_eq!(named, ["rust/fresh"]);
        put(
            &clone.join("Makefile"),
            "gone-since:\n\ttrue\nadded:\n\ttrue\n",
        );
        let known = known(&clone);
        let has = |t: &str| known.contains(t);
        assert!(has("stands") && has("added") && !has("gone-since"));
        git(&clone, &["checkout", "-q", "--", "Makefile"]);
        let repair = r#"{"utc": "2026-12-30T00:00:00Z", "repair": "r1", "feature": "461-landing-lane", "tasks": ["T76"], "kind": "fix", "ejected": ["aaa"], "batch": "b", "why": "arbiter", "units": ["continue: x"], "attempt": "ask:901-x"}"#;
        let eject = r#"{"utc": "2026-12-30T00:00:01Z", "event": "eject", "of_batch": "b", "change": "aaa", "repair": "r1", "why": "arbiter"}"#;
        put(
            &clone.join(".git/karo-lane/repairs.jsonl"),
            &format!("{repair}\n"),
        );
        put(
            &clone.join(".git/karo-lane/lane.jsonl"),
            &format!("{eject}\n"),
        );
        let named = &crate::builder_queue::repairs::open(&clone.join(".git"))[0].ruling;
        assert_eq!(*named, format!("{rulings} line 1 at `staging`"));
        let open = crate::builder_queue::unlisted(&clone, &clone.join(".git"), "901");
        assert_eq!(open[0].tasks, "901 T1");
    });
}

// Would catch: the whole tree listed for the crates, the folders that hold no code among it, and a commit looked for where the tree adds no
// target of its own (S3579).
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn no_git_goes_through_what_holds_no_code_or_looks_for_what_no_target_needs() {
    use crate::builder_queue::policy::{
        held::Crates,
        unpromoted::{known, Staged},
    };
    let (_dir, clone) = world("behind-asks", "");
    let build = "[package]\nmarker = \"Cargo.toml\"\nline = \"[package]\"\n\n[kinds]\ncode = [\".rs\"]\nother = [\"docs/\"]\n";
    put(&clone.join(karo_project::build::FILE), build);
    put(&clone.join("Makefile"), "stands:\n\ttrue\n");
    for file in [
        "rust/a/src/lib.rs",
        "docs/a/lib.rs",
        ".hid/lib.rs",
        "top.rs",
    ] {
        put(&clone.join(file), "");
    }
    commit(&clone, &BOTH);
    let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let keep = std::rc::Rc::clone(&asked);
    let note = move |cmd: &std::process::Command, _: &str| {
        let words = cmd.get_args().map(|a| a.to_string_lossy().into_owned());
        keep.borrow_mut().push(words.collect::<Vec<_>>());
        None
    };
    let before = karo_os::spawn::answering(Some(std::rc::Rc::new(note)));
    let _ = Crates::newest(&clone);
    let targets = known(&clone);
    let _ = Staged::read(&clone);
    karo_os::spawn::answering(before);
    assert!(targets.contains("stands"));
    let asked = asked.borrow();
    let has = |words: &[String], word: &str| words.iter().any(|w| w == word);
    let whole: Vec<_> = asked.iter().filter(|a| has(a, "-r")).collect();
    assert_eq!(whole.len(), 1);
    assert!(has(whole[0], "rust") && has(whole[0], "top.rs"));
    assert!(!has(whole[0], "docs") && !has(whole[0], ".hid"));
    assert!(!asked.iter().any(|a| has(a, "merge-base")));
}

// Would catch a tooling fix filed since on `staging` not seen as worked, its feature's other work held back for it; and, the fix worked,
// the ruling's own task, moved since, handed out to be refused at its tick.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_tree_that_stands_behind_sees_a_fix_on_staging_worked() {
    use karo_text::builder_pool::{self, Tree};
    let (_dir, clone) = world("behind-fix", "");
    answered(&clone);
    commit(&clone, &BOTH);
    let old = git(&clone, &["rev-parse", "HEAD"]);
    let add = |rel: &str, text: &str| put(&clone.join(rel), text);
    let fix = "---\nid: S7\ntitle: the fix (ask:t30-stuck)\ntype: Lane\n---\n\nWhy.\n";
    add("specs/open/standalone-tasks/S7.md", fix);
    karo_os::testkit::tasks::moved(&clone, "470 T30\t461 T21\n");
    let row = r#"{"trigger": "ask:t30-stuck", "fix": "open", "tooling_fix": "x", "moved_from": {"feature": "470-old"}}"#;
    let rulings = "specs/open/features/461-landing-lane/rulings/t30.jsonl";
    add(rulings, &format!("{row}\n"));
    commit(&clone, &BOTH);
    let common = clone.join(".git");
    from(&clone, &old, || {
        let waits = |task: &str| {
            let mut aside = crate::builder_queue::repairs::Aside::new(&common);
            let why = aside.waits("461", &[task.to_owned()], None, true);
            why.is_some_and(|w| w.contains("ask:t30-stuck"))
        };
        assert!(waits("T76"));
        let held = Tree {
            tree: std::path::PathBuf::from("/nonexistent/b1"),
            feature: "standalone".to_owned(),
            tasks: vec!["S7".to_owned()],
            since: String::new(),
        };
        builder_pool::write(&common, &[held]).unwrap();
        assert!(!waits("T76"));
        assert!(waits("T21"));
    });
}

// Would catch: a standalone task's hold lifted while its own file stands open, or kept once that is closed.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_hold_on_a_standalone_task_ends_as_its_own_file_is_closed() {
    let (_dir, clone) = world("held-own", "");
    let common = clone.join(".git");
    task(&clone, "open", "S1", "");
    commit(&clone, &BOTH);
    let held = ["standalone S1".to_owned()];
    karo_lane::pool_hold::set(&common, &held, "the GM's go", "t").unwrap();
    let left = || {
        let _ = ranked(&clone, "");
        karo_lane::pool_hold::recorded(&common).len()
    };
    assert_eq!(left(), 1);
    close(&clone, "S1");
    commit(&clone, &BOTH);
    assert_eq!(left(), 0);
}

// Would catch: a ruling just written in the coordinator's tree, on no branch yet, passed over by the runner, which keeps what it read there.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_ruling_written_in_the_tree_is_seen_by_the_runner_at_once() {
    use crate::builder_queue::readings::holds::held;
    let (_dir, clone) = world("ruled-own", "");
    let file = clone.join("specs/open/features/9102-held/arbiter.jsonl");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    crate::builder_queue::lasting::RUNNER.set(true);
    assert_eq!(held(&clone, "9102-held"), None);
    let rule = |what: &str, utc: &str| {
        let row = serde_json::json!({"trigger": "ask:set-down-9102", "ruling": "accept", "what": what, "utc": utc});
        let was = std::fs::read_to_string(&file).unwrap_or_default();
        std::fs::write(&file, format!("{was}{row}\n")).unwrap();
        held(&clone, "9102-held")
    };
    let holds = rule("Start no new task.", "2026-12-01");
    assert_eq!(holds.as_deref(), Some("ask:set-down-9102"));
    assert_eq!(rule("Go on with the work.", "2026-12-02"), None);
    crate::builder_queue::lasting::RUNNER.set(false);
}
