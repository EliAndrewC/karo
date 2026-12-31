// A project of another language than Rust, whose tests a shell script runs and answers for: `make` starts the real recipe of `rust.mk`.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{command, judged};
use crate::attribute::failed;
use crate::snapshot::asked::by_name;
use crate::snapshot::{again, make, untested};

const BUILD: &str = r#"
[package]
marker = "pyproject.toml"
given = "-p"

[kinds]
code = [".py"]
other = [".md"]

[commands]
test = "tools/answer all"
test-changed = "tools/answer changed develop"
"#;

// Notes its words and what it was told of a listed command; then what stands in the file `<first word>` is said, and `<first word>-again` where
// tests are asked by name. It is red where that holds a failure.
const ANSWER: &str = r#"#!/bin/sh
echo "$* told:${LISTED_RUN:-no}" >> asked
said=$1
case "$*" in *--again*) said=$1-again;; esac
cat "$said"
! grep -q 'failed\|broke' "$said"
"#;

fn put(root: &Path, rel: &str, text: &str) {
    let at = root.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// The project, its folder `shop` the one package, and its attempt's file, a line in it already.
fn project(build: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new("listed");
    let root = dir.path();
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let rules = std::fs::read_to_string(tree.join("scripts/make/rust.mk")).unwrap();
    put(root, "Makefile", &format!("check-tier: ;@:\n{rules}"));
    put(root, ".settings/project/build.toml", build);
    put(root, "shop/pyproject.toml", "");
    put(root, "tools/answer", ANSWER);
    let ours = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(root.join("tools/answer"), ours).unwrap();
    let attempt = root.join("check-1.log");
    std::fs::write(&attempt, "before\n").unwrap();
    (dir, attempt)
}

fn answered(lines: &str) -> String {
    let count = lines.lines().count();
    format!("words of its own\n{lines}\nanswer: test done {count}\n")
}

// Catches another language's tests never started, asked from the wrong commit or of the wrong package, or the listed command left in the
// environment of what the tests start.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_project_s_own_commands_run_its_tests() {
    let (dir, attempt) = project(BUILD);
    let root = dir.path();
    put(root, "changed", &answered("answer: test passed\tshop"));
    put(root, "all", &answered("answer: test passed\tshop"));
    put(root, "all-again", &answered("answer: test part\tshop"));
    for target in [
        "rust-changed",
        "rust-changed RUST_OWN=abc",
        "rust-test CRATE=shop KARO_RUST_FRESH=1",
        "rust-test CRATE=shop AGAIN=t::a,it's KARO_RUST_FRESH=1",
    ] {
        assert_eq!(make(root, target, &attempt), 0, "{target}");
    }
    let asked = std::fs::read_to_string(root.join("asked")).unwrap();
    let want = "changed develop told:no\nchanged abc told:no\nall -p shop told:no\nall -p shop --again t::a,it's told:no\n";
    assert_eq!(asked, want);
    // no other check is the project's, nor any of a tree that says nothing of its build
    assert_eq!(command(root, "hooks-changed"), None);
    assert_eq!(command(root, ""), None);
    std::fs::remove_file(root.join(".settings/project/build.toml")).unwrap();
    assert_eq!(command(root, "rust-changed"), None);
}

// Catches a batch promoted on a pass that says nothing of its tests, one that names a failure, or by a project with no command for them; and
// a project whose one command is `test` never tested.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_pass_with_no_answer_for_the_tests_is_none() {
    let (dir, attempt) = project(BUILD);
    let root = dir.path();
    put(root, "tools/answer", "#!/bin/sh\ncat changed\n");
    for (said, exit) in [
        ("3 passed\n".to_owned(), -1),
        (answered("answer: test failed\tshop\tt"), -1),
        (answered("answer: test passed\tshop"), 0),
        // one that `develop`'s tools do not know is owed to the next batch
        (
            format!("karo-gate{}'rust test' is new\n", untested::LEFT),
            0,
        ),
    ] {
        put(root, "changed", &said);
        assert_eq!(make(root, "rust-changed", &attempt), exit, "{said}");
    }
    let one = BUILD.replace("test-changed = \"tools/answer changed develop\"", "");
    put(root, ".settings/project/build.toml", &one);
    assert!(command(root, "rust-changed").unwrap().ends_with("'all'"));
    let none = one.replace("test = \"tools/answer all\"", "");
    put(root, ".settings/project/build.toml", &none);
    assert_eq!(make(root, "rust-changed", &attempt), 2);
    let text = std::fs::read_to_string(&attempt).unwrap();
    let held = text.contains("\nlane: the project lists no `test`");
    assert!(held, "{text}");
}

// Catches a chance failure of another language's test turning a batch red, one that fails again lost, and either not told on the line from
// which `develop` is asked and the test is filed.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_failed_test_of_any_language_is_run_again_at_once_alone() {
    let red = answered("answer: test failed\tshop\tt::a\tt::b");
    let (dir, attempt) = project(BUILD);
    for (second, exit, passed, still) in [
        (
            "answer: test part\tshop",
            0,
            json!(["t::a", "t::b"]),
            json!([]),
        ),
        (
            "answer: test failed\tshop\tt::b",
            2,
            json!(["t::a"]),
            json!(["t::b"]),
        ),
        (
            "answer: test broke\tshop",
            2,
            json!([]),
            json!(["t::a", "t::b"]),
        ),
        // one that the second run did not find never passed
        (
            "answer: test part\tshop\nanswer: test lacks\tshop\tt::b",
            2,
            json!(["t::a"]),
            json!(["t::b"]),
        ),
        (
            "answer: test failed\tshop\tt::b\nanswer: test lacks\tshop\tt::a",
            2,
            json!([]),
            json!(["t::a", "t::b"]),
        ),
        (
            "answer: test not-run\tshop",
            2,
            json!([]),
            json!(["t::a", "t::b"]),
        ),
    ] {
        // the one project for them all, each run's output given and no `make` started
        std::fs::write(&attempt, format!("before\n{red}")).unwrap();
        let mut asked = Vec::new();
        let mut run = |target: &str, out: &Path| {
            asked.push(target.to_owned());
            std::fs::write(out, answered(second)).unwrap();
            2 * i32::from(["failed", "broke"].iter().any(|w| second.contains(w)))
        };
        let of = (dir.path(), "rust-changed");
        let came = judged(of, (&attempt, "before\n".len()), 2, &mut run);
        assert_eq!(came, exit, "{second}");
        assert_eq!(asked, [by_name("shop", &["t::a".into(), "t::b".into()])]);
        let text = std::fs::read_to_string(&attempt).unwrap();
        let said = again::said(&text);
        assert_eq!(said.len(), 1, "{text}");
        assert_eq!((&said[0]["passed"], &said[0]["failed"]), (&passed, &still));
        assert_eq!(said[0]["crate"], "shop");
        for (key, holds) in [("first", "t::a"), ("second", second)] {
            let kept = std::fs::read_to_string(said[0][key].as_str().unwrap()).unwrap();
            assert!(kept.contains(holds), "{key}: {kept}");
        }
        let left = failed::failed(&text).unwrap_or_default();
        assert_eq!(
            json!(left.iter().map(|f| &f.name).collect::<Vec<_>>()),
            still
        );
    }
}

// Catches a red whose tests are not all named, or a run by name itself, run a second time.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_red_not_wholly_named_and_a_run_by_name_are_run_once() {
    let red = answered("answer: test failed\tshop\tt::a\tt::b");
    let (dir, attempt) = project(BUILD);
    let root = dir.path();
    put(root, "changed", &answered("answer: test broke\tshop"));
    assert_eq!(make(root, "rust-changed", &attempt), 2);
    put(root, "all-again", &red);
    assert_eq!(make(root, "rust-test CRATE=shop AGAIN=t::a", &attempt), 2);
    let asked = std::fs::read_to_string(root.join("asked")).unwrap();
    assert_eq!(asked.lines().count(), 2, "{asked}");
}

// Catches two packages' tests rerun as one, by which a test would be asked of a package that does not hold it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn each_package_s_failed_tests_are_run_again_apart() {
    let (dir, attempt) = project(BUILD);
    let root = dir.path();
    let two = "answer: test failed\tshop\tt::a\nanswer: test failed\ttill\tt::a";
    put(root, "changed", &answered(two));
    put(root, "all-again", &answered("answer: test part\tshop"));
    assert_eq!(make(root, "rust-changed", &attempt), 0);
    let asked = std::fs::read_to_string(root.join("asked")).unwrap();
    let want = "changed develop told:no\nall -p shop --again t::a told:no\nall -p till --again t::a told:no\n";
    assert_eq!(asked, want);
}

// Catches the tests of a project that holds none of the tools' scripts red at every promotion, the launcher its list names looked for in its
// own tree (S3294).
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_project_with_no_launcher_is_tested_by_the_running_build_s() {
    let build = BUILD.replace("tools/answer", "scripts/gates/karo-gate.sh");
    let (dir, attempt) = project(&build);
    let root = dir.path();
    let kept = TempDir::new("listed-kept");
    let says = "#!/bin/sh\necho \"$* for $KARO_PROJECT_TREE\" >> asked\nprintf 'answer: test passed\\tshop\\nanswer: test done 1\\n'\n";
    put(kept.path(), "scripts/gates/karo-gate.sh", says);
    let at = kept.path().join("scripts/gates/karo-gate.sh");
    let runs = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(&at, runs).unwrap();
    karo_text::env::set("KARO_GATE_STARTED", kept.path().join("karo-gate"));
    for target in ["rust-changed", "rust-test CRATE=shop"] {
        assert_eq!(make(root, target, &attempt), 0, "{target}");
    }
    let asked = std::fs::read_to_string(root.join("asked")).unwrap();
    let top = root.display();
    let want = format!("changed develop for {top}\nall -p shop for {top}\n");
    assert_eq!(asked, want);
    // a tree with a launcher of its own is tested by that one
    put(root, "scripts/gates/karo-gate.sh", "");
    let own = format!("'{top}/scripts/gates/karo-gate.sh' 'changed' 'develop'");
    assert_eq!(command(root, "rust-changed"), Some(own));
}
