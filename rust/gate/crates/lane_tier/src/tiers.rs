// `karo-gate lane tiers` (`make tiers`): the knobs of the three branches shown, and one of them set - the one place a knob changes.
// The record and its reader are `karo_lane::tiers` (`.settings/switches.toml` of the coordinator's tree, read by every tree and
// by the guard's Stop rule); this is the command over it, in the lane's crate because a set also writes a `knob` line on the lane's
// log, so that every count can be cut at the change.
//
// A set is refused outside the coordinator's tree: `make tiers` commits the file there, and a commit made in a pool tree or the
// lane's tree would record that tree's copy, which no reader reads.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::compiler_places::{self, Laid};
use karo_lane::pool_hold::category;
use karo_lane::tiers::{self, By};
use karo_text::layout::Layout;
use serde_json::json;

use crate::git::git;
use crate::log;

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// `make tiers`: the record's knobs as the coordinator's tree of `common` holds them.
#[must_use]
pub fn show(common: &Path) -> Reply {
    let shown = tiers::describe(&Layout::from_common(common).switch_home());
    reply(format!("{shown}\n"), String::new(), 0)
}

// `make tiers SET=<knob>=<value> REASON="<why>"`, run from `cwd` at `now`: the record written, the `knob` line appended to the
// lane's log, the change and the record said. Exit 2 where nothing was written (a tree that is not the coordinator's, a pair that
// is none, the record's own refusals); 1 where the record was written and the log's
// line was not.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
#[must_use]
pub fn set(common: &Path, cwd: &Path, pair: &str, why: &str, now: &str) -> Reply {
    let refused = |why: String| {
        reply(
            String::new(),
            format!("tiers: refused - nothing written: {why}\n"),
            2,
        )
    };
    let clone = match in_clone(common, cwd) {
        Ok(clone) => clone,
        Err(why) => return refused(why),
    };
    let Some((knob, to)) = pair.split_once('=') else {
        return refused(format!("SET={pair} names no value - make tiers SET=<knob>=<value> REASON=\"<why>\" (make tiers lists the knobs)"));
    };
    let user = user(cwd);
    let by = By {
        why,
        who: &user,
        utc: now,
    };
    let done = match tiers::set(&clone, knob, to, by) {
        Ok(done) => done,
        Err(why) => return refused(why),
    };
    let held = if knob == tiers::MAP_WORK {
        category::lines(common, &category::held(common))
    } else {
        String::new()
    };
    let said = format!("{}{}\n{held}", changed(&done), tiers::describe(&clone));
    match logged(common, now, &done, by) {
        Ok(()) => reply(said, String::new(), 0),
        Err(e) => reply(said, e, 1),
    }
}

// [`show`], with what builds read under `slots` said where it is not the count on record, the account builders start on
// now with each key's dollars, and each setting whose value differs
// from `staging`'s ([`off_staging`]).
#[must_use]
pub fn show_here(common: &Path, slots: &Path) -> Reply {
    let mut shown = show(common);
    let laid = compiler_places::ALL.into_iter();
    shown
        .stdout
        .extend(laid.filter_map(|l| l.differs(slots, l.recorded(common))));
    let env = |k: &str| karo_text::env::opt(k);
    let account = karo_gate_lane_dispatch::dispatch::account::shown(common, &env);
    shown.stdout.push_str(&account);
    shown.stdout.push_str(&off_staging::said(common));
    shown
}

// [`set`], and at a knob the builds read (`karo_lane::compiler_places`) the count laid under `slots` too, where every build that starts
// afterwards reads it. The record is written first, so a refusal changes no build's count; a file that could not be written
// after it is exit 1, with the command that writes it.
#[must_use]
pub fn set_here(
    common: &Path,
    cwd: &Path,
    pair: &str,
    why: &str,
    now: &str,
    slots: &Path,
) -> Reply {
    let places = pair
        .split_once('=')
        .and_then(|(knob, to)| Some((Laid::of(knob)?, to)));
    if let Some(Err(why)) = places.map(|(laid, to)| laid.takes(to)) {
        let refused = format!("tiers: refused - nothing written: {why}\n");
        return reply(String::new(), refused, 2);
    }
    let mut done = set(common, cwd, pair, why, now);
    let Some((laid, to)) = places.filter(|_| done.code != 2) else {
        return done;
    };
    if let Err(e) = laid.write(slots, to) {
        done.code = 1;
        let _ = write!(done.stderr, "tiers: the record is written and {e}");
    }
    done
}

// The coordinator's tree of `common` (the layout's switch home) where `cwd` is that tree; else why a knob is not set from there.
pub(crate) fn in_clone(common: &Path, cwd: &Path) -> Result<std::path::PathBuf, String> {
    let clone = Layout::from_common(common).switch_home();
    // a git that failed is said as that, never as a tree named ""
    let Some(top) = git(cwd, &["rev-parse", "--show-toplevel"]) else {
        return Err(format!(
            "a knob is set in the coordinator's tree, whose .settings/switches.toml every tree reads and where make tiers commits it, and git could not name the tree {} is in (git rev-parse --show-toplevel failed) - run it in {}",
            cwd.display(),
            clone.display()
        ));
    };
    if Path::new(top.trim()) != clone {
        return Err(format!("a knob is set in the coordinator's tree, whose .settings/switches.toml every tree reads and where make tiers commits it, and this tree is {} - run it in {}", top.trim(), clone.display()));
    }
    Ok(clone)
}

// Who sets a knob: `cwd`'s git `user.name`, `unknown` where none is set.
pub(crate) fn user(cwd: &Path) -> String {
    let name = git(cwd, &["config", "user.name"]).unwrap_or_default();
    Some(name.trim())
        .filter(|w| !w.is_empty())
        .unwrap_or("unknown")
        .to_owned()
}

// A change's first line, as every set says it.
pub(crate) fn changed(done: &tiers::Change) -> String {
    format!("tiers: {} {} -> {}\n", done.knob, done.from, done.to)
}

// The change's `knob` line on the lane's log; `Err` is the line the reply's stderr says.
pub(crate) fn logged(common: &Path, now: &str, done: &tiers::Change, by: By) -> Result<(), String> {
    let line = json!({"knob": done.knob, "from": done.from, "to": done.to, "why": by.why.trim(), "who": by.who});
    log::append(common, now, "knob", &line).map_err(|e| format!("tiers: the record is written and the lane's log has no knob line for {} (a count cut at the change will miss it): {e}\n", done.knob))
}

mod off_staging;

#[cfg(test)]
mod tests;
