// THE OTHER WAITS THAT NOTHING WAS WAITING FOR A BUILDER IN (S3573), left out of [`super::minutes::BETWEEN`] beside the holds of
// [`super::held_off`], each cut to the task's own gaps, from a hand-in, a given tree or a light give-back to its next brief: the runner switched
// off; the pool paused for the account's cap; a hand-in awaiting promotion, until the repair it brought is filed; a finished task briefed again;
// and, after a hold or a light give-back, the queue for as long as no builder place stood empty. Also (S3764) a hold set by `make pool-hold` or
// `make run-stop`, from its `hold-set` line to the `hold-lifted` one, or to the task's next brief: a task's own hold, its whole feature's
// (named by the number alone), or a category's (`CATEGORY=` or a switch's `research` and `map`,
// its `hold-category-set` line naming the tasks), each ended by its own lift. Also (S3805) the time the task lay outside the designated work, by [`outside`].
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::BTreeMap;
use std::path::Path;

use karo_text::names::{is_key, lane_dir, LANE_LOG, POOL_LOG, STANDALONE};
use serde_json::Value;

use super::finished::{branch, closings, Closings};
use super::held_off::{files, logged};
use super::{lines, utc};

// How the lane's `run-places` lines say that the account's cap pauses the pool.
const PAUSED: [&str; 2] = ["under the pool's pause", "the pool is paused"];

pub type Span = (f64, f64);

mod outside;

// A hold set or lifted.
struct Held {
    at: f64,
    set: bool,
    // which hold: a lift ends the setting of the same one alone
    key: String,
    // the task files a setting holds; a whole feature's is `F<n>.`, what each of its files opens with
    of: Vec<String>,
}

// The holds that the line `v` of the pool's log at `at` sets or lifts: one for each name held, one for a category.
fn holds(at: f64, v: &Value) -> Vec<Held> {
    let (set, category) = match v["event"].as_str() {
        Some("hold-set") => (true, false),
        Some("hold-lifted") => (false, false),
        Some("hold-category-set") => (true, true),
        Some("hold-category-lifted") => (false, true),
        _ => return Vec::new(),
    };
    let names = v["names"].as_array().into_iter().flatten();
    let names = names.filter_map(Value::as_str);
    let of = |n: &str| match is_key(n) && n != STANDALONE {
        true => vec![format!("F{n}.")],
        false => files(n, ""),
    };
    let held = |key: &str, of| Held {
        at,
        set,
        key: key.to_owned(),
        of,
    };
    match v["category"].as_str() {
        Some(c) if category => vec![held(&format!("category {c}"), names.flat_map(of).collect())],
        _ => names.map(|n| held(n, of(n))).collect(),
    }
}

pub struct Waits {
    // each line of the pool's log about the look's tasks, with their files
    pool: Vec<(f64, Value, Vec<String>)>,
    // each setting and lift of a hold
    held: Vec<Held>,
    // each time that designated work stood
    designated: Vec<outside::Designation>,
    // in which no builder could be started on any task
    stopped: Vec<Span>,
    // in which every builder place was taken
    full: Vec<Span>,
    // the task files that each commit of `staging` closed
    closed: Closings,
    // when each lane repair was filed, by its number
    filed: BTreeMap<String, f64>,
}

// The stretches from a line that `says` opens one to the next that says it is over; one still open has no end.
fn stretches(lines: &[(f64, Value)], says: impl Fn(&Value) -> Option<bool>) -> Vec<Span> {
    let (mut out, mut open) = (Vec::new(), None);
    for (at, on) in lines.iter().filter_map(|(at, v)| Some((*at, says(v)?))) {
        if on {
            open = open.or(Some(at));
        } else if let Some(from) = open.take() {
            out.push((from, at));
        }
    }
    out.extend(open.map(|from| (from, f64::MAX)));
    out
}

impl Waits {
    #[must_use]
    pub fn read(common: &Path, tasks: &[String]) -> Self {
        let pool = logged(&common.join(POOL_LOG), "\"detail\"").into_iter();
        let pool = pool.map(|(at, v)| {
            let of = files(v["detail"].as_str().unwrap_or_default(), "");
            (at, v, of)
        });
        let pool: Vec<_> = pool
            .filter(|(_, _, of)| of.iter().any(|f| tasks.contains(f)))
            .collect();
        let first = pool.iter().map(|(at, ..)| *at).reduce(f64::min);
        let closed =
            first.and_then(|at| closings(common, (&branch(common), &utc(at - lines::BACK_S))).ok());
        let lane = lane_dir(common).join(LANE_LOG);
        let mut stopped = stretches(&logged(&lane, "\"run-dispatch\""), |v| {
            (v["knob"] == "run-dispatch").then(|| v["to"] == "session")
        });
        let places = logged(&lane, "\"run-places\"");
        stopped.extend(stretches(&places, |v| {
            let why = v["why"].as_str()?;
            Some(PAUSED.iter().any(|p| why.contains(p)))
        }));
        let full = stretches(&places, |v| Some(v["empty"].as_u64()? == 0));
        let filed = logged(&lane, "\"eject\"").into_iter();
        let filed = filed.filter_map(|(at, v)| Some((v["repair"].as_str()?.to_owned(), at)));
        let held = logged(&common.join(POOL_LOG), "\"hold-").into_iter();
        let held = held.flat_map(|(at, v)| holds(at, &v));
        Waits {
            held: held.collect(),
            designated: outside::read(common),
            pool,
            stopped,
            full,
            closed: closed.unwrap_or_default(),
            filed: filed.collect(),
        }
    }

    // Whether the commit of the hand-in `done` closed the file `task`.
    fn closed(&self, done: &Value, task: &str) -> bool {
        let closed = done["commit"].as_str().and_then(|c| self.closed.get(c));
        closed.is_some_and(|names| names.iter().any(|n| n == task))
    }

    // The stretches to leave out for the task whose file is `task`, whose holds ended at `ended`.
    #[must_use]
    pub fn of(&self, task: &str, ended: &[f64]) -> Vec<Span> {
        let own = || {
            self.pool
                .iter()
                .filter(|(_, _, of)| of.iter().any(|f| f == task))
        };
        let started = || own().filter(|(_, v, _)| v["event"] == "brief");
        let briefs: Vec<(f64, &Value)> = started().map(|(at, v, _)| (*at, v)).collect();
        let next = |from: f64| briefs.iter().find(|(at, _)| *at > from);
        let mut gaps = Vec::new();
        let mut asked = self.stopped.clone();
        let mut queued: Vec<f64> = ended.to_vec();
        for (at, v, _) in own() {
            let event = v["event"].as_str().unwrap_or_default();
            if !["done", "release", "light-back"].contains(&event) {
                continue;
            }
            let Some((brief, b)) = next(*at) else {
                continue;
            };
            gaps.push((*at, *brief));
            if b["repair"].is_null() {
                // a builder is given all that its brief names, and one of them in has the rest in
                let with = started().find(|(t, ..)| t == brief);
                let with = with.map_or(&[][..], |(_, _, of)| of);
                let gap = (*at, *brief);
                asked.extend(outside::of(&self.designated, gap, with, &briefs));
            }
            if event == "light-back" {
                queued.push(*at);
            } else if event == "done" {
                let till = match b["repair"].as_str() {
                    Some(repair) => self.filed.get(repair).copied(),
                    // a task left open is briefed again for the rest of its work, which waited
                    None => self.closed(v, task).then_some(*brief),
                };
                asked.extend(till.map(|till| (*at, till)));
            }
        }
        for from in queued {
            let Some((brief, _)) = next(from) else {
                continue;
            };
            // a hold that the task's own brief ended left it no turn to wait for
            if briefs.iter().any(|(at, _)| (*at - from).abs() < 1.0) {
                continue;
            }
            let turn = self.full.iter().map(|(a, b)| (a.max(from), b.min(*brief)));
            asked.extend(turn.filter(|(a, b)| a < b));
        }
        let holds_it = |f: &String| f == task || (f.ends_with('.') && task.starts_with(f.as_str()));
        for set in self
            .held
            .iter()
            .filter(|h| h.set && h.of.iter().any(holds_it))
        {
            let lifts = |h: &&Held| !h.set && h.key == set.key && h.at >= set.at;
            let to = self.held.iter().find(lifts).map_or(f64::MAX, |h| h.at);
            let till = next(set.at).map_or(to, |(brief, _)| to.min(*brief));
            asked.push((set.at, till));
        }
        let mut out = Vec::new();
        for (from, to) in asked {
            let within = gaps.iter().map(|(a, b): &Span| (from.max(*a), to.min(*b)));
            out.extend(within.filter(|(a, b)| a < b));
        }
        out
    }
}

#[cfg(test)]
mod tests;
