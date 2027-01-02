// THE TIME A TASK LAY OUTSIDE THE DESIGNATED WORK (S3805), in which the runner starts nothing on it: from the pool's log alone, which tells when a
// designation was set, added to and ended, and in each brief under one why its work was in. The set itself is stored nowhere.
//
// A task is in from the line that names it or its feature, or all along where a brief under the same designation said so before. One in for
// another's sake (`come of`, `waits on it`) is in no later than that one was named. In by anything else, from a time no log tells, its wait
// counts as lost, as does the wait of one taken off again (`DROP=` logs no name).
// PROCESS: POOL_TREES_KEPT_BUSY.designated_only

use std::collections::BTreeMap;
use std::path::Path;

use karo_text::names::{is_key, POOL_LOG, STANDALONE};
use serde_json::Value;

use super::super::held_off::{files, logged};
use super::Span;

// What a brief's `designated` says of a task outside: the queue crate's `OUTSIDE`.
const OUTSIDE: &str = "outside";

// A designation: when it stood, and when each name was first in it, a task's file or a whole feature's `F<n>.`.
pub(super) struct Designation {
    from: f64,
    to: f64,
    named: BTreeMap<String, f64>,
}

// The designations that the pool's log tells, the oldest first; one still standing has no end.
pub(super) fn read(common: &Path) -> Vec<Designation> {
    let lines = logged(&common.join(POOL_LOG), "\"event\":\"designated\"");
    let mut out: Vec<Designation> = Vec::new();
    for (at, v) in lines {
        let standing = out.last_mut().filter(|d| d.to >= f64::MAX);
        if v["what"] == "ended" {
            if let Some(d) = standing {
                d.to = at;
            }
            continue;
        }
        let names = v["detail"].as_str().unwrap_or_default().split(", ");
        let names = names.flat_map(|n| match is_key(n) && n != STANDALONE {
            true => vec![format!("F{n}.")],
            false => files(n, ""),
        });
        let new = names.map(|n| (n, at));
        if let Some(d) = standing {
            for (name, at) in new {
                d.named.entry(name).or_insert(at);
            }
        } else {
            out.push(Designation {
                from: at,
                to: f64::MAX,
                named: new.collect(),
            });
        }
    }
    out
}

impl Designation {
    // When the first of `tasks` was named, itself or by its feature.
    fn joined(&self, tasks: &[String]) -> Option<f64> {
        let is = |n: &String| {
            let whole = n.ends_with('.');
            tasks
                .iter()
                .any(|t| t == n || (whole && t.starts_with(n.as_str())))
        };
        let of = self.named.iter().filter(|(n, _)| is(n));
        of.map(|(_, at)| *at).reduce(f64::min)
    }

    // The part of the gap `gap` in which the work `tasks` lay outside; `briefs` are the task's own.
    fn outside(&self, gap: Span, tasks: &[String], briefs: &[(f64, &Value)]) -> Option<Span> {
        let (from, to) = (gap.0.max(self.from), gap.1.min(self.to));
        let why = |v: &Value| v["designated"].as_str().map(str::to_owned);
        let own = briefs.iter().filter(|(_, v)| v["repair"].is_null());
        let mut before = own.filter(|(at, _)| (self.from..=gap.0).contains(at));
        // it was in already
        if before.any(|(_, v)| why(v).is_some_and(|w| w != OUTSIDE)) {
            return None;
        }
        let mut end = self.joined(tasks).map_or(to, |at| at.min(to));
        let next = briefs.iter().find(|(at, _)| *at >= gap.1);
        let said = next.and_then(|(_, v)| why(v)).unwrap_or_default();
        // a brief under this designation that no line naming it accounts for
        if gap.1 < self.to && end >= to && said != OUTSIDE {
            let other = said
                .strip_prefix("come of ")
                .or_else(|| said.strip_suffix(" waits on it"));
            end = self.joined(&files(other?, ""))?;
        }
        (from < end).then_some((from, end.min(to)))
    }
}

// The stretches of the gap `gap` in which its work, `tasks`, lay outside one of `all`. A gap that a lane repair's brief ended has none: an owed
// repair is always in.
pub(super) fn of(
    all: &[Designation],
    gap: Span,
    tasks: &[String],
    briefs: &[(f64, &Value)],
) -> Vec<Span> {
    let met = all.iter().filter(|d| d.from < gap.1 && gap.0 < d.to);
    met.filter_map(|d| d.outside(gap, tasks, briefs)).collect()
}
