// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
// A RUN-LIST BUILDER THAT STOPPED BEFORE BUILDING, TOO EARLY: its report's STATE says `stopped before building` for any reason
// but `already built`, which is a withdrawal with its box ticked. Briefed again at once, the task would only stop another builder
// for the same reason. So the runner logs one [`karo_queue::builder_queue::policy::early::EARLY`] move, does not brief the task
// again in its held tree (`super::resume`), and the ranking passes it over, saying why, until that reason can have changed (the
// queue crate's `policy::early`).
//
// So is one whose builder built it and waits on others (S1610): its STATE says `NOT met: <what is open>` and names what it waits for
// in the forms below. One that names nothing is briefed again at once, as any stop is. Its work stays in the tree it holds, where it is
// briefed again once the hold ends (the queue crate's `handout::idle::stopped`).
//
// SO IS ONE THAT ASKS THE SESSION FOR A GUARD SUITE'S ESTIMATE (S3801), which a builder may not make ([`super::asks::estimate`]): the move
// keeps the suites, the tree and when the report asked, and the hold ends once the lines stand in that tree (`policy::early::estimate`).
// Its end still wakes the session, whose act it waits for.
//
// NEITHER IS A BUILDER CUT SHORT ([`cut_short`], S2744): one that stopped at its context cap did not stop too early, whatever STATE
// says and whatever time it writes, and nor did one that left a handoff and unfinished work with no time or landing named. Each is
// briefed again at once. A landing or a word of the GM's named holds it all the same.
//
// The move names the task and the reason, and what the STATE says will lift the hold, where it says so: `not before <utc>`
// (`until`), or `until <feature> T<n> lands` or `until r<n> lands`, a lane repair, several of them listed (`after`), each landed once
// `develop` holds it; a bare `T<n>` is of the task's own feature. It keeps how the
// task itself reads then too (`reads`), so that a task changed since, its reason perhaps mended, is offered again at once.

use std::path::Path;

use serde_json::{json, Value};

use karo_queue::builder_queue::policy::early::estimate::{ESTIMATE, SINCE, TREE};
use karo_queue::builder_queue::policy::early::{reads, AND, BUILT, EARLY, READS};
use karo_records::features::gm_word;

use super::{asks, handed_off, restart};
use crate::dispatch::builder::FIELD;
use crate::{log, moves};

// The words of a STATE that say its builder stopped before building.
const STOPPED: &str = "stopped before building";
// The words of one that say its builder was stopped by its context cap, not by its own judgment.
const CAPPED: [&str; 4] = [
    "at the context cap",
    "at its context cap",
    "reached the context cap",
    "reached its context cap",
];
// The words of one that say it stopped with something open.
const NOT_MET: &str = "not met";

// The most characters of the reason the move keeps: a line's worth, since each pass of the ranking says it.
// PROCESS: NONE
const WHY_CHARS: usize = 240;

// Logs the hold that report `text` makes of the task of dispatch line `d`, under `common`; whether there was one. It bears the time it is written, never its
// pass's start: a pass that began before its builder's own brief would date the hold before that brief, which then ends it (S2031, S1929).
#[must_use]
pub fn held(common: &Path, d: &Value, text: Option<&str>) -> bool {
    let name = d["task"].as_str().unwrap_or_default();
    let Some(mut mv) = of(name, text) else {
        return false;
    };
    if let Some(r) = reads(&karo_lane_facts::knobs::clone_of(common), name) {
        mv[READS] = json!(r);
    }
    if mv[ESTIMATE].is_string() {
        mv[TREE] = d[FIELD].clone();
        let report = d["report"].as_str().unwrap_or_default();
        mv[SINCE] = json!(super::super::reap::written(report));
    }
    let written = karo_gate_core::record::repo::utc_now();
    log::append(common, &written, moves::MOVE, &mv).is_ok()
}

// The tree of dispatch line `d`, whose builder's end left its task held off, freed where nothing is changed in it: what the
// end's line says of it, "" where the tree stays held. Kept, it stood for as long as the hold with nobody in it (S2931's light1, held to
// 2027-01-01), and the status line named it as waiting. The hold is the task's and stands without its tree.
#[must_use]
pub fn freed(common: &Path, now: &str, d: &Value) -> String {
    let name = d["task"].as_str().unwrap_or_default();
    let tree = Path::new(d[FIELD].as_str().unwrap_or_default());
    let (feature, tasks) = name.split_once(' ').unwrap_or_default();
    let tasks: Vec<String> = tasks.split(',').map(str::to_owned).collect();
    match karo_gate_task_tree::builder_tree::unchanged(common, tree, (feature, &tasks), now) {
        Ok(true) => ", its tree freed with nothing changed in it".to_owned(),
        Ok(false) => String::new(),
        Err(why) => format!(", its tree unchanged and still held ({why})"),
    }
}

// The STATE of report `text`.
fn state_of(text: &str) -> Option<&str> {
    let mut lines = text.lines();
    lines
        .find_map(|l| l.trim().strip_prefix("STATE:"))
        .map(str::trim)
}

// Whether the lowercased STATE `lower` says the context cap stopped its builder.
fn capped(lower: &str) -> bool {
    CAPPED.iter().any(|w| lower.contains(w))
}

// Whether the STATE of report `text`, of the builder of dispatch line `d`, says `stopped before building` of a builder that was cut
// short: no landing and no word of the GM's is named, and either the context cap stopped it, or it names no time, left a handoff
// and left work in its tree, with no estimate asked for. Its end owes another builder, whatever its FOR THE SESSION field says.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
#[must_use]
pub(super) fn cut_short(at: restart::At<'_>, d: &Value, text: Option<&str>) -> bool {
    let Some(state) = text.and_then(state_of) else {
        return false;
    };
    let lower = state.to_ascii_lowercase();
    let Some(from) = lower.find(STOPPED).map(|i| i + STOPPED.len()) else {
        return false;
    };
    let name = d["task"].as_str().unwrap_or_default();
    if lower.contains("already built")
        || super::asks::says_handed_in(state, "handed in:")
        || gm_word::said(state)
        || !after(name, &state[from..]).is_empty()
    {
        return false;
    }
    capped(&lower)
        || (until(&lower[from..]).is_none()
            && text.and_then(asks::estimate).is_none()
            && handed_off::left(at, d).is_some()
            && worked(Path::new(d[FIELD].as_str().unwrap_or_default())))
}

// Whether tree `tree` holds a change not committed outside `specs/`, where every builder writes a line before its first edit.
fn worked(tree: &Path) -> bool {
    let mut ask = std::process::Command::new("git");
    ask.arg("-C").arg(tree);
    ask.args(["status", "--porcelain", "--untracked-files=all", "--"]);
    ask.args([".", ":(exclude)specs"]);
    karo_gate_core::spawn::output(&mut ask)
        .is_ok_and(|o| o.status.success() && !o.stdout.is_empty())
}

// The [`EARLY`] move report `text` makes of task `name`, none where its STATE does not say it stopped before building or built and
// waits ([`waiting`]) or asks for an estimate, or says it was already built or handed in.
#[must_use]
pub fn of(name: &str, text: Option<&str>) -> Option<Value> {
    let text = text?;
    let state = state_of(text)?;
    // ASCII alone, so that a place found in it is the same place in `state`
    let lower = state.to_ascii_lowercase();
    // one that handed in may tell of such a stop as its own work (S163)
    if lower.contains("already built") || super::asks::says_handed_in(state, "handed in:") {
        return None;
    }
    let stopped = lower.find(STOPPED).map(|at| at + STOPPED.len());
    let built = stopped.is_none();
    let estimate = asks::estimate(text);
    let from = stopped.or_else(|| waiting(name, &lower, estimate.is_some()))?;
    let until = until(&lower[from..]);
    let after = after(name, &state[from..]);
    let waits = !after.is_empty() || gm_word::said(state);
    let open = until.is_none() && after.is_empty() && estimate.is_none();
    if (built && open) || (capped(&lower) && !waits) {
        return None;
    }
    let why: String = state[from..]
        .split(';')
        .next()
        .unwrap_or_default()
        .trim_start_matches([':', ',', ' '])
        .trim()
        .chars()
        .take(WHY_CHARS)
        .collect();
    let mut mv = json!({"move": EARLY, "task": name, "why": why});
    if built {
        mv[BUILT] = json!(true);
    }
    if let Some(u) = until {
        mv["until"] = json!(u);
    }
    if !after.is_empty() {
        mv["after"] = json!(after.join(AND));
    }
    if let Some(suites) = estimate {
        mv[ESTIMATE] = json!(suites);
    }
    Some(mv)
}

// Where the reason starts in the lowercased STATE `lower` of a builder of task `name` that stopped with its work done but for what it
// waits on: after its `not met`. None where its hand-in was refused or met a conflict, or for a lane repair, which is held off only
// where it `asks` for a suite's estimate.
fn waiting(name: &str, lower: &str, asks: bool) -> Option<usize> {
    let not = (super::repair_of(name).is_some() && !asks)
        || lower.contains("refused:")
        || lower.contains("conflict:");
    lower
        .find(NOT_MET)
        .map(|at| at + NOT_MET.len())
        .filter(|_| !not)
}

// The time after `not before` in the lowercased STATE `lower`, as a UTC stamp: `2026-12-22T01:00Z`, or its date and time apart
// (`2026-12-22 01:00Z`), its zone given.
fn until(lower: &str) -> Option<String> {
    let (_, rest) = lower.split_once("not before ")?;
    let words: Vec<&str> = rest
        .split_whitespace()
        .take(2)
        .map(|w| w.trim_end_matches([',', ';', ')', '.']))
        .collect();
    let joined = words.join("T");
    // a time with its zone alone: a bare date or a naive time would be read in the host's own zone
    let t = [joined.as_str(), words.first().copied().unwrap_or_default()]
        .into_iter()
        .map(str::to_uppercase)
        .filter(|w| karo_os::iso::moment(w).is_some_and(|(_, zone)| zone.is_some()))
        .find_map(|w| karo_os::iso::parse(&w))?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time past the epoch, in whole seconds"
    )]
    Some(karo_os::iso::utc(t as u64))
}

// What the STATE `state` of a builder of task `name` waits for by name: the tasks and lane repairs between an `until` and its `land` or
// `lands`, as in `until 499 T56 lands` or `until S128, S164 and r673 land`; empty where no `until` reads whole so.
fn after(name: &str, state: &str) -> Vec<String> {
    // a standalone task's number is an `S`, so a bare `T<n>` of one names nothing
    let own = name
        .split_whitespace()
        .next()
        .filter(|f| karo_text::names::is_key(f) && *f != karo_text::names::STANDALONE);
    let words: Vec<&str> = state
        .split_whitespace()
        .map(|w| w.trim_end_matches([',', ';', ')', '.']))
        .collect();
    let from = |(i, w): (usize, &&str)| w.eq_ignore_ascii_case("until").then_some(i + 1);
    words
        .iter()
        .enumerate()
        .filter_map(from)
        .find_map(|i| listed(own, &words[i..]))
        .unwrap_or_default()
}

// The tasks and repairs `words` opens with, up to `land` or `lands`: `499 T56` (a further `T57` is the same feature's), `S128` or
// `standalone S128`, `F499.T56` and `r673`. A `T57` with no feature before it is of `feature`, the stopped task's own
// (532 T44's `until T70 lands`, 2026-12-29). None where another word stands among them, or none of them.
fn listed<'a>(mut feature: Option<&'a str>, words: &[&'a str]) -> Option<Vec<String>> {
    let numbered = |w: &str, p: char| {
        w.strip_prefix(p)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let mut out = Vec::new();
    for w in words {
        if matches!(*w, "land" | "lands") {
            return (!out.is_empty()).then_some(out);
        }
        if *w == "and" {
            continue;
        }
        if karo_text::names::is_key(w) {
            feature = Some(*w);
        } else if numbered(w, 'S') {
            out.push(format!("{} {w}", karo_text::names::STANDALONE));
        } else if numbered(w, 'r') {
            out.push((*w).to_owned());
        } else {
            let own = w.strip_prefix('F').and_then(|r| r.split_once('.'));
            let (f, t) = own.or_else(|| Some((feature?, *w)))?;
            if !(karo_text::names::is_key(f) && numbered(t, 'T')) {
                return None;
            }
            feature = Some(f);
            out.push(format!("{f} {t}"));
        }
    }
    None
}

#[cfg(test)]
mod tests;
