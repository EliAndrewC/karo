// `--ahead [ROOT]` (the end of a builder's `make rust-test`): the tests of the change that state no rule and its settings that cite no
// decision, said while the builder is still at work on them. `make builder-checks` stops before compiling on either, and that run is
// spent: of 64 such stops for a test, 46 came in a session that had run `make rust-test` before (S2765). It refuses and writes nothing.

use std::path::Path;
use std::sync::LazyLock;

use super::{format, judge_for, named, of_change, refs, specs_alone, tests_near, Reach, DIR};
use crate::checks::Outcome;

// The words the two refusals are told by: `tested.rs`'s of a test and `settings.rs`'s of a setting.
const KINDS: [&str; 2] = ["names no rule of its card", "cites no process decision"];

pub(super) fn said(root: &Path) -> Outcome {
    if !root.join(DIR).is_dir() {
        return Outcome::out(String::new());
    }
    of_change(root, of)
}

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another
// [`said`], of the files `changed` against `base`, `placed` those of them added or deleted: the delta form's own judgment, so that what
// is said here is what that form refuses.
fn of(root: &Path, base: &str, changed: &[String], placed: &[String]) -> Outcome {
    let moves = LazyLock::new(|| refs::moves(root, base, changed, placed));
    let verdict = specs_alone::judged(root, changed, placed).unwrap_or_else(|| {
        let today = karo_gate_core::record::bundle::today();
        judge_for(root, &today, None, Reach::Change(changed, &moves))
    });
    let tests = tests_near(root, changed);
    let stated = format::rule("tested_behaviors_stated");
    let lines: String = verdict
        .problems
        .iter()
        .filter(|p| KINDS.iter().any(|k| p.contains(k)))
        .filter(|p| named(p, changed) || (p.contains(&stated) && named(p, &tests)))
        .map(|p| format!("- {p}\n"))
        .collect();
    if lines.is_empty() {
        return Outcome::out(lines);
    }
    Outcome::out(format!(
        "rust-test: `make builder-checks` will stop before it compiles on what follows - mend it now, with the code:\n{lines}"
    ))
}
