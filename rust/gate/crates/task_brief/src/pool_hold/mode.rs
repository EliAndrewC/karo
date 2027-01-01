// PROCESS: `POOL_TREES_KEPT_BUSY.mode_of_work_said`
// `karo-gate work-mode`: the mode of work that stands and what the main session may do in it (`karo_lane::pool_hold::mode`), or with `SET=` and
// the GM's words the mode they give. It keeps no record of its own: setting a mode sets what it is read from.
//
// - `BACKLOG` ends the designated work and the run list;
// - `DESIGNATED` designates `WORK=`, as `make designate` does, a run list ended first;
// - `ONE BY ONE` lets nothing start but what the GM names, as the soft cap does, until they set another mode.
//
// It moves no cap, lifts no hold but that of a task named in `WORK=`, and touches no pause: while the soft cap's stands, the mode set is the one that
// comes back after it, and the GM's own stop (`make pool-pause`) stands until `make pool-resume`. Either is said.

use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::pool_hold::mode::{clear, read, said, set, Mode};
use karo_lane::pool_hold::{self, designated};
use serde_json::json;

use super::designate::{self, Words};
use crate::builder_tree::{log_in, pool, refused};
use crate::reply;

// `karo-gate work-mode` from `cwd`, its words read from `WORK_MODE_SET`, `_WORK` and `_GM`.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let env = |k: &str| std::env::var(k).ok();
    let var = |k: &str| env(&format!("WORK_MODE_{k}")).unwrap_or_default();
    let utc = karo_gate_core::record::repo::utc_now();
    run(
        cwd,
        (&var("SET"), &var("WORK"), var("GM").trim()),
        &env,
        &utc,
    )
}

// The verb over the clone of `cwd` at `utc`: the mode `set` with the work `work` on the GM's words `gm`; with none of these, what stands.
#[must_use]
pub fn run(
    cwd: &Path,
    (set, work, gm): (&str, &str, &str),
    env: &dyn Fn(&str) -> Option<String>,
    utc: &str,
) -> Reply {
    let no = |why: String| refused(format!("work-mode: {why}; nothing set\n"));
    let common = match pool(cwd) {
        Ok(p) => p.common,
        Err(why) => return refused(format!("work-mode: {why}\n")),
    };
    if [set, work, gm].iter().all(|w| w.trim().is_empty()) {
        return reply(said(&common) + "\n", String::new(), 0);
    }
    let Some(mode) = Mode::named(set) else {
        return no(format!(
            "SET=\"{set}\" is no mode: BACKLOG, DESIGNATED or \"ONE BY ONE\""
        ));
    };
    if gm.is_empty() {
        return no("GM=\"<their words>\" is missing: only the GM changes the mode".to_owned());
    }
    if mode != Mode::Designated && !work.trim().is_empty() {
        return no(
            "WORK= names the work of SET=DESIGNATED alone; one task is started by make pool-start"
                .to_owned(),
        );
    }
    let (out, code) = match turned(cwd, &common, (mode, work, gm), env, utc) {
        Ok(out) => (out, 0),
        Err(why) => return no(why),
    };
    log_in(
        &common,
        &json!({"utc": utc, "event": "work-mode", "mode": mode.name(), "gm": gm}),
    );
    let after = if read(&common) == mode {
        String::new()
    } else {
        format!("work-mode: {} is set beneath the soft cap's pause and comes back with its end: the GM raises the cap, or make pool-resume ends the pause at their word\n", mode.name())
    };
    reply(out + &after + &said(&common) + "\n", String::new(), code)
}

// What the mode is read from set to `mode`; what `make designate` said of its work.
//
// # Errors
// Why nothing was set.
fn turned(
    cwd: &Path,
    common: &Path,
    (mode, work, gm): (Mode, &str, &str),
    env: &dyn Fn(&str) -> Option<String>,
    utc: &str,
) -> Result<String, String> {
    let mut out = String::new();
    match mode {
        Mode::OneByOne => {
            set(
                common,
                &format!("the mode ONE BY ONE, the GM: \"{gm}\""),
                utc,
            )?;
            return Ok(out);
        }
        Mode::Backlog => {
            pool_hold::run::clear(common)?;
            designated::change(common, Option::take)?;
        }
        Mode::Designated if work.trim().is_empty() => {
            if designated::read(common).is_none() {
                return Err(
                    "nothing is designated: WORK=\"<feature or task> ...\" names the work"
                        .to_owned(),
                );
            }
        }
        Mode::Designated => {
            // read before the run list goes, so that a wrong name ends nothing
            designate::named(cwd, work)?;
            pool_hold::run::clear(common)?;
            let w = Words {
                work: work.to_owned(),
                gm: gm.to_owned(),
                ..Words::default()
            };
            let set = designate::run(cwd, &w, env, utc);
            if set.code != 0 {
                return Err(set.stderr.trim_end().to_owned());
            }
            out = set.stdout;
        }
    }
    clear(common)?;
    Ok(out)
}

#[cfg(test)]
mod tests;
