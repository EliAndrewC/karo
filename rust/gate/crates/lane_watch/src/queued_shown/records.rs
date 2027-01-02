// What the records say of a task at a moment of a stretch: under way or done, able to start, or kept from it and by what. Read from the
// pool's log, the moves of builders that stopped too early, the holds and `staging`'s history, and never from the code that makes the
// line's count, whose fault would else call itself good.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use karo_lane::pool_hold::{self, Held};
use karo_queue::builder_queue::policy::early;
use karo_records::features::{gm_word, lookup, task_view, waits};
use serde_json::Value;

use crate::passed_over::past::{name, name_of, Past};
use crate::passed_over::starts::named;

// What keeps a counted task from starting, or why it should not be counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    OutOfDate,
    // its builder stopped before building, for a date, data or a number of runs
    HeldOff,
    // the time its own line gives
    Date,
    Hold,
    Pause,
    // a wait its line gives in words alone, or a task the log does not name
    Unknown,
}

impl Cause {
    pub const ALL: [Self; 6] = [
        Self::OutOfDate,
        Self::HeldOff,
        Self::Date,
        Self::Hold,
        Self::Pause,
        Self::Unknown,
    ];

    pub fn said(self) -> &'static str {
        match self {
            Self::OutOfDate => "the line was out of date: started, handed in or closed already",
            Self::HeldOff => {
                "held off by its stopped builder, for a date, data, a number of runs or a word"
            }
            Self::Date => "the time its own line gives",
            Self::Hold => {
                "a hold, a ruling, a question for the GM, a parked stage or an overhaul's trials"
            }
            Self::Pause => "the pool's pause alone",
            Self::Unknown => "not known whether it could start",
        }
    }
}

// How a task stood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stood {
    // free to start but for a place or its files; or, `behind`, once a task under way or itself free is done
    Can { behind: bool },
    Cannot(Cause, String),
}

// A task's start held off by its builder's report.
struct Move {
    at: f64,
    // the time it ends at; none where it waits for tasks alone, or for a word
    until: Option<f64>,
    after: Vec<String>,
    why: String,
}

// What a task's line waits for.
#[derive(Clone, Default)]
struct Waits {
    until: Option<f64>,
    on: Vec<String>,
    words: bool,
    // whether it waits a day more once those of its own feature it names have landed
    day: bool,
}

pub struct Records {
    pub past: Past,
    // the tasks open now, gathered again only once the history moved on: each task of each moment asks them
    open: BTreeSet<String>,
    // the pool's rows still to come, and where those before left things
    pool: std::vec::IntoIter<(f64, Value)>,
    next: Option<(f64, Value)>,
    trees: BTreeMap<String, Vec<String>>,
    // the tasks handed in, each with when
    handed: BTreeMap<String, f64>,
    // what `make designate` named since it last began: tasks, and features whole
    pub designated: BTreeSet<String>,
    moves: BTreeMap<String, Vec<Move>>,
    briefs: BTreeMap<String, Vec<f64>>,
    // when each task's holds were lifted; when they began (`hold-set`) is not read here
    lifted: BTreeMap<String, Vec<f64>>,
    holds: Vec<Held>,
    read: RefCell<BTreeMap<String, Waits>>,
}

// The rows of the JSON lines `text` that hold one of `events`, each with its time.
fn lines(text: &str, events: &[&str]) -> Vec<(f64, Value)> {
    let wanted = |l: &&str| events.iter().any(|e| l.contains(&format!("\":\"{e}\"")));
    let rows = text.lines().filter(wanted);
    let rows = rows.filter_map(|l| serde_json::from_str::<Value>(l).ok());
    // the word may stand in another field of a row of another kind
    let is = |v: &Value| {
        ["event", "move"]
            .iter()
            .any(|k| v[*k].as_str().is_some_and(|e| events.contains(&e)))
    };
    let rows = rows.filter(is);
    rows.map(|v| {
        (
            karo_os::iso::epoch(v["utc"].as_str().unwrap_or_default()),
            v,
        )
    })
    .collect()
}

fn words(v: &Value) -> Vec<String> {
    let all = v.as_array().into_iter().flatten();
    all.filter_map(|n| n.as_str().map(str::to_owned)).collect()
}

// The name `written` as the rest here writes one: `502 T08` is `502 T8`.
fn same(written: &str) -> String {
    written
        .split_once(' ')
        .map_or_else(|| written.to_owned(), |(key, id)| name(key, id))
}

fn owned(past: &Past) -> BTreeSet<String> {
    past.open().into_iter().map(str::to_owned).collect()
}

impl Records {
    // From the texts of the pool's log and of the lane's, `holds` as they stand now.
    pub fn new(past: Past, pool: &str, lane: &str, holds: Vec<Held>) -> Self {
        let rows = lines(
            pool,
            &[
                "take",
                "brief",
                "release",
                "hand-release",
                "done",
                "withdrawn",
                "designated",
                "hold-lifted",
            ],
        );
        let mut moves: BTreeMap<String, Vec<Move>> = BTreeMap::new();
        for (at, v) in lines(lane, &[early::EARLY]) {
            let text = |k: &str| v[k].as_str().unwrap_or_default();
            let after: Vec<String> = text("after")
                .split(early::AND)
                .filter(|t| !t.is_empty())
                .map(same)
                .collect();
            let until = karo_os::iso::parse(text("until"));
            let word = gm_word::said(text("why"));
            let bound = (after.is_empty() && !word).then_some(at + early::EARLY_S);
            moves.entry(same(text("task"))).or_default().push(Move {
                at,
                until: until.or(bound),
                after,
                why: text("why").to_owned(),
            });
        }
        let mut briefs: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        let mut lifted: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for (at, v) in &rows {
            let (to, names) = match v["event"].as_str() {
                Some("brief") => (&mut briefs, named(v["detail"].as_str().unwrap_or_default())),
                Some("hold-lifted") => (&mut lifted, words(&v["names"])),
                _ => continue,
            };
            for n in names {
                to.entry(same(&n)).or_default().push(*at);
            }
        }
        let mut pool = rows.into_iter();
        Self {
            open: owned(&past),
            past,
            next: pool.next(),
            pool,
            trees: BTreeMap::new(),
            handed: BTreeMap::new(),
            designated: BTreeSet::new(),
            moves,
            briefs,
            lifted,
            holds,
            read: RefCell::default(),
        }
    }

    // Every moment at which something a task is judged by may change.
    pub fn times(&self) -> Vec<f64> {
        let moved = self.moves.values().flatten();
        let mut out: Vec<f64> = moved
            .flat_map(|m| [Some(m.at), m.until])
            .flatten()
            .collect();
        let pool = self.pool.as_slice().iter().chain(&self.next);
        out.extend(pool.map(|(at, _)| at));
        out.extend(self.past.times());
        out
    }

    // How many builders started from `from` to `to`.
    pub fn started(&self, from: f64, to: f64) -> usize {
        let rows = self.pool.as_slice().iter().chain(&self.next);
        let within = rows.filter(|(t, _)| (from..to).contains(t));
        within.filter(|(_, v)| v["event"] == "brief").count()
    }

    // Moved on to `at`.
    pub fn go_to(&mut self, at: f64) {
        let left = self.past.times().len();
        self.past.go_to(at);
        if self.past.times().len() != left {
            self.open = owned(&self.past);
        }
        while let Some((t, v)) = self.next.take_if(|(t, _)| *t <= at) {
            self.next = self.pool.next();
            let word = |k: &str| v[k].as_str().unwrap_or_default();
            let tree = word("tree").to_owned();
            let detail = word("detail");
            match word("event") {
                "take" | "brief" => {
                    let tasks = named(detail);
                    for t in &tasks {
                        self.handed.remove(t);
                    }
                    self.trees.insert(tree, tasks);
                }
                "designated" if word("what") == "ended" => self.designated.clear(),
                "designated" => {
                    let names = detail.split(", ").filter(|n| !n.is_empty());
                    self.designated.extend(names.map(same));
                }
                "hold-lifted" => {}
                event => {
                    self.trees.remove(&tree);
                    if event == "done" || event == "withdrawn" {
                        self.handed
                            .extend(named(detail).into_iter().map(|n| (n, t)));
                    }
                }
            }
        }
    }

    // The designated tasks open now and in no tree.
    pub fn members(&self) -> Vec<String> {
        let named = |n: &&String| {
            let key = n.split(' ').next().unwrap_or_default();
            self.designated.contains(*n) || self.designated.contains(key)
        };
        let all = self.open.iter().filter(|n| named(n) && !self.going(n));
        all.cloned().collect()
    }

    // Whether a tree holds `task`, or it is handed in.
    fn going(&self, task: &str) -> bool {
        self.handed.contains_key(task) || self.trees.values().flatten().any(|t| t == task)
    }

    // Whether a hold that stands now stood on `task` at `at`, or one lifted later may have.
    pub fn maybe_held(&self, task: &str, at: f64) -> bool {
        self.held(task, at)
            || self
                .lifted
                .get(task)
                .is_some_and(|l| l.iter().any(|t| *t > at))
    }

    pub fn held(&self, task: &str, at: f64) -> bool {
        pool_hold::holding(&self.holds, task).is_some_and(|h| karo_os::iso::epoch(&h.utc) <= at)
    }

    // The move that holds `task` off at `at`. One whose task is briefed before its end with no lift in between held nothing: the task
    // could start all along.
    fn held_off(&self, task: &str, at: f64) -> Option<&Move> {
        let all = self.moves.get(task)?;
        let i = all.iter().rposition(|m| m.at <= at)?;
        let m = &all[i];
        let end = all.get(i + 1).map_or(f64::INFINITY, |n| n.at);
        let end = m.until.map_or(end, |u| end.min(u));
        let started = |t: &f64| *t > m.at && *t < end;
        let briefs = self.briefs.get(task).into_iter().flatten();
        // with a wait on tasks a brief may follow their landing, so only one before `at` ends it
        let by = if m.after.is_empty() { end } else { at };
        let open = m.until.is_none_or(|u| at < u) || !m.after.is_empty();
        (open && !briefs.filter(|t| **t <= by).any(started)).then_some(m)
    }

    // What the line of `task` waits for.
    fn waits(&self, task: &str) -> Waits {
        let line = self.past.lines.get(task).map_or("", String::as_str);
        let title = line.lines().next().unwrap_or_default();
        if let Some(known) = self.read.borrow().get(title) {
            return known.clone();
        }
        let key = task.split(' ').next().unwrap_or_default();
        let mut out = Waits::default();
        #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
        let until = waits::until(title).map(|t| t as f64);
        out.until = until;
        let (mut on, words) = (Vec::new(), title.contains("(waits: "));
        for word in task_view::waits_outside(title) {
            on.push(if lookup::is_feature_id(word) {
                word.to_owned()
            } else {
                name_of(word)
            });
        }
        if let Some((day, names)) = waits::landing(title) {
            out.day = day;
            let own = self.past.lines.keys().filter_map(|n| n.split_once(' '));
            let own = own.filter(|(k, id)| *k == key && names(id));
            on.extend(own.map(|(k, id)| format!("{k} {id}")));
        } else {
            out.words = words && until.is_none();
        }
        out.on = on;
        self.read.borrow_mut().insert(title.to_owned(), out.clone());
        out
    }

    // How the counted task `task` stood at `at`, with `held` those the log says a hold stood on.
    // `counted` are those the line counts, where a record tells.
    pub fn stood(&self, task: &str, at: f64, held: &[String], counted: Option<&[String]>) -> Stood {
        let task = same(task);
        if self.going(&task) || !self.open.contains(&task) {
            let why = Cause::OutOfDate.said().to_owned();
            return Stood::Cannot(Cause::OutOfDate, why);
        }
        self.free(&task, at, (held, counted), &mut BTreeSet::new())
    }

    // Why a task that waits a day after the landing of `on` cannot start at `at`; empty where no log tells when one landed, none once it can.
    pub(super) fn day_after(&self, on: &[String], at: f64) -> Option<String> {
        if let Some(w) = on.iter().find(|w| self.open.contains(*w)) {
            return Some(format!("its line waits until a day after {w} lands"));
        }
        let times: Option<Vec<f64>> = on.iter().map(|w| self.handed.get(w).copied()).collect();
        let Some(last) = times.and_then(|t| t.into_iter().reduce(f64::max)) else {
            return Some(String::new());
        };
        let end = last + 86_400.0;
        (at < end).then(|| {
            format!(
                "its line waits a day, until {}",
                crate::passed_over::utc(end)
            )
        })
    }

    // Whether the open task `task` in no tree can start at `at`; `seen` are those asked on the way here.
    fn free(
        &self,
        task: &str,
        at: f64,
        (held, counted): (&[String], Option<&[String]>),
        seen: &mut BTreeSet<String>,
    ) -> Stood {
        seen.insert(task.to_owned());
        if self.held(task, at) || held.iter().any(|h| same(h) == task) {
            return Stood::Cannot(Cause::Hold, Cause::Hold.said().to_owned());
        }
        let line = self.waits(task);
        let mut on = line.on.clone();
        if let Some(m) = self.held_off(task, at) {
            if m.after.is_empty() || m.until.is_some_and(|u| at < u) {
                let end = m
                    .until
                    .map_or_else(|| "the GM's word".to_owned(), crate::passed_over::utc);
                return Stood::Cannot(Cause::HeldOff, format!("held off until {end} ({})", m.why));
            }
            on.extend(m.after.clone());
        }
        if let Some(t) = line.until.filter(|t| at < *t) {
            let till = crate::passed_over::utc(t);
            return Stood::Cannot(Cause::Date, format!("its line waits until {till}"));
        }
        let (mut behind, mut unknown) = (false, None);
        if line.day {
            match self.day_after(&line.on, at) {
                Some(why) if why.is_empty() => {
                    unknown = Some("its line waits a day after a landing no log tells".to_owned());
                }
                Some(why) => return Stood::Cannot(Cause::Date, why),
                None => {}
            }
        }
        for w in on {
            if let Some(key) = w.strip_prefix('F') {
                if self.open.iter().any(|o| o.split(' ').next() == Some(key)) {
                    unknown = Some(format!("it waits on the whole of {w}"));
                }
                continue;
            }
            if !self.open.contains(&w) {
                continue;
            }
            behind = true;
            // a stopped builder's tree may wait for a date too
            let waits = self.going(&w) && self.held_off(&w, at).is_none();
            if waits || seen.contains(&w) {
                continue;
            }
            match self.free(&w, at, (held, counted), seen) {
                // what the line leaves out is held by something these records do not hold
                Stood::Can { .. } if counted.is_some_and(|c| !c.iter().any(|t| same(t) == w)) => {
                    unknown = Some(format!("behind {w}, which the line does not count"));
                }
                Stood::Can { .. } => {}
                Stood::Cannot(Cause::Unknown, why) => unknown = Some(format!("behind {w}: {why}")),
                Stood::Cannot(c, why) => return Stood::Cannot(c, format!("behind {w}: {why}")),
            }
        }
        if line.words {
            unknown = Some("its line gives its wait in words alone".to_owned());
        }
        unknown.map_or(Stood::Can { behind }, |why| {
            Stood::Cannot(Cause::Unknown, why)
        })
    }
}
