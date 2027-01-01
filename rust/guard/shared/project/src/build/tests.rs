// Tests of what a project says of its build. The projects are made up, but for the last test's, which is this one.

use std::path::Path;

use karo_os::tempdir::TempDir;

use super::{here, of, refused, Build, Kind, FILE};
use crate::testkit;

// A project in another language than the tools'.
const SNAKE: &str = r##"
[package]
marker = "pyproject.toml"

[kinds]
code = [".py"]
other = ["docs/", ".md", ".toml", "Makefile"]
tests = ["tests/", "test_"]
comment = "#"

[commands]
test = "tools/answer pytest -q"
lint = "ruff check"
"##;

fn put(top: &Path, rel: &str, text: &str) {
    let at = top.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn every(_: &str) -> bool {
    true
}

// Why the files `paths`, each written first, may not pass where every package is tested, "" where they may.
fn why(top: &Path, paths: &[&str]) -> String {
    paths.iter().for_each(|p| put(top, p, "x\n"));
    refused(top, paths.iter().copied(), every).unwrap_or_default()
}

// Catches a line of the file read as another kind, or a folder of `other` passed over for an ending of `code`.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_project_says_its_package_its_kinds_and_its_commands() {
    let build = Build::read(SNAKE, Path::new("/shop")).unwrap();
    assert_eq!(
        (build.package.marker.as_str(), build.package.line.as_str()),
        ("pyproject.toml", "")
    );
    assert_eq!((build.comment.as_str(), build.tests.len()), ("#", 2));
    let named = |name: &str| build.commands.iter().find(|c| c.name == name);
    let test = named("test").unwrap().program();
    assert_eq!(
        test,
        ("/shop/tools/answer".to_owned(), vec!["pytest", "-q"])
    );
    // a step left out is no command of the project's
    assert!(named("coverage").is_none());
    let kinds = [
        ("shop/till.py", Some(Kind::Code)),
        ("docs/figures/plot.py", Some(Kind::Other)),
        ("shop/Makefile", Some(Kind::Other)),
        ("shop/NotAMakefile", None),
        ("shop/till.rs", None),
        ("shop/py", None),
    ];
    for (path, kind) in kinds {
        assert_eq!(build.kind(path), kind, "{path}");
    }
}

// Catches a package missed or taken for one without its line, code said to be tested that no command tests, and the runner's own steps handed on.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_package_is_known_by_its_marker_and_tested_by_the_command_listed() {
    let dir = TempDir::new("build-packages");
    let top = dir.path();
    put(top, "till/pyproject.toml", "x = 1\n");
    let build = Build::read(SNAKE, top).unwrap();
    let above = |path: &str| build.package.above(top, path);
    assert_eq!(above("till/a/b.py").as_deref(), Some("till"));
    assert_eq!(above("b.py"), None);
    assert!(build.tests_code(top, "till/a/b.py") && !build.tests_code(top, "b.py"));
    put(top, "pyproject.toml", "");
    assert_eq!(above("b.py").as_deref(), Some("."));
    assert!(!build.ours("test") && !build.ours("coverage"));
    assert!(build.command("coverage").is_none());
    let none = Build::read(&SNAKE.replace("test = ", "compile = "), top).unwrap();
    assert!(!none.tests_code(top, "till/a/b.py"));
    // cargo's, whose tests are Rust's alone
    put(top, "one/Cargo.toml", "[workspace]\n");
    let rust = Build::read(testkit::BUILD, top).unwrap();
    assert!(rust.ours("test") && !rust.tests_code(top, "one/a.rs"));
    put(top, "one/Cargo.toml", "[package]\n");
    assert!(rust.tests_code(top, "one/a.rs") && !rust.tests_code(top, "one/a.py"));
    assert!(rust.package.is(top, "one"));
    let by_hand = format!("{SNAKE}\n[by-hand]\nrefused = [\"pytest\"]\n");
    assert_eq!(Build::read(&by_hand, top).unwrap().by_hand, ["pytest"]);
}

// Catches a slip in the file read as a line left out, which would let the code it names pass.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_file_with_a_slip_in_it_says_which() {
    let at = |text: &str| Build::read(text, Path::new("/shop")).unwrap_err();
    for (old, new, said) in [
        ("[kinds]", "[kind]", "`kind` is none of"),
        ("code =", "coda =", "[kinds] has no key `coda`"),
        (
            "test = \"tools",
            "tset = \"tools",
            "[commands] has no key `tset`",
        ),
        ("[\".py\"]", "\".py\"", "`code` is not a list"),
        ("[\".py\"]", "[\"\"]", "`code` is not a list"),
        ("[\".py\"]", "[\".md\"]", "`.md` is both `code` and `other`"),
        ("code = [\".py\"]", "", "names no `code`"),
        ("marker = \"pyproject.toml\"", "", "no `marker`"),
        ("\"ruff check\"", "\" \"", "`lint` names no program"),
        ("\"pyproject.toml\"", "3", "`marker` is not a text"),
    ] {
        let why = at(&SNAKE.replacen(old, new, 1));
        assert!(why.contains(said), "{why}");
    }
    assert!(at("kinds = 3\n").contains("`kinds` is no table"));
    assert!(!at("[kinds").is_empty());
}

// Catches code of a kind that no setting knows passed as nothing to test, the trouble F532.T13 found, and a right change refused.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_kind_that_no_setting_knows_is_refused_and_a_known_one_passes() {
    let dir = TempDir::new("build-kinds");
    let top = dir.path();
    put(top, FILE, SNAKE);
    assert_eq!(why(top, &["shop/till.py", "docs/plot.jl", "README.md"]), "");
    let said = why(top, &["shop/till.py", "shop/till.jl"]);
    assert!(said.starts_with("shop/till.jl is of a kind"), "{said}");
    let many = ["a.jl", "b.jl", "c.jl", "d.jl", "e.jl", "f.jl", "g.jl"];
    assert!(why(top, &many).contains("e.jl (+2 more)"));
    // one that the change took away
    assert_eq!(refused(top, ["gone.jl"].into_iter(), every), None);
    // code of a known kind that no package the tools test holds
    let loose = refused(top, ["shop/till.py", "README.md"].into_iter(), |_| false).unwrap();
    assert!(loose.starts_with("shop/till.py is code"), "{loose}");
}

// Catches a test or a package known by Rust's names in a project of another language, and a name that only ends as a test's does.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_project_s_tests_comments_and_packages_are_known_by_its_own_words() {
    let dir = TempDir::new("build-asked");
    let top = dir.path();
    put(top, FILE, SNAKE);
    let build = of(top);
    for (path, test) in [
        ("shop/tests/till.py", true),
        ("shop/test_till.py", true),
        ("shop/latest_till.py", false),
        ("shop/till.py", false),
        ("shop/tests/notes.md", false),
        ("docs/tests/a.py", false),
    ] {
        assert_eq!(build.is_test(path), test, "{path}");
    }
    assert_eq!(build.comment_of("shop/till.py"), Some("#"));
    assert_eq!(build.comment_of("Makefile"), None);
    assert!(build.settles_build("shop/pyproject.toml"));
    assert!(!build.settles_build("docs/pyproject.toml") && !build.settles_build("a.toml"));
    assert_eq!(build.package.above(top, "shop/till.py"), None);
    put(top, "shop/pyproject.toml", "");
    let holder = |p: &str| build.package.above(top, p);
    assert_eq!(holder("shop/a/till.py").as_deref(), Some("shop"));
    put(top, "pyproject.toml", "");
    assert_eq!(holder("till.py").as_deref(), Some("."));
}

// Catches the made-up shop asked as this repository, a crate's `contests.rs` read as its tests, and a workspace's manifest as a package.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn the_project_worked_in_answers_where_a_tree_says_nothing() {
    testkit::shop();
    let build = here();
    assert!(build.is_code("a.rs") && !build.is_code("a.py") && !build.is_code("docs/a.rs"));
    let tests = ["a/tests.rs", "a/b_tests.rs", "a/tests/b.rs"];
    assert!(tests.iter().all(|t| build.is_test(t)) && !build.is_test("a/contests.rs"));
    let dir = TempDir::new("build-of");
    assert_eq!(of(dir.path()), *build);
    put(dir.path(), "rust/Cargo.toml", "[workspace]\n");
    assert_eq!(build.package.above(dir.path(), "rust/a/src/a.rs"), None);
    put(dir.path(), "rust/a/Cargo.toml", "[package]\n");
    let held = build.package.above(dir.path(), "rust/a/src/a.rs");
    assert_eq!(held.as_deref(), Some("rust/a"));
}

// Catches a project whose file is missing or broken passed as one with no code, so that a change of it owes nothing.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_project_that_says_nothing_has_all_but_its_documents_taken_as_code() {
    let build = super::said(Err("no file".to_owned()));
    assert!(build.is_code("shop/till.py") && build.is_test("tests/a.py"));
    assert!(!build.is_code("README.md") && !build.is_code("docs/a.py"));
    assert_eq!(build.comment_of("shop/till.py"), None);
    assert!(!build.settles_build("Cargo.toml"));
    assert_eq!(build.package.above(Path::new("/"), "etc/passwd"), None);
}

// Catches a project with no such file, or a broken one, taken for one with nothing to test.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused, MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn with_no_file_all_but_documents_are_refused() {
    let dir = TempDir::new("build-none");
    let shop = dir.path().join("shop");
    let old = shop.join(".worktrees/b1");
    std::fs::create_dir_all(shop.join(".git/worktrees/b1")).unwrap();
    let link = format!("gitdir: {}\n", shop.join(".git/worktrees/b1").display());
    put(&old, ".git", &link);
    assert_eq!(why(&old, &["README.md"]), "");
    let said = why(&old, &["README.md", "till.py"]);
    let held = said.starts_with("nothing says how till.py is tested");
    assert!(held, "{said}");
    assert!(said.contains("is missing"), "{said}");
    // a tree older than the file is asked as its checkout has it
    put(&shop, FILE, SNAKE);
    assert_eq!(why(&old, &["till.py"]), "");
    put(&old, FILE, "[kinds");
    assert!(why(&old, &["till.py"]).contains("cannot be read"));
}

// Catches the Rust checks run on a project that lists no Rust, or gone quiet where the file lists it or says nothing.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_project_lists_rust_unless_its_file_lists_only_other_code() {
    let dir = TempDir::new("lists-rust");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    assert!(super::lists_rust(&dir));
    put(&dir, FILE, SNAKE);
    assert!(!super::lists_rust(&dir));
    put(&dir, FILE, &SNAKE.replace(".py", ".rs"));
    assert!(super::lists_rust(&dir));
    put(&dir, FILE, "[kinds");
    assert!(super::lists_rust(&dir));
}

// Catches a kind of file that karo itself holds and its own file does not name, which would stop the next change of one at its hand-in.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn this_repository_s_own_file_knows_every_file_it_holds() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let top = own.ancestors().find(|d| d.join(FILE).is_file()).unwrap();
    let build = Build::at(top).unwrap();
    let mut listing = std::process::Command::new("git");
    let out = karo_os::spawn::output(listing.arg("-C").arg(top).args(["ls-files", "-z"])).unwrap();
    let files = String::from_utf8(out.stdout).unwrap();
    let files: Vec<&str> = files.split('\0').filter(|f| !f.is_empty()).collect();
    let unknown: Vec<&&str> = files.iter().filter(|f| build.kind(f).is_none()).collect();
    assert!(files.len() > 1000 && unknown.is_empty(), "{unknown:?}");
}

// Catches a file read as another package's than the nearest above it, a marker without its line taken for one, a project that is one package
// read as having none, and a step the project lists no command for answered with another's.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_file_s_package_is_the_nearest_marked_folder_above_it() {
    let dir = TempDir::new("build-package");
    let top = dir.path();
    let build = Build::read(SNAKE, top).unwrap();
    assert_eq!(build.package.above(top, "shop/a.py"), None);
    put(top, "pyproject.toml", "");
    put(top, "tools/a/pyproject.toml", "");
    let of = |path: &str| build.package.above(top, path).unwrap();
    assert_eq!(of("tools/a/b/c.py"), "tools/a");
    assert_eq!((of("tools/x.py"), of("x.py")), (".".into(), ".".into()));
    let lined = SNAKE.replace("[kinds]", "line = \"[project]\"\n[kinds]");
    let build = Build::read(&lined, top).unwrap();
    assert_eq!(build.package.above(top, "x.py"), None);
    put(top, "pyproject.toml", "[project]\n");
    assert_eq!(build.package.above(top, "tools/a/x.py").unwrap(), ".");
    assert_eq!(
        build.command("test").unwrap().command,
        "tools/answer pytest -q"
    );
    assert_eq!(build.command("test-changed"), None);
}

// Catches a step that the project gives another program started as Rust's, or one it lists nothing for taken from Rust's runner where that
// runs its tests.
// Asserts CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_step_is_the_rust_runner_s_where_the_project_says_so_or_has_it_run_the_tests() {
    let dir = TempDir::new("build-runner");
    let top = dir.path();
    let snake = Build::read(SNAKE, top).unwrap();
    assert!(!snake.by_runner("test") && !snake.by_runner("compile"));
    let rust = SNAKE.replace(
        "tools/answer pytest -q",
        "scripts/gates/karo-gate.sh rust test",
    );
    let rust = Build::read(&rust, top).unwrap();
    assert!(rust.by_runner("test") && rust.by_runner("compile"));
}

// Catches a file that every package hangs on passed over as settling no build, and this process's own project read as one that says nothing.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_shared_file_settles_the_build_and_this_project_says_its_own() {
    let text = SNAKE.replace("[package]", "[package]\nshared = [\"uv.lock\"]");
    let build = Build::read(&text, Path::new("/shop")).unwrap();
    assert!(build.settles_build("uv.lock") && build.settles_build("a/pyproject.toml"));
    assert!(!build.settles_build("a/x.py"));
    assert!(!here().package.marker.is_empty());
}
