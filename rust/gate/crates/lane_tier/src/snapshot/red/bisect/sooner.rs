// What a prefix that passed its quick checks is asked before the whole of the checks that compile: the tests of the crates the snapshot is
// red in, where the prefix changed the crate's own files. The whole check asks each of those crates too, and stands on the same kept greens,
// so where they pass it goes on with nothing run twice. Where one is red the whole is not run: it could only say so again, at the end of
// every other crate's build. On check-4462's prefix 8 it said so after 17.8 minutes (2026-12-28).
//
// A red crate the prefix left alone is not asked first: the whole does not run it as a rule, so on a green prefix it would be work added. It
// is asked once another is red, as are the red suites, since the change is charged by what its prefix's output shows (`super::shown_at`).
// One that rests on no file the prefix changed is left out there too: its red is no change's of the prefix.

use std::path::Path;

use karo_gate_land_base::branches::DEVELOP;
use karo_gate_rustc_base::built::rests_on;

use super::super::{git, named, tip, Snap, Tier};
use super::Asking;

// The runs asked first, and those asked once one of them is red.
pub(super) struct Sooner {
    pub first: Vec<Asking>,
    pub then: Vec<Asking>,
}

// What the prefix in `tree` is asked before its `slow` checks; none where the whole is to be asked at once: a part of a red, which is asked
// by its own runs already, a red no crate's tests answer, or a prefix that changed none of the red crates.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search
pub(super) fn of(t: &Tier, snap: &Snap, tree: &Path, slow: &[String]) -> Option<Sooner> {
    let red = slow.iter().filter(|c| snap.red.contains(c));
    let (suites, tests): (Vec<String>, Vec<String>) =
        red.cloned().partition(|c| named::runs_hooks(c));
    if snap.part.is_some() || tests.is_empty() {
        return None;
    }
    let red = [tests.clone(), suites.clone()].concat();
    let runs = tip::answering(t, snap, &red).filter(|r| r.held_by(tree))?;
    let files = changed(tree, snap.since.unwrap_or(DEVELOP));
    let files: Vec<&str> = files.lines().collect();
    let (own, mut others): (Vec<&String>, Vec<&String>) = runs
        .crates()
        .iter()
        .partition(|c| files.iter().any(|f| crate_of(tree, f) == Some(c)));
    if own.is_empty() {
        return None;
    }
    others.retain(|c| rests_on(tree, c, &files));
    // no `KARO_RUST_FRESH`: the whole check stands on a kept green too
    let ask = |c: &String| (format!("rust-test CRATE={c}"), tests.clone());
    let hooks = runs.targets().into_iter().filter(|t| named::runs_hooks(t));
    let hooks = hooks.map(|t| (t, suites.clone()));
    Some(Sooner {
        first: own.into_iter().map(ask).collect(),
        then: others.into_iter().map(ask).chain(hooks).collect(),
    })
}

// The files that differ in `tree`, its uncommitted cures and repairs among them, from where it left `from`, as `rust-changed` counts them.
fn changed(tree: &Path, from: &str) -> String {
    let base = git(tree, &["merge-base", from, "HEAD"]).unwrap_or_default();
    let args = ["diff", "--no-renames", "--name-only", base.trim()];
    git(tree, &args).unwrap_or_default()
}

// The crate that holds `file`: the nearest directory above it with a manifest in `tree`.
fn crate_of<'a>(tree: &Path, file: &'a str) -> Option<&'a str> {
    let mut above = Path::new(file).ancestors().skip(1);
    let dir = above.find(|d| tree.join(d).join("Cargo.toml").is_file())?;
    dir.to_str()
}
