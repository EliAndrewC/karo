// `make promotion-fix`: its words read from the environment. The command itself is `lane_tier/src/promotion_fix.rs`.

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_brief::builder_done::{session_model, Words};

use crate::promotion_fix::promotion_fix;
use crate::runner::check;
use crate::snapshot::{self, Tier};

// One check run in a tree, its output appended to the attempt file: its exit.
type Make<'a> = &'a (dyn Fn(&Path, &str, &Path) -> i32 + Sync);

// The red promotion whose repair the tree at `cwd` is held for, checked and put onto `develop`.
pub(super) fn cli(common: &Path, cwd: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    with(common, cwd, env, (&snapshot::make_fix, &snapshot::tools))
}

// [`cli`] with what starts a program handed in, so that a test drives all the rest of the wiring: a check's run, and the tools' refresh.
fn with(
    common: &Path,
    cwd: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    (make, refresh): (Make, &dyn Fn(&Path)),
) -> Reply {
    let (wait_s, checks) = match check::knobs(common) {
        Ok(knobs) => knobs,
        Err(e) => return super::reply(String::new(), format!("promotion-fix: {e}\n"), 1),
    };
    let word = |name: &str| env(name).unwrap_or_default();
    let (msg, guard, model) = (word("MSG"), word("GUARD"), session_model(&word));
    // the checks run in the builder's own tree, and promotion's is brought for the cache's fill alone
    // PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
    let tree = |commit: &str| snapshot::tree(common, commit);
    let tier = Tier {
        common,
        now: &crate::hold::now,
        wait_s,
        checks: &checks,
        tree: &tree,
        make: &make,
        together: check::together(common).then_some(make),
        push: &snapshot::direct::push,
        mirror: &snapshot::direct::mirror,
        refresh,
        env,
        second: None,
    };
    let words = Words {
        msg: &msg,
        guard: &guard,
        model: &model,
    };
    promotion_fix(&tier, cwd, words)
}

#[cfg(test)]
mod tests;
