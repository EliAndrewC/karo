// The builder count adjusts itself where the container's process slots run short, so that nobody has to step it by hand. After each
// sample the sampler asks [`decide_rule`] over the samples of the last [`PIDS_UP_S`]. A step is
// written to the stepped count that the queue reads (`karo_lane::builder_auto`), to the lane's log as a `knob` line of
// `builders-auto` with its reason and figures, and to `sampler.log`.
//
// Down one, while the process slots (the sample's `pids`) are past `karo_base::pids::DOWN_FRAC` of `pids.max`: at the limit nothing can
// fork, and the checks fail or hang. Taken at once. Unread or unlimited is never short.
//
// Up, once they have stayed under that line for [`PIDS_UP_S`], the whole way to the ceiling: one builder a gap left places empty for most
// of an hour after the cause had gone. The tiers' knob `step-up-builders`, where it is not 0, is the most one step up adds.
//
// The count never goes past the tiers' builders setting (`make builders-set`, the ceiling, read each sample) nor under
// `builder_auto::FLOOR`. No step comes within [`STEP_GAP_S`] of the last, so that one step shows before the next, but for a step down
// after a step up, since the climb may have been too large.
//
// NOTHING ELSE STEPS IT (`docs/process/MEASURED_MAX_BUILDERS/history.md`). A lowered memory limit lowers the compiler places, and the
// compilers are what fills the memory (`karo_gate_memory::mem_limit`); here the change is only told (`limit.rs`). Another container's load
// slowed no build of ours that was measured. The host's io and the pool trees' build-slot waits (the row's `slot_wait`, by `slots.rs`)
// told of no slower builder either. All four are figures on a step's record.
//
// A sampler re-runs itself on every rebuild, which can come every few minutes, so a history held in its memory alone would never fill
// the window; it takes its history back from its own samples file ([`Adjuster::seeded`]).
//
// The gap is a setting (`lines.rs`, `make tiers`); the others are GUESS constants here (`docs/process/audits/builder-count-auto.md`).

use std::path::Path;

use serde_json::{json, Value};

use karo_base::pids::{self, Slots};
use karo_lane::builder_auto;

pub use lines::{Lines, STEP_GAP_S};

// The seconds of waits and samples that one reading of the build-slot waits spans, so that a wait of a few minutes shows as what it is.
// PROCESS: GUESS - a window of the reported figure alone; nothing is decided by it.
pub const SLOT_RATE_S: u64 = 600;

// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
// The seconds the process slots must stay at or under `karo_base::pids::DOWN_FRAC` of `pids.max` before a step up. GUESS: a check
// run's fan-out lasts minutes, so a lull between two is not read as room.
pub const PIDS_UP_S: u64 = 600;
// How far back the history is kept: the longer of the two windows.
const KEPT_S: u64 = if PIDS_UP_S > SLOT_RATE_S {
    PIDS_UP_S
} else {
    SLOT_RATE_S
};
// The bytes at the samples file's end that a re-run reads its history from. A row is a few kB at most, so the 61 rows of ten
// minutes at ten seconds are well inside it.
const SEED_BYTES: u64 = 1 << 20;

// One sample as the adjuster reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub at: u64,
    // The pool trees held.
    pub held: usize,
    // The container's process slots: `(pids.current, pids.max)`; none where unread or unlimited.
    pub pids: Option<(u64, u64)>,
}

impl Seen {
    // The process slots as read, where they are.
    fn slots(&self) -> Option<Slots> {
        self.pids.map(|(current, max)| Slots {
            current,
            max: Some(max),
        })
    }

    // Whether the process slots are past `karo_base::pids::DOWN_FRAC` of their limit (unread: never).
    fn pids_short(&self) -> bool {
        self.slots().is_some_and(|s| s.over(pids::DOWN_FRAC))
    }
}

// A sample's row read as [`Seen`] at `at`.
#[must_use]
pub fn seen(row: &Value, at: u64) -> Seen {
    let pids = row["pids"]["current"]
        .as_u64()
        .zip(row["pids"]["max"].as_u64());
    Seen {
        at,
        held: row["held"].as_array().map_or(0, Vec::len),
        pids,
    }
}

// A step: the count to, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub to: usize,
    pub why: String,
}

// What the tiers' knobs set of the rule ([`decide_rule`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Deciding {
    // The most builders one step up adds, 0 for all the way: the tiers' knob `step-up-builders`.
    pub climb: usize,
    // The lines and waits that are settings.
    pub lines: Lines,
}

impl Deciding {
    // A step up the whole way, as with every knob at its default.
    // PROCESS: NONE
    pub const ALL: Self = Self {
        climb: 0,
        lines: Lines::UNSET,
    };

    // The knobs' setting in the clone whose git common directory is `common`.
    #[must_use]
    pub fn of(common: &Path) -> Self {
        Self {
            climb: karo_lane::tiers::step_up_builders(common),
            lines: Lines::of(common),
        }
    }
}

// The last step: when, and whether it was up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Last {
    pub at: u64,
    pub up: bool,
}

impl Last {
    // The step a record was written at; none where it names no time.
    fn of(record: &Value) -> Option<Self> {
        let steps = record["from"].as_u64().zip(record["count"].as_u64());
        Some(Self {
            at: record["at"].as_u64()?,
            up: steps.is_some_and(|(from, to)| to > from),
        })
    }
}

// The rule of the opening comment, under the knobs `deciding` holds: `hist` the samples in time order, the last one now; `count` the count
// now, `ceiling` the tiers' setting, `last` the last step (none: never), `every` the sampler's interval.
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
#[must_use]
pub fn decide_rule(
    hist: &[Seen],
    count: usize,
    ceiling: usize,
    last: Option<Last>,
    every: u64,
    deciding: Deciding,
) -> Option<Step> {
    let now = hist.last()?;
    let gap = last.filter(|l| now.at < l.at + deciding.lines.gap_s);
    if let Some(s) = now.slots().filter(|s| s.over(pids::DOWN_FRAC)) {
        let waits = gap.is_some_and(|l| !l.up);
        let room = count > builder_auto::FLOOR.min(ceiling);
        return (room && !waits).then(|| Step {
            to: count - 1,
            why: format!(
                "the container's process slots: {} of {} tasks in use (pids.current), over {} of pids.max ({})",
                s.current,
                s.max.unwrap_or(0),
                pids::DOWN_FRAC,
                s.line(pids::DOWN_FRAC).unwrap_or(0)
            ),
        });
    }
    let room = ceiling.saturating_sub(count);
    if gap.is_some() || room == 0 || !calm(hist, now.at, every) {
        return None;
    }
    let by = match deciding.climb {
        0 => room,
        most => room.min(most),
    };
    let read = now.slots().map_or_else(
        || "unread".to_owned(),
        |s| format!("{} of {}", s.current, s.max.unwrap_or(0)),
    );
    Some(Step {
        to: count + by,
        why: format!(
            "process slots under {} of pids.max for {} min ({read} now)",
            pids::DOWN_FRAC,
            PIDS_UP_S / 60
        ),
    })
}

// Whether no sample of `hist` in the [`PIDS_UP_S`] before `now` was short of process slots, and the history reaches back that far (its
// first sample within `every` of the window's start).
fn calm(hist: &[Seen], now: u64, every: u64) -> bool {
    let from = now.saturating_sub(PIDS_UP_S);
    let reaches = hist.first().is_some_and(|f| f.at <= from + every);
    reaches && !hist.iter().any(|s| s.at >= from && s.pids_short())
}

// The adjuster's state across samples: the history and the build-slot waits read so far.
#[derive(Default)]
pub struct Adjuster {
    pub hist: Vec<Seen>,
    pub slots: slots::Waits,
    // The memory limit as last read.
    pub limit: limit::Limit,
}

impl Adjuster {
    // An adjuster with no history: its first sample takes the event logs' ends.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // An adjuster whose history is the rows of the samples file `samples` in the kept window before `at`, for a sampler that was
    // just started or re-run. A row that does not read, or names no time, is skipped; the history is empty where the file cannot be
    // read.
    #[must_use]
    pub fn seeded(samples: &Path, at: u64, every: u64) -> Self {
        use std::io::{Read as _, Seek as _, SeekFrom};
        let mut a = Self::new();
        let Ok(mut file) = std::fs::File::open(samples) else {
            return a;
        };
        let len = file.metadata().map_or(0, |m| m.len());
        let _ = file.seek(SeekFrom::Start(len.saturating_sub(SEED_BYTES)));
        let mut bytes = Vec::new();
        let _ = file.read_to_end(&mut bytes);
        let from = at.saturating_sub(KEPT_S + every);
        for line in String::from_utf8_lossy(&bytes).lines() {
            let Ok(row) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "epoch seconds of a sample's own time"
            )]
            let when = row["utc"]
                .as_str()
                .and_then(karo_os::iso::parse)
                .map(|t| t as u64);
            if when.is_some_and(|t| t < at) {
                // whatever its age: a limit changed while no sampler ran is said by the next
                a.limit.read(&row);
            }
            if let Some(t) = when.filter(|t| *t >= from && *t < at) {
                a.hist.push(seen(&row, t));
            }
        }
        a
    }

    // The sample `row` at `at` given its `slot_wait` reading: the pool trees' wait minutes in the last [`SLOT_RATE_S`], over the
    // tree-hours its samples held, this one's included.
    fn slot_reading(&mut self, common: &Path, row: &mut Value, at: u64, every: u64) {
        self.slots.scan(common);
        #[expect(
            clippy::cast_precision_loss,
            reason = "epoch seconds and sample counts are far under 2^52"
        )]
        let (now, from) = (at as f64, at.saturating_sub(SLOT_RATE_S) as f64);
        self.slots.prune(from);
        let wait_min = self.slots.within(from, now) / 60.0;
        let held_now = row["held"].as_array().map_or(0, Vec::len);
        let tree_s: usize = self
            .hist
            .iter()
            .filter(|s| s.at > at.saturating_sub(SLOT_RATE_S) && s.at < at)
            .map(|s| s.held)
            .sum::<usize>()
            + held_now;
        #[expect(
            clippy::cast_precision_loss,
            reason = "epoch seconds and sample counts are far under 2^52"
        )]
        let tree_h = (tree_s as f64) * (every as f64) / 3600.0;
        let per = (tree_h > 0.0).then(|| wait_min / tree_h);
        if let Some(fields) = row.as_object_mut() {
            fields.insert(
                "slot_wait".to_owned(),
                json!({"per_tree_hour": per, "wait_min": wait_min, "tree_h": tree_h, "window_s": SLOT_RATE_S}),
            );
        }
    }

    // After the sample `row` at `at`: its build-slot reading added to it, the history kept to its window, the rule asked against
    // the stepped count under `common` (none: the ceiling), and a step recorded. What it said, for `sampler.log`; none where there
    // was no step and the memory limit did not change.
    pub fn after(
        &mut self,
        common: &Path,
        row: &mut Value,
        at: u64,
        ceiling: usize,
        every: u64,
    ) -> Option<String> {
        self.slot_reading(common, row, at, every);
        let was = self.limit.now();
        self.limit.read(row);
        self.limit.put(row);
        let deciding = Deciding::of(common);
        self.hist.push(seen(row, at));
        let keep_from = at.saturating_sub(KEPT_S + every);
        self.hist.retain(|s| s.at >= keep_from);
        let record = builder_auto::record(common);
        let stepped = record
            .as_ref()
            .and_then(|r| r["count"].as_u64())
            .and_then(|n| usize::try_from(n).ok());
        let count = stepped.unwrap_or(ceiling).min(ceiling);
        let last = record.as_ref().and_then(Last::of);
        let step = decide_rule(&self.hist, count, ceiling, last, every, deciding);
        let told = limit::tell(common, at, (was, self.limit.now()));
        let stepped = step.map(|s| write(common, row, at, count, ceiling, &s));
        let said: Vec<String> = told.into_iter().chain(stepped).collect();
        (!said.is_empty()).then(|| said.join("\n"))
    }
}

// A step recorded where the opening comment says; the line it says for `sampler.log`.
fn write(common: &Path, row: &Value, at: u64, from: usize, ceiling: usize, step: &Step) -> String {
    let utc = super::utc(at);
    let figures = json!({"host": row.get("host"), "own": row.get("own"), "others": row.get("others"),
        "others_unknown": row.get("others_unknown"), "slot_wait": row.get("slot_wait"), "shared": row.get("shared"), "limit": row.get("limit"), "pids": row.get("pids")});
    let rec = json!({"count": step.to, "ceiling": ceiling, "at": at, "utc": utc, "from": from, "why": step.why, "figures": figures});
    let _ = std::fs::write(builder_auto::path(common), format!("{rec}\n"));
    let line = json!({"knob": "builders-auto", "from": from.to_string(), "to": step.to.to_string(), "why": step.why,
        "who": "the sampler (461 T231)", "ceiling": ceiling, "figures": figures});
    let logged = karo_lane::lane_log::write::append(common, &utc, "knob", &line)
        .err()
        .map_or_else(String::new, |e| format!(" (the lane's log: {e})"));
    format!(
        "{utc} builders {from} -> {} (ceiling {ceiling}): {}{logged}",
        step.to, step.why
    )
}

pub mod limit;
mod lines;
pub mod slots;

#[cfg(test)]
mod tests;
