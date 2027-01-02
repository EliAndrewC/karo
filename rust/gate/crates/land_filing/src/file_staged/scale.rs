// The 1,000-line bar before validation, asked where the setting `line-bar-at` says so: of a filing onto `staging` ([`over_bar`]), and of a
// hand-in and a promotion ([`over`]).

use std::path::Path;

use karo_gate_core::delta_base;

use super::must;

// PROCESS: FILE_LINE_CAP.filing_asked
// What `karo-gate check file-scale --delta` refuses of `to` over `tip`, the commit `staging` stands at: each source file the filing changes
// that it would leave past the bar. Run in this process, in `tree`, whose files are `to`'s, so a file two sides grew is judged as merged. It
// reads the changed files alone and compiles nothing. Without it a source file the session mends by hand and files would first be refused
// by the promotion's checks, after their builds. A filing that stays under `specs/`, which the bar never reads, is not asked.
pub(super) fn over_bar(tree: &Path, tip: &str, to: &str) -> Result<Vec<String>, String> {
    if specs_alone(tree, tip, to)? {
        return Ok(Vec::new());
    }
    Ok(over(tree, tip, HAND_IN))
}

// The places before validation that ask it, as the setting names them. A filing is asked as a hand-in is: both go onto `staging`.
pub const HAND_IN: &str = "hand-in";
pub const PROMOTION: &str = "promotion";

// What the bar refuses at the place `at` of the files that `tree` changes over `base`; empty where the setting asks it later.
// PROCESS: FILE_LINE_CAP.place_is_a_setting
#[must_use]
pub fn over(tree: &Path, base: &str, at: &str) -> Vec<String> {
    let root = tree.to_string_lossy();
    let args = ["file-scale", "--delta", &root, "--at", at].map(str::to_owned);
    let said = delta_base::with(base, || {
        karo_gate_checks::checks::cli(&args, tree, karo_gate_process_checks::checks::asked)
    });
    said.stderr.trim().lines().map(str::to_owned).collect()
}

// Whether every path `tip..to` changes is under `specs/`: the usual filing.
pub(super) fn specs_alone(tree: &Path, tip: &str, to: &str) -> Result<bool, String> {
    let changed = must(tree, &["diff", "--no-renames", "--name-only", tip, to])?;
    Ok(changed.lines().all(|p| p.starts_with("specs/")))
}
