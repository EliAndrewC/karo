// The old lines of settled tasks, repairs, batches and holds, which a kept log leaves out ([`super`], S3569). An age alone does not tell
// that a line may go, since a reader asks the last one of each task or repair whatever its age: a line goes where a later line of the same
// log closes what it speaks of, and only past the log's cut ([`super::cut`], [`super::pool_cut`]). What closes it:
// - a run-list task's or repair's starts, ends, refusals and restart reviews, and what was said of them: its last move is an end that owes
//   nothing, or one that owes something though its work was handed in since its last start (S3583: what it owed was said to the session).
//   That end stays, since the daily review counts the tasks finished over days of its own setting (`days`, 14). One held off
//   ([`HELD_OFF`]) keeps its lines, since those are read beside them. A review goes with the starts it speaks of: a CONTINUE left
//   without the start that carried it out would read as one still to be carried out.
// - a repair's `owed` line: a later one of it, neither put off nor waiting for a start. A fix-up said unbuilt stays.
// - a batch's other `owed` lines: the batch ended, and nothing of the cut's days names it.
// - a tree's `take`, `release` and `brief` lines: the tree was taken again. A hold briefed for a repair or as a build half stays whole up to
//   the next hold's brief, as the hand-ins' kinds and a repair's last sign are read line by line; so does a brief of a task held off.
//   The end of a hold's builder and its release by hand go with it (S3580).
// - a line of a kind whose last one alone is asked for ([`LAST_ALONE`]): a later one of its kind (S3580).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

// The move that holds a task off, often for longer than the cut.
const HELD_OFF: &str = "run-early";
// The moves of a run-list builder that go with its task.
const OF_TASKS: [&str; 7] = [
    "run-dispatch",
    "run-ended",
    "run-refused",
    "restart-review",
    "restart-verdict",
    "restart-override",
    "restart-brief",
];
// What the pool's line of a hand-in holds.
const HAND_IN: &str = "\"done\"";
// The pool's events that start a hold, and with them those that go with one.
const HOLDS: [&str; 3] = ["take", "make", "adopt"];
const OF_HOLDS: [&str; 7] = [
    "take",
    "make",
    "adopt",
    "release",
    "brief",
    "builder-ended",
    "hand-release",
];
// The lane's events and moves of which a runner asks for the last alone: a promotion, and why builders' places stand empty.
const LAST_ALONE: [&str; 2] = ["promoted", "run-places"];
// What the lines asked of hold: the pool's that take a tree, and the lane's that name a task, a repair or a batch.
const TAKINGS: [&str; 3] = ["\"take\"", "\"make\"", "\"adopt\""];
const NAMED: [&str; 4] = ["\"move\"", "\"owed\"", "\"batch\"", "\"promoted\""];
// The pool's events that nothing of a runner reads, whatever their age.
// The reports that count them (`tier_counts`, `memheld`) read the
// file in processes of their own.
const UNREAD: [&str; 7] = [
    "lane",
    "prewarm",
    "prewarm-idle",
    "count-refused",
    "hand-in-conflict",
    "priority",
    "memory-refused",
];

fn text<'a>(v: &'a Value, field: &str) -> &'a str {
    v[field].as_str().unwrap_or_default()
}

// Which of [`LAST_ALONE`] `v` is.
fn last_alone(v: &Value) -> Option<&'static str> {
    let word = match text(v, "event") {
        "move" => text(v, "move"),
        event => event,
    };
    LAST_ALONE.into_iter().find(|k| *k == word)
}

// The batch and the repair that `v` names.
fn repair(v: &Value) -> (String, String) {
    (text(v, "batch").to_owned(), text(v, "repair").to_owned())
}

// What is known of a run-list task's last moves.
struct Moves {
    // Whether they are all closed, and when the last was made.
    closed: bool,
    last: String,
    // Whether that is an end that owes something, whose task's last start is not met yet.
    owes: bool,
}

// What a log's later lines close, gathered from its end back ([`Settled::see`]).
#[derive(Default)]
pub(super) struct Settled {
    // By the run-list task's name.
    tasks: HashMap<String, Moves>,
    // When each of the lane's tasks was last handed in, as its hand-in names it.
    handed: HashMap<String, String>,
    // The tasks a hold was ever put on.
    held_off: HashSet<String>,
    // Whether a builder's start was met: the newest is asked whatever its task.
    started: bool,
    // When each repair was last owed for good, and each batch last named, with whether it ended.
    owed: HashMap<(String, String), String>,
    batches: HashMap<String, (String, bool)>,
    // When each tree was last taken, and the trees whose kept hold is being passed, as the log is read on.
    taken: HashMap<String, String>,
    // When the last line of each of [`LAST_ALONE`] was written.
    alone: HashMap<&'static str, String>,
    kept: HashSet<String>,
}

impl Settled {
    // That of `file`, the lane's log or, where `pool`, the pool's: read from its end back, and the lane's log beside the pool's for the
    // tasks held off.
    pub(super) fn of(file: &Path, pool: bool) -> Self {
        let mut out = Self::default();
        if pool {
            each(file, &TAKINGS, &mut |v| out.see(v));
            let lane = karo_text::names::lane_dir(file.parent().unwrap_or(file));
            let lane = lane.join(karo_text::names::LANE_LOG);
            each(&lane, &[HELD_OFF], &mut |v| out.see(v));
        } else {
            let common = file.parent().and_then(Path::parent).unwrap_or(file);
            let pool = common.join(karo_text::names::POOL_LOG);
            each(&pool, &[HAND_IN], &mut |v| {
                if v["event"] == "done" {
                    let task = text(v, "detail").to_owned();
                    let at = || text(v, "utc").to_owned();
                    out.handed.entry(task).or_insert_with(at);
                }
            });
            each(file, &NAMED, &mut |v| out.see(v));
        }
        out
    }

    // One line, every later one seen before it.
    fn see(&mut self, v: &Value) {
        let (event, utc) = (text(v, "event"), text(v, "utc"));
        if let Some(kind) = last_alone(v) {
            self.alone.entry(kind).or_insert_with(|| utc.to_owned());
        }
        if HOLDS.contains(&event) && v["grown"] != true {
            let tree = text(v, "tree").to_owned();
            self.taken.entry(tree).or_insert_with(|| utc.to_owned());
        }
        if event == "owed" && v["starting"] != true && v["deferred"] != true {
            self.owed.entry(repair(v)).or_insert_with(|| utc.to_owned());
        }
        if let Some(b) = v["batch"].as_str() {
            let ends = event == "landed" || event == "stop" && v["open"] != true;
            let last = self.batches.entry(b.to_owned());
            last.or_insert_with(|| (utc.to_owned(), false)).1 |= ends;
        }
        let (mv, task) = (text(v, "move"), text(v, "task"));
        if mv == HELD_OFF {
            let (key, ids) = task.split_once(' ').unwrap_or_default();
            let names = ids.split(',').map(|id| format!("{key} {id}"));
            self.held_off.extend(names);
        }
        if event != "move" || task.is_empty() {
            return;
        }
        let begins = mv == "run-dispatch";
        let ends = mv == "run-ended";
        let of = self.tasks.entry(task.to_owned()).or_insert_with(|| Moves {
            closed: ends,
            last: utc.to_owned(),
            owes: ends && v["owes"] != false,
        });
        if begins {
            // a repair's builder is named `<holder> (repair <id>)`, its hand-in by the holder
            let holder = task.split(" (repair ").next().unwrap_or(task);
            let handed = self.handed.get(holder).is_some_and(|at| &**at >= utc);
            of.closed &= self.started && (handed || !of.owes);
            of.owes = false;
        }
        self.started |= begins;
    }

    // Whether `v`, a line from before the log's cut `before`, goes. Asked of the log's lines in order.
    pub(super) fn goes(&mut self, v: &Value, before: &str) -> bool {
        let (event, utc) = (text(v, "event"), text(v, "utc"));
        if let Some(kind) = last_alone(v) {
            return self.alone.get(kind).is_some_and(|last| utc < &**last);
        }
        let task = text(v, "task");
        let last = self.tasks.get(task).filter(|of| of.closed && !of.owes);
        let last = last.filter(|_| !self.names_held_off(task));
        match event {
            "move" => last.is_some_and(|of| utc < &*of.last) && OF_TASKS.contains(&text(v, "move")),
            "owed" if !text(v, "repair").is_empty() => {
                let later = self.owed.get(&repair(v)).is_some_and(|last| utc < &**last);
                later && v["why"] != "fixup-unbuilt"
            }
            "owed" if v["batch"].is_string() && v["why"].is_null() => {
                let of = self.batches.get(text(v, "batch"));
                of.is_some_and(|(last, ended)| *ended && &**last < before)
            }
            "owed" => last.is_some() && v["why"] == "run",
            _ if OF_HOLDS.contains(&event) => self.hold_goes(v),
            _ => UNREAD.contains(&event) && v["tier"].is_null(),
        }
    }

    // [`Settled::goes`] of a line of a tree's hold.
    fn hold_goes(&mut self, v: &Value) -> bool {
        let (tree, brief) = (text(v, "tree"), v["event"] == "brief");
        if brief && (!text(v, "repair").is_empty() || v["kind"] == "build-half") {
            self.kept.insert(tree.to_owned());
            return false;
        }
        // the hold after a kept one is kept to its brief, which tells its hand-in from the one before
        let after = if brief {
            self.kept.remove(tree)
        } else {
            self.kept.contains(tree)
        };
        let again = self
            .taken
            .get(tree)
            .is_some_and(|last| text(v, "utc") < last);
        again && !after && !(brief && self.names_held_off(text(v, "detail")))
    }

    // Whether the holder `detail`, `<feature> <task>[,<task>]`, names a task ever held off.
    fn names_held_off(&self, detail: &str) -> bool {
        let (key, ids) = detail.split_once(' ').unwrap_or_default();
        ids.split(',')
            .any(|id| self.held_off.contains(&format!("{key} {id}")))
    }
}

// Each line of `file` that holds one of `words` last first, handed to `see`.
fn each(file: &Path, words: &[&str], see: &mut dyn FnMut(&Value)) {
    let Ok(log) = std::fs::File::open(file) else {
        return;
    };
    let words = super::super::Tokens::of(words);
    let mut look = |line: &[u8]| {
        if words.held(line) {
            let _ = serde_json::from_slice(line).map(|v| see(&v));
        }
        false
    };
    let _ = karo_base::transcript::backward::lines_of(log, 1 << 16, u64::MAX, &mut look);
}

#[cfg(test)]
mod tests;
