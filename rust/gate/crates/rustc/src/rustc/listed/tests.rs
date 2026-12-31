// The checks of a project in another language: a made-up shop in Python, whose test and lint commands are small shell scripts.

use std::path::Path;

use karo_gate_core::write_executable;
use karo_os::tempdir::TempDir;

use super::run;
use crate::Reply;

const SHOP: &str = r##"
[package]
marker = "pyproject.toml"

[kinds]
code = [".py"]
other = [".toml"]

[commands]
test = "tools/check test"
lint = "tools/check lint"
format-files = "tools/check format"
"##;

fn put(top: &Path, rel: &str, text: &str) {
    let at = top.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// The shop with the packages `till` and its own top, whose program notes its words and then does `does`.
fn shop(does: &str) -> TempDir {
    let dir = TempDir::new("listed");
    put(dir.path(), karo_project::build::FILE, SHOP);
    put(dir.path(), "pyproject.toml", "");
    put(dir.path(), "till/pyproject.toml", "");
    std::fs::create_dir_all(dir.path().join("tools")).unwrap();
    let script = format!("#!/bin/sh\necho \"$*\" >> asked\n{does}\n");
    write_executable(&dir.path().join("tools/check"), &script);
    dir
}

fn asks(top: &Path, words: &str) -> Reply {
    let args: Vec<String> = words.split(' ').map(str::to_owned).collect();
    run(top, &args).unwrap()
}

fn asked(top: &Path) -> String {
    std::fs::read_to_string(top.join("asked")).unwrap_or_default()
}

// Catches another language's code tested by cargo or by nothing, and a green its program did not give.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in, CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_project_s_own_program_runs_and_only_its_whole_answer_is_green() {
    let green = "printf 'answer: test passed\\t.\\ttill\\nanswer: test done 2\\n'";
    let dir = shop(green);
    let done = asks(
        dir.path(),
        "test --reaching --crate . --crate till/ --crate till",
    );
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    assert!(done.stdout.starts_with("answer: test passed"));
    assert_eq!(asked(dir.path()), "test . till\n");
    for (does, why) in [
        ("exit 0", "it gave no whole answer"),
        (
            "printf 'answer: test passed\\t.\\ttill\\n'",
            "it gave no whole answer",
        ),
        (
            "printf 'answer: test passed\\t.\\nanswer: test done 1\\n'",
            "says nothing of till",
        ),
        (
            "printf 'answer: test part\\ttill\\nanswer: test done 1\\n'",
            "answers that till did not pass",
        ),
        (
            "printf 'answer: test failed\\ttill\\ttest_a\\nanswer: test done 1\\n'; exit 1",
            "exit status: 1",
        ),
    ] {
        let dir = shop(does);
        let done = asks(dir.path(), "test --crate till --crate .");
        assert_eq!(done.code, 1, "{why}");
        assert!(done.stderr.contains(why), "{}", done.stderr);
        assert!(
            done.stderr.starts_with("rust-checks: the project's `test`"),
            "{}",
            done.stderr
        );
    }
    // one that is not there
    std::fs::remove_file(dir.path().join("tools/check")).unwrap();
    assert_eq!(asks(dir.path(), "test --crate till").code, 1);
}

// Catches a step nobody lists taken for one that passed, and code let by with no test listed.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_step_left_out_is_said_as_not_run_and_a_missing_test_is_refused() {
    let dir = shop("exit 1");
    for (words, step) in [
        ("lint --fix --crate till", "lint-fix"),
        ("check --crate till", "compile"),
        ("cover --crate till", "coverage"),
        ("format --check --crate till", "format"),
    ] {
        let done = asks(dir.path(), words);
        assert_eq!(done.code, 0, "{words}");
        let said = format!("rust-checks: {step} not run - [commands]");
        assert!(done.stdout.starts_with(&said), "{}", done.stdout);
        let answer = format!("answer: {step} not-run\ttill\nanswer: {step} done 1\n");
        assert!(done.stdout.ends_with(&answer), "{}", done.stdout);
    }
    assert_eq!(asked(dir.path()), "", "nothing was started");
    put(
        dir.path(),
        karo_project::build::FILE,
        &SHOP.replace("test = ", "compile = "),
    );
    let done = asks(dir.path(), "test --crate till");
    assert_eq!(done.code, 1);
    assert!(done.stderr.contains("lists no `test`"), "{}", done.stderr);
}

// Catches the hand-in's files given as packages, the word before a package left out, and a red of the format passed over.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn each_step_is_given_what_it_takes() {
    let dir = shop("printf 'answer: lint passed\\ttill\\nanswer: lint done 1\\n'");
    let given = SHOP.replace("[kinds]", "given = \"-p\"\n[kinds]");
    put(dir.path(), karo_project::build::FILE, &given);
    assert_eq!(asks(dir.path(), "lint --crate till").code, 0);
    assert_eq!(
        asks(dir.path(), "format --file till/a.py --file b.py").code,
        0
    );
    assert_eq!(asks(dir.path(), "format --crate till").code, 0);
    let words = "lint -p till\nformat till/a.py b.py\nformat till\n";
    assert_eq!(asked(dir.path()), words);
    let done = asks(shop("exit 3").path(), "format --file b.py");
    assert_eq!(done.code, 1);
    assert!(done.stderr.contains("exit status: 3"), "{}", done.stderr);
}

// Catches a run that goes on past a red of the checks beside it, a filter silently dropped, and a folder that is no package.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_run_that_cannot_be_right_starts_nothing() {
    let dir = shop("exit 0");
    put(dir.path(), "word", "stop\n");
    let word = dir.path().join("word").display().to_string();
    let done = asks(
        dir.path(),
        &format!("test --reaching --crate till --after {word}"),
    );
    assert_eq!((done.code, done.stderr.as_str()), (1, ""));
    let done = asks(dir.path(), "test --crate till --only test_a");
    assert_eq!(done.code, 2);
    assert!(done.stderr.contains("ONLY="), "{}", done.stderr);
    let done = asks(dir.path(), "test --crate tools");
    assert_eq!(done.code, 2);
    assert!(
        done.stderr.contains("tools is no package"),
        "{}",
        done.stderr
    );
    put(dir.path(), karo_project::build::FILE, "[kinds");
    let done = asks(dir.path(), "test --crate till");
    assert!(done.stderr.contains("cannot be read"), "{}", done.stderr);
    assert_eq!(asked(dir.path()), "");
}

// Catches a command of the project's own passed over for clippy where only its tests are our runner's.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
#[test]
fn a_listed_command_runs_though_the_tests_are_rust_s() {
    let dir = shop("printf 'answer: lint passed\\ttill\\nanswer: lint done 1\\n'");
    let mixed = SHOP.replace("tools/check test", "scripts/gates/karo-gate.sh rust test");
    put(dir.path(), karo_project::build::FILE, &mixed);
    assert_eq!(asks(dir.path(), "lint --crate till").code, 0);
    assert_eq!(asked(dir.path()), "lint till\n");
    for left in ["test --crate till", "cover --crate till"] {
        let args: Vec<String> = left.split(' ').map(str::to_owned).collect();
        assert!(run(dir.path(), &args).is_none(), "{left}");
    }
}

// Catches karo's own checks, promotion's run of what changed, or a step no project lists taken from the Rust runner.
// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn the_rust_runner_keeps_what_is_its_own() {
    let dir = shop("exit 0");
    let none = |words: &str| {
        let args: Vec<String> = words.split(' ').map(str::to_owned).collect();
        assert!(run(dir.path(), &args).is_none(), "{words}");
    };
    none("test --own develop");
    none("dead");
    put(
        dir.path(),
        karo_project::build::FILE,
        karo_project::testkit::BUILD,
    );
    none("test --crate till");
    none("lint --crate till");
    // karo's own tree with a file that cannot be read
    put(dir.path(), karo_project::build::FILE, "[kinds");
    put(dir.path(), karo_os::kept_build::LAUNCHER, "");
    none("test --crate till");
    std::fs::remove_file(dir.path().join(karo_project::build::FILE)).unwrap();
    none("test --crate till");
}

// Catches validation's lint of what changed passed as green for a project that has no crate, its own lint never started.
// Asserts CHECK_RUN_AT_LATEST_STAGE.lint_at_validation.
#[test]
fn a_lint_of_what_changed_is_the_project_s_own() {
    let words = "lint --own origin/main --wide";
    let green = shop("printf 'answer: lint passed\\t.\\ttill\\nanswer: lint done 2\\n'");
    assert_eq!(asks(green.path(), words).code, 0);
    assert_eq!(asked(green.path()), "lint\n");
    let red = shop("printf 'answer: lint broke\\ttill\\nanswer: lint done 1\\n'; exit 1");
    assert_eq!(asks(red.path(), words).code, 1);
}

// Catches a step whose line names the tools' launcher, in a project that holds none of their scripts, never started (S3294).
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_line_that_names_the_launcher_is_run_by_the_running_build_s() {
    let dir = shop("exit 1");
    let line = "scripts/gates/karo-gate.sh project rust/shop/check";
    let list = SHOP.replace("tools/check", line);
    put(dir.path(), karo_project::build::FILE, &list);
    let kept = TempDir::new("listed-kept");
    std::fs::create_dir_all(kept.path().join("scripts/gates")).unwrap();
    let says = "#!/bin/sh\necho \"$* for $KARO_PROJECT_TREE\" >> asked\nprintf 'answer: test passed\\ttill\\nanswer: test done 1\\n'\n";
    write_executable(&kept.path().join(karo_os::kept_build::LAUNCHER), says);
    karo_text::env::set("KARO_GATE_STARTED", kept.path().join("karo-gate"));
    let done = asks(dir.path(), "test --crate till");
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    let top = dir.path().display();
    let want = format!("project rust/shop/check test till for {top}\n");
    assert_eq!(asked(dir.path()), want);
}
