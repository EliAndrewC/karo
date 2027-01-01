// `make promotion-fix`: its words read from the environment. The command itself is `lane_tier/src/promotion_fix.rs`.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_gate_task_brief::builder_done::{session_model, Words};

use crate::promotion_fix::promotion_fix;
use crate::runner::check;
use crate::snapshot::{self, Tier};

// The red promotion whose repair the tree at `cwd` is held for, checked and put onto `develop`.
pub(super) fn cli(common: &Path, cwd: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let (wait_s, checks) = match check::knobs(common) {
        Ok(knobs) => knobs,
        Err(e) => return super::reply(String::new(), format!("promotion-fix: {e}\n"), 1),
    };
    let word = |name: &str| env(name).unwrap_or_default();
    let (msg, guard, model) = (word("MSG"), word("GUARD"), session_model(&word));
    let tier = Tier {
        common,
        now: &crate::hold::now,
        wait_s,
        checks: &checks,
        tree: &no_tree,
        make: &snapshot::make_fix,
        together: check::together(common).then_some(&snapshot::make_fix),
        push: &snapshot::direct::push,
        mirror: &snapshot::direct::mirror,
        refresh: &snapshot::tools,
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

// The checks run in the builder's own tree: the tier's is promotion's runner's.
fn no_tree(_: &str) -> Result<PathBuf, String> {
    Err("promotion-fix works in the builder's tree alone".to_owned())
}

#[cfg(test)]
mod tests;
