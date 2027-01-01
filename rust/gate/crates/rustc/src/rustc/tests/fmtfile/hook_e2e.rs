// The commit hook (`scripts/git-hooks/pre-commit`) run on what the gate's format kept, both on real processes: the kept line is made in
// two languages, and nothing but a run of both can hold them together.

use std::path::Path;
use std::process::Command;

use super::super::{dispatch, two_crates, world_with};
use super::{naming, read};

// The commit hook, a shell script, makes the kept line of a text as the gate makes it: of three staged files the gate has formatted one
// and the hook gives rustfmt the other two, one new to it and one whose edition moved. A change to either side's line alone is red here.
// Asserts RUST_FORMATTED_ON_COMMIT.known_text_skipped.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_commit_hook_knows_the_texts_the_gate_kept() {
    let (root, ..) = two_crates();
    let git = |words: &[&str]| {
        let ran = Command::new("git")
            .arg("-C")
            .arg(&*root)
            .args(words)
            .output();
        assert!(ran.unwrap().status.success(), "{words:?}");
    };
    let write = |rel: &str, text: &str| std::fs::write(root.join(rel), text).unwrap();
    let world = world_with(&root, "exit 0");
    let home = root.join("home");
    std::fs::create_dir_all(home.join(".cargo/bin")).unwrap();
    // one rustfmt for both, noting the first line of each text it is given
    let script = "#!/bin/sh\n[ \"$1\" != --version ] || { echo 'rustfmt 1'; exit; }\ntee \"$0.$$\"\nhead -1 \"$0.$$\" >> \"${0%/*}/given\"\n";
    crate::write_executable(&world.path_dir.join("rustfmt"), script);
    crate::write_executable(&home.join(".cargo/bin/rustfmt"), script);
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    git(&[&who[..], &["commit", "-qm", "base"]].concat());
    write("rust/rustfmt.toml", "max_width = 90\n\n");
    write("rust/a/src/known.rs", "// caf\u{e9}, known\n\n\n");
    write("rust/b/src/moved.rs", "// moved\n");
    let files = ["rust/a/src/known.rs", "rust/b/src/moved.rs"];
    assert_eq!(dispatch(&world, &naming(&files.map(str::to_owned))).code, 0);
    write("rust/a/src/new.rs", "// new\n");
    let manifest = "[package]\nname = \"b\"\nedition = \"2018\"\n";
    write("rust/b/Cargo.toml", manifest);
    // the gate as it stands in the tree, noting what the hook asks of it
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    let gate =
        "#!/bin/sh\necho \"$KARO_GATE_AS_BUILT $KARO_GATE_NO_BUILD $*\" > \"$0.asked\"\nexit 1\n";
    crate::write_executable(&root.join("scripts/gates/karo-gate.sh"), gate);
    git(&["add", "-A"]);
    let hook =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../scripts/git-hooks/pre-commit");
    let mut run = Command::new("bash");
    run.arg(hook)
        .current_dir(&*root)
        .env("KARO_RUSTFMT_HOME", &home);
    let ran = run.env_remove("XDG_CONFIG_HOME").output().unwrap();
    assert!(ran.status.success());
    let given = read(&home, ".cargo/bin/given");
    let mut given: Vec<&str> = given.lines().collect();
    given.sort_unstable();
    assert_eq!(given, ["// moved", "// new"]);
    // its run is logged, by a gate that it has build nothing, whose failure it passes over
    let asked = read(&root, "scripts/gates/karo-gate.sh.asked");
    let (words, span) = asked.trim().rsplit_once(" format:").unwrap();
    assert!(
        words.starts_with("1 1 measure event-log phase --root ")
            && words.ends_with("--src commit-hook")
    );
    let times: Vec<f64> = span.split(':').map(|t| t.parse().unwrap()).collect();
    assert!(times.len() == 3 && times[0] <= times[1], "{span}");
}
