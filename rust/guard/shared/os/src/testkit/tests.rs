// The setup the guard crates' tests share, held by the crate that owns it.

use std::os::unix::fs::PermissionsExt;

use super::{
    dir, git, held_linked_worktree, linked_worktree, passes_in_time, texts_by, texts_of,
    write_executable,
};

#[test]
fn a_written_executable_runs_and_leaves_no_draft() {
    let d = dir("testkit-exec");
    let path = d.join("tool.sh");
    write_executable(&path, "#!/bin/sh\necho ran\n");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
    let out = std::process::Command::new(&path).output().unwrap();
    assert_eq!(out.stdout, b"ran\n");
    assert_eq!(std::fs::read_dir(&*d).unwrap().count(), 1);
}

#[test]
fn a_linked_worktree_s_git_is_a_file_naming_the_clone() {
    let d = dir("testkit-worktree");
    let (clone, tree) = linked_worktree(&d);
    assert!(clone.join(".git").is_dir());
    let link = std::fs::read_to_string(tree.join(".git")).unwrap();
    let want = format!("gitdir: {}", clone.join(".git/worktrees/").display());
    assert!(link.starts_with(&want), "{link}");
}

// The one held in memory stands as the real one does: the same link, and each tree answers for itself.
#[test]
fn a_held_linked_worktree_stands_as_the_real_one() {
    let d = dir("testkit-held-worktree");
    let (clone, tree) = held_linked_worktree(&d);
    let link = std::fs::read_to_string(tree.join(".git")).unwrap();
    let want = format!("gitdir: {}", clone.join(".git/worktrees/").display());
    assert!(link.starts_with(&want), "{link}");
    let top = git::run(tree.to_str().unwrap(), &["rev-parse", "--show-toplevel"]);
    assert_eq!(top.out, tree.to_string_lossy());
}

// The test run again as its own child: one that answers passes with what it printed, one still running at the deadline is killed and fails.
#[test]
fn a_child_passes_with_its_answer_or_is_killed_at_the_deadline() {
    const ANSWERS: &str = "KARO_TESTKIT_ANSWERS";
    const NAME: &str =
        "testkit::tests::a_child_passes_with_its_answer_or_is_killed_at_the_deadline";
    // one that never answers in its time: it is killed at a deadline already past
    const HANGS: &str = "KARO_TESTKIT_HANGS";
    // only that child sleeps: a killed child's lines are counted nowhere, so the sleep is on a line every run passes
    let hangs = u64::from(std::env::var_os(HANGS).is_some());
    std::thread::sleep(std::time::Duration::from_secs(60 * hangs));
    if std::env::var_os(ANSWERS).is_some() {
        println!("the child's answer");
        return;
    }
    let (passed, said) = passes_in_time(NAME, ANSWERS, 60);
    assert!(passed && said.contains("the child's answer"), "{said}");
    assert!(!passes_in_time(NAME, HANGS, 0).0);
}

#[test]
fn every_text_of_the_pieces_is_made_shortest_first() {
    let texts = texts_of(&["a", "b"], 2);
    assert_eq!(texts, ["", "a", "b", "aa", "ab", "ba", "bb"]);
    assert_eq!(texts_of(&["a"], 0), [""]);
}

#[test]
fn the_longer_texts_are_the_same_each_run_and_of_every_length() {
    let texts = texts_by(&["a", "b"], 2);
    assert_eq!(texts[..7], texts_of(&["a", "b"], 2));
    let lengths: std::collections::BTreeSet<usize> = texts[7..].iter().map(String::len).collect();
    assert_eq!(lengths, (3..=8).collect());
    assert_eq!(texts, texts_by(&["a", "b"], 2));
}

// The layout's trees are linked worktrees of the one main checkout, the coordinator's registered.
#[test]
fn the_layout_s_trees_stand_under_the_main_checkout() {
    let d = dir("testkit-layout");
    let (main, coordinator, land) = super::layout_trees(&d.join("karo"));
    let trees = main.join(karo_text::layout::WORKTREES);
    assert_eq!(land, trees.join("land"));
    assert_eq!(
        coordinator,
        trees.join(karo_text::builder_pool::COORDINATOR)
    );
    assert!(coordinator.join(".git").is_file() && main.join(".git").is_dir());
}

// Catches an entry of the log read from another test's directory, or a fixture's repository not held in memory.
#[test]
fn what_is_logged_is_read_back_and_a_memory_clone_stands() {
    let input = serde_json::json!({});
    let rows = super::logged(|| {
        for (i, rule) in ["b", "a"].into_iter().enumerate() {
            let entry = crate::log::Entry {
                guard: "g",
                event: "e",
                detail: "",
                rule,
                context: None,
                input: &input,
                session_name: "",
            };
            let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(i as u64);
            assert!(crate::log::write_at(&crate::log::dir(), &entry, at).is_some());
        }
    });
    assert_eq!(rows, ["g e a", "g e b"]);
    let clone = super::memory_clone_at("testkit-memory");
    assert!(clone.join(".tooling/feature.json").is_file());
}

// Catches a record written in no form its readers take, and a drive's folders laid where the readers do not look.
#[test]
fn a_repository_of_knobs_holds_its_record_its_list_and_its_drive() {
    assert_eq!(super::knobs::toml("not json"), "not json");
    let text = super::knobs::toml(r#"{"a": 1, "t": {"b": "c", "d": {}}}"#);
    assert_eq!(text, "a = 1\n[t]\nb = \"c\"\n");
    let (t, common) = super::knobs::recorded("testkit-knobs", &serde_json::json!({"a": 2}));
    assert_eq!(common, t.common);
    let record = t.path().join(karo_text::settings_file::SWITCHES);
    assert_eq!(std::fs::read_to_string(record).unwrap(), "a = 2\n");
    super::knobs::listed(&t, "{}");
    assert_eq!(
        std::fs::read_to_string(t.path().join(".settings/knobs.json")).unwrap(),
        "{}"
    );
    let o = super::knobs::outside("testkit-drive", "land");
    assert!(o.marker.is_file() && o.cache.is_dir() && o.cache == o.caches.join("land"));
    let git = std::fs::read_to_string(o.tree.join(".git")).unwrap();
    assert!(git.starts_with("gitdir: ") && o.repo.common.join("builder-pool.json").is_file());
}

// Catches a CPU bound that a run past it gets by, or one that a run which only waits is charged to.
#[test]
fn a_run_is_bounded_by_its_cpu_time_and_not_by_its_waits() {
    // the spin's own end, well past its bound, so that the thread the failed run leaves does not spin on
    const SPIN: std::time::Duration = std::time::Duration::from_secs(5);
    let bound = std::time::Duration::from_millis(500);
    let slept = super::cpu_within(bound, move || {
        std::thread::sleep(bound * 2);
        7
    });
    assert_eq!(slept, 7);
    let spins = std::panic::catch_unwind(|| {
        super::cpu_within(std::time::Duration::from_millis(20), || {
            let began = std::time::Instant::now();
            while began.elapsed() < SPIN {}
        });
    });
    assert!(spins.is_err());
}
