// Code that nothing would test, by the project's `build.toml`, asked of a snapshot before any check (`snapshot/questions.rs`).

use super::super::questions;
use super::*;
use crate::tier::UNTESTED;

const BUILD: &str = "[package]\nmarker = \"pyproject.toml\"\n[kinds]\ncode = [\".py\"]\nother = [\".md\", \".toml\"]\n[commands]\ntest = \"pytest\"\n";

// Catches code of another language that nothing would test let onto `develop`, a tested change or a document held with it, and a project with
// no `build.toml` held here and not by its runner.
// Asserts CHECK_RUN_AT_LATEST_STAGE.untested_code_refused.
#[test]
fn a_snapshot_with_code_in_no_package_is_held_before_any_check() {
    let w = World::new("loose-code");
    let attempt = w.common.join("check-1.log");
    std::fs::write(&attempt, "").unwrap();
    let commit = |file: &str, text: &str| {
        commit(&w.root, file, text);
        git(&w.root, &["rev-parse", "HEAD"]).trim().to_owned()
    };
    let of = |d: &str, s: &str| {
        let found = questions::ask(&w.root, &attempt, (s, d), &[s.to_owned()]).unwrap();
        (found.red(), found.said().join(""))
    };
    let base = commit("shop/pyproject.toml", "");
    let early = commit("till/a.py", "x\n");
    assert!(of(&base, &early).0.is_empty());
    let from = commit(".settings/project/build.toml", BUILD);
    commit("a.md", "x\n");
    assert!(of(&from, &commit("shop/a.py", "x\n")).0.is_empty());
    let (red, why) = of(&from, &commit("till/b.py", "x\n"));
    assert_eq!(red, [UNTESTED]);
    assert!(
        why.contains("till/b.py") && !why.contains("shop/a.py"),
        "{why}"
    );
    assert!(std::fs::read_to_string(&attempt).unwrap().contains(&why));
}
