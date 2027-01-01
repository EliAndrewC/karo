// The programs a project lists as not to be started by hand, asked in a made-up project's tree.

use karo_os::tempdir::TempDir;

use super::super::classify_at;

const SHOP: &str = "[package]\nmarker = \"pyproject.toml\"\n[kinds]\ncode = [\".py\"]\n[by-hand]\nrefused = [\"pytest\", \"cargo\"]\n";

// Catches a listed runner started by hand unseen, by its path or as a module too, a mention refused, and one refused where nobody lists it.
// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_by_target, EVERYTHING_RUNS_THROUGH_MAKE.fault_escaped.
#[test]
fn a_listed_program_is_refused_in_the_project_that_lists_it() {
    let dir = TempDir::new("by-hand");
    let within = dir.path().join("till");
    std::fs::create_dir_all(within.join("deep")).unwrap();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    let here = within.join("deep").display().to_string();
    let says = |cmd: &str| classify_at(cmd, &here);
    assert_eq!(says("pytest -q"), "ok", "no file");
    let file = dir.path().join(karo_project::build::FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, SHOP).unwrap();
    for cmd in [
        "pytest -q",
        "cd till && .venv/bin/pytest",
        "python3 -m pytest tests",
        "timeout 60 python -B -m pytest",
    ] {
        assert_eq!(says(cmd), "by-hand:pytest", "{cmd}");
    }
    for cmd in [
        "pip show pytest",
        "grep -c 'a|pytest' f",
        "pytest-cov x",
        "cargo tree",
    ] {
        assert_eq!(says(cmd), "ok", "{cmd}");
    }
    let waived = "pytest -q # GUARD_EDIT_OK: by-hand one test under a debugger";
    assert_eq!(says(waived), "guard-edit-ok");
}

// Would catch a listed program classified and then let through.
// Asserts EVERYTHING_RUNS_THROUGH_MAKE.run_by_target.
#[test]
fn a_listed_program_s_call_is_refused_with_its_name() {
    let dir = TempDir::new("by-hand-judged");
    let within = dir.path().join("till");
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    std::fs::create_dir_all(&within).unwrap();
    let file = dir.path().join(karo_project::build::FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, SHOP).unwrap();
    let event = karo_hooks::protocol::Event {
        name: "PreToolUse".to_owned(),
        input: serde_json::json!({"tool_name": "Bash", "tool_input": {"command": "pytest -q"}, "cwd": within}),
    };
    let session = karo_os::session::Session::from_input(&event.input);
    let ctx = super::super::Ctx {
        tree: within.clone(),
        here: within,
    };
    let said = format!("{:?}", super::super::judge(&event, &session, &ctx));
    assert!(said.contains("pytest run outside make"), "{said}");
}
