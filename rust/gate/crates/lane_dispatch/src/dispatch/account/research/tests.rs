// A start refused for research on a key: which tasks are research, and which starts use a key.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::super::{Chosen, KEY_VAR};
use super::refused;

// A clone with a task that searches for sources, one of the research record and one that is neither.
fn clone(tag: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(tag);
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let home = t.path().join("specs/open/standalone-tasks");
    std::fs::create_dir_all(&home).unwrap();
    for (id, fields) in [
        ("S1", "kind: local/map\nresearch: physical, sources"),
        ("S2", "kind: docs/map\nresearch: rendering"),
        ("S3", "kind: local/tooling\nresearch: physical"),
    ] {
        let text = format!("---\nid: {id}\ntitle: the work\n{fields}\n---\n\nwords\n");
        std::fs::write(home.join(format!("{id}.md")), text).unwrap();
    }
    (t, common)
}

// What the start of `name` on eli's key is refused for.
fn on_a_key(common: &Path, name: &str) -> Option<String> {
    let eli = Chosen {
        name: "eli".to_owned(),
        env: vec![(KEY_VAR.to_owned(), "sk-secret".to_owned())],
        ..Chosen::inherit()
    };
    refused(common, &|_| None, &eli, name)
}

// Catches a research task started on a key, one of a bundle too, and another task or a repair kept off one.
// Asserts BUILDER_ACCOUNT_BY_KNOB.research_on_login.
#[test]
fn a_research_task_is_refused_on_a_key_and_no_other_is() {
    let (_t, common) = clone("s1112-key");
    assert_eq!(
        on_a_key(&common, "standalone S1").unwrap(),
        "standalone S1 is research, which never runs on an API key, and it would start on eli's API key - start it on the login: make builders-start TASKS=\"standalone S1\" ACCOUNT=inherit REASON="
    );
    for name in ["standalone S2", "standalone S3,S2"] {
        let why = on_a_key(&common, name).unwrap();
        assert!(why.starts_with("standalone S2 is research"), "{why}");
    }
    for name in [
        "standalone S3",
        "standalone S9",
        "standalone S1 (repair r1)",
    ] {
        assert_eq!(on_a_key(&common, name), None, "{name}");
    }
}

// Catches a key the login's start would pass through from the runner's own environment, and a research task kept off the login itself.
// Asserts BUILDER_ACCOUNT_BY_KNOB.research_on_login.
#[test]
fn a_key_in_the_runner_s_environment_is_a_key_to_research() {
    let (_t, common) = clone("s1112-env");
    let login = |key: &'static str, name: &str| {
        let env = |k: &str| (k == KEY_VAR).then(|| key.to_owned());
        refused(&common, &env, &Chosen::inherit(), name)
    };
    let why = login("sk-secret", "standalone S1").unwrap();
    let said = "the ANTHROPIC_API_KEY of the runner's environment - start the runner with no ANTHROPIC_API_KEY set";
    assert!(why.ends_with(said), "{why}");
    assert!(!why.contains("sk-secret"), "{why}");
    assert_eq!(login("sk-secret", "standalone S3"), None);
    assert_eq!(login("", "standalone S1"), None);
}
