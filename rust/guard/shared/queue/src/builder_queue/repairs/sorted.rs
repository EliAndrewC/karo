// THE TWO LOGS SORTED FOR THE OPEN ENTRIES: the lane's lines by their batch and by the repair their ejection filed, the pool's done and moot
// lines by the repair they answer, the commit they name and the task they hand in. An entry then asks for its own lines, and goes through no
// log. Each is kept in the lane's runner and added to as the logs grow ([`Grown`]), since a hand-in writes a line to both at the very pick that
// takes its place, and each of some 110,000 lines was sorted again for it (S3538).
// PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use karo_lane::lane_log::tail::{grown::Grown, Rows};
use serde_json::Value;

use super::{done_of, key_of};

// Lines by a word of theirs, each by its number in the log, in the log's order.
type By = BTreeMap<String, Vec<usize>>;

// `n` kept in `by` under the text of `word`, where it is one.
fn put(by: &mut By, word: &Value, n: usize) {
    if let Some(w) = word.as_str() {
        by.entry(w.to_owned()).or_default().push(n);
    }
}

// The lines of `rows` that `by` has under `word`.
fn under<'a>(
    rows: &'a [Value],
    by: &'a By,
    word: &str,
) -> impl DoubleEndedIterator<Item = &'a Value> {
    by.get(word).into_iter().flatten().map(|n| &rows[*n])
}

#[derive(Clone, Default)]
struct LaneAt {
    take_mains: Vec<usize>,
    batches: By,
    ejects: By,
}

impl LaneAt {
    fn add(&mut self, n: usize, l: &Value) {
        put(&mut self.batches, &l["batch"], n);
        if l["event"] == "take-main" {
            self.take_mains.push(n);
        } else if l["event"] == "eject" {
            put(&mut self.ejects, &l["repair"], n);
        }
    }
}

// The lane's log sorted.
pub(super) struct Lane {
    rows: Arc<Rows>,
    at: Arc<LaneAt>,
}

impl Lane {
    pub(super) fn of(rows: Arc<Rows>) -> Self {
        static AT: Grown<LaneAt> = Grown::new();
        let at = AT.of(&rows, LaneAt::add);
        Self { rows, at }
    }

    // Every line, in the log's order.
    pub(super) fn lines(&self) -> &[Value] {
        &self.rows
    }

    // The `take-main` lines.
    pub(super) fn take_mains(&self) -> Vec<&Value> {
        self.at.take_mains.iter().map(|n| &self.rows[*n]).collect()
    }

    // The lines of the batch `batch`.
    pub(super) fn batch(&self, batch: &str) -> impl DoubleEndedIterator<Item = &Value> {
        under(&self.rows, &self.at.batches, batch)
    }

    // The `eject` lines that name the repair `id`.
    pub(super) fn ejects(&self, id: &str) -> Vec<&Value> {
        under(&self.rows, &self.at.ejects, id).collect()
    }
}

#[derive(Clone, Default)]
struct PoolAt {
    answers: By,
    // The first line naming each commit.
    first: HashMap<String, usize>,
    // The hand-ins' lines by each task they hand in, under its feature's key.
    handed_in: HashMap<(String, String), Vec<usize>>,
}

impl PoolAt {
    // A `moot` line answers its entry as a done line's `repair_of` does, every kind alike.
    fn add(&mut self, n: usize, l: &Value) {
        if l["event"] != "done" && l["event"] != karo_lane::lane_log::MOOT {
            return;
        }
        put(&mut self.answers, &l["repair_of"], n);
        if let Some(c) = l["commit"].as_str() {
            self.first.entry(c.to_owned()).or_insert(n);
        }
        let named = (l["handed_in"] == true).then(|| done_of(l)).flatten();
        for (feature, task) in named
            .into_iter()
            .flat_map(|(f, ts)| ts.into_iter().map(move |t| (f, t)))
        {
            let of = self.handed_in.entry((key_of(feature), task));
            of.or_default().push(n);
        }
    }
}

// The pool's done and moot lines sorted.
pub(super) struct Pool {
    rows: Arc<Rows>,
    at: Arc<PoolAt>,
}

impl Pool {
    pub(super) fn of(rows: Arc<Rows>) -> Self {
        static AT: Grown<PoolAt> = Grown::new();
        let at = AT.of(&rows, PoolAt::add);
        Self { rows, at }
    }

    // Whether a line answers the repair `id`.
    pub(super) fn answered(&self, id: &str) -> bool {
        self.at.answers.contains_key(id)
    }

    // The lines that answer the repair `id`.
    pub(super) fn answers(&self, id: &str) -> Vec<&Value> {
        under(&self.rows, &self.at.answers, id).collect()
    }

    // The first line that names the commit `c`.
    pub(super) fn first(&self, c: &str) -> Option<&Value> {
        self.at.first.get(c).map(|n| &self.rows[*n])
    }

    // The hand-ins of `task`, a bare id of the feature keyed `key` or `<feature>:<task>` of another.
    pub(super) fn hand_ins(&self, key: &str, task: &str) -> impl Iterator<Item = &Value> {
        let other = task.split_once(':').filter(|(f, _)| *f != key);
        let (key, task) = other.unwrap_or((key, task));
        let of = self.at.handed_in.get(&(key.to_owned(), task.to_owned()));
        of.into_iter().flatten().map(|n| &self.rows[*n])
    }
}
