// WHERE THE BUILDERS' TIME WENT (S3347; the GM, 2026-12-31: "are we losing builder minutes to things that could be easily sped up? ... because it
// doesn't actually show up in our numbers for individual tasks?"): the builder count in force at each moment, times the time, is the whole; a
// builder at work or a place that stood empty is each part of it.
//
// AT WORK is by the builders' own transcripts (`karo_lane_facts::at_work`), each from its brief on (`brief.rs`, S3376), the clocks that the page tells its
// tasks by, so that what is left between two tasks is the noticing of a free place and the choosing; whose a builder was, and
// what came of it, by the pool's log. Where more builders ran than there were places, the latest started are past the count and in no part
// of it, and so is each repair that the runner starts beside the count.
//
// EMPTY is told by the line that the lane's runner last wrote of its empty places (`run-places`, `lane_dispatch`'s `run/empty.rs`), but for a
// place whose next builder came within [`SOON_S`]. A line that tells how many tasks were held by each cause fills as many places by it: with one
// task that overlaps and three places empty, one stood empty for the overlap. A task offered and not picked comes first, then one whose start was
// refused: with one of these there, no overlap left the place empty. A line of before S3511 counts both as `refused`, and is read as offered. A longer time after a line that says no place is empty, or that one
// was just freed, has no cause: a runner that stopped writes nothing, and its hours are never told as the change between two tasks. A line of before S3347 counts the overlaps alone.
//
// A TREE KEPT FOR A STOPPED TASK is no empty place, since its place goes to another builder: told apart.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use karo_lane::lane_log::lines_with_from;
use karo_lane_facts::at_work::{self, Stay};
use karo_text::names::POOL_LOG;
use serde_json::{json, Value};

use super::super::super::super::events::{fixed, ts};
use super::super::super::super::shared::iso_of;
use super::super::{id_key, number};
use super::brief::{Briefs, LONG_S as BRIEFED_S};
use super::{called, whole_number};

// How soon after a place falls empty its next builder comes, in seconds, for the time to be the change from one task to the next.
// PROCESS: GUESS (278 of the 1516 empty minutes of 2026-12-31T09:00Z to 18:00Z were followed by a start within it)
pub const SOON_S: f64 = 120.0;
// How long a builder whose last word is the newest of its tree may be silent and still be at work, in seconds.
// PROCESS: GUESS (a check waited on is asked again every 170 s; a longer thought is rare)
const QUIET_S: f64 = 600.0;
// The share of the whole that the parts may miss it by before the page says so.
// PROCESS: TASK_USAGE_LOGGED.ttt_nothing_reads_wrong (the coordinating session, 2026-12-31, S3347: "within 1 in 100")
const OFF: f64 = 0.01;
// From how long a window on its table has a row a day, not an hour, in seconds.
// PROCESS: GUESS (48 rows are read at a glance; a week has 168)
const BY_DAY_S: f64 = 48.0 * 3600.0;
// How many files, and how many stopped tasks, are named before the rest are counted.
// PROCESS: GUESS
const NAMED: usize = 8;

// An enum of what `report.jinja` has words for, each with its key there. `KEYS` holds every one, so that the check of the file misses no new one (S3582).
macro_rules! keyed {
    ($name:ident { $($one:ident = $key:literal,)+ }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub enum $name {
            $($one,)+
        }

        impl $name {
            pub const KEYS: &[&str] = &[$($key,)+];

            const fn key(self) -> &'static str {
                match self {
                    $(Self::$one => $key,)+
                }
            }
        }
    };
}

// What came of a builder's work.
keyed! { Came {
    Finished = "finished",
    HandedIn = "handed_in",
    Unfinished = "unfinished",
    Repair = "repair",
    Withdrawn = "withdrawn",
} }

// Why a place stood empty.
keyed! { Why {
    Between = "between",
    Nothing = "nothing",
    Waits = "waits",
    Overlaps = "overlaps",
    Memory = "memory",
    Paused = "paused",
    Gm = "gm",
    Held = "held",
    Refused = "refused",
    Offered = "offered",
    Untold = "untold",
    Silent = "silent",
    Other = "other",
} }

// What a stopped task waits for.
keyed! { On {
    After = "after",
    Until = "until",
    Said = "why",
    Unsaid = "unsaid",
} }

// Where the time of the page's tasks is that the account does not count.
keyed! { Apart {
    Past = "past",
    Light = "light",
    Before = "before",
    NoBuilder = "no_builder",
} }

// Tasks, each by its feature's number and its id as the page's own reading has them.
pub type Ids = BTreeSet<(String, String)>;

// The tasks that `name`, of the pool's log or the usage log, stands for: `494 T1,T2`.
pub fn ids(name: &str) -> Ids {
    let (feature, ids) = name.split_once(' ').unwrap_or_default();
    let ids = ids.split(',').filter(|id| !id.is_empty());
    ids.map(|id| (number(feature).to_owned(), id_key(id)))
        .collect()
}

// A builder at work.
struct Work {
    from: f64,
    to: f64,
    // its tasks, and what came of them
    tasks: Ids,
    came: Came,
    // whether it takes one of the builders' places: no light builder does, nor a repair that the runner starts beside them
    light: bool,
    beside: bool,
}

// A line of the runner's on its empty places.
struct Said {
    at: f64,
    why: String,
    held: Vec<String>,
    left: Option<BTreeMap<String, usize>>,
}

impl Said {
    // Why `empty` places stand so by it, each with the path that keeps it from its task.
    fn whys(&self, empty: usize) -> Vec<(Why, Option<&str>)> {
        let why = self.why.as_str();
        if why.is_empty() || why.starts_with("freed since") {
            // it stood longer than a change of tasks takes, and nothing was written since: the runner may have stopped
            return vec![(Why::Silent, None); empty];
        }
        if !why.starts_with("no task can start") {
            let paused = [
                "the pool is paused",
                "the lane is held",
                "the lane is wound down",
            ];
            let one = if why.starts_with("no room in memory") {
                Why::Memory
            } else if paused.iter().any(|p| why.starts_with(p)) {
                Why::Paused
            } else if why.contains(" started no builder") {
                Why::Refused
            } else {
                Why::Other
            };
            return vec![(one, None); empty];
        }
        let path = |n: usize| {
            let (_, path) = self.held.get(n)?.split_once("'s held tree at ")?;
            Some(path)
        };
        let of = |cause: &str| {
            let left = self.left.as_ref();
            left.map_or(0, |l| l.get(cause).copied().unwrap_or_default())
        };
        let overlaps = of("overlaps").max(self.held.len());
        let told = self
            .left
            .as_ref()
            .is_some_and(|l| l.contains_key("offered"));
        let refused = if told { Why::Refused } else { Why::Offered };
        let mut out = vec![(Why::Offered, None); of("offered")];
        out.extend(vec![(refused, None); of("refused")]);
        out.extend((0..overlaps).map(|n| (Why::Overlaps, path(n))));
        for (cause, why) in [("waits", Why::Waits), ("gm", Why::Gm), ("held", Why::Held)] {
            out.extend(vec![(why, None); of(cause)]);
        }
        let rest = if self.left.is_some() {
            Why::Nothing
        } else {
            Why::Untold
        };
        out.resize(empty.max(out.len()), (rest, None));
        out.truncate(empty);
        out
    }
}

// The seconds of one cause, and its longest stretch.
#[derive(Default, Clone, Copy)]
struct Stood {
    secs: f64,
    longest: f64,
    // the stretch under way: from when, and till when
    run: (f64, f64),
}

impl Stood {
    fn add(&mut self, (from, to): (f64, f64), places: usize) {
        self.secs += (to - from) * whole_number(places);
        if from > self.run.1 {
            self.run.0 = from;
        }
        self.run.1 = to;
        self.longest = self.longest.max(to - self.run.0);
    }
}

// One row of the table.
#[derive(Default, Clone)]
struct Hour {
    at: f64,
    whole: f64,
    work: f64,
    empty: BTreeMap<Why, f64>,
}

// A tree kept for a task whose builder stopped: the task, the seconds, and what it waits for.
struct Kept {
    task: String,
    secs: f64,
    // what it waits for, and the name of that
    on: (On, String),
}

// The time of a window's builders, in seconds of one builder's place.
pub struct Account {
    span: (f64, f64),
    // the fewest and the most places there were, and all of them times the time
    places: (usize, usize),
    whole: f64,
    work: BTreeMap<Came, f64>,
    empty: BTreeMap<Why, Stood>,
    files: BTreeMap<String, f64>,
    // past the count: all, and the repairs of it; and the light builders'
    past: (f64, f64),
    light: f64,
    hours: Vec<Hour>,
    kept: Vec<Kept>,
    // each builder's tasks, and its seconds at a place, past the count, as a light builder and before the window
    spent: Vec<(Ids, [f64; 4])>,
    // from when transcripts stand, where the window opens before
    missing: Option<f64>,
}

// The sum of `each`; that of none is 0, where the library's own is -0.
fn added<'a>(each: impl Iterator<Item = &'a f64>) -> f64 {
    each.fold(0.0, |sum, one| sum + one)
}

fn minutes(secs: f64) -> String {
    format!("{} min", fixed(secs / 60.0, 0))
}

pub fn at(l: &Value) -> Option<f64> {
    ts(l["utc"].as_str()?).ok()
}

pub fn text<'a>(l: &'a Value, key: &str) -> &'a str {
    l[key].as_str().unwrap_or_default()
}

// The name of the pool tree that a line of its log is of.
pub fn tree_of(l: &Value) -> &str {
    text(l, "tree").rsplit('/').next().unwrap_or_default()
}

// The lines of the pool's log by their tree, in the log's order: each builder asks those of its own, and a walk of them all for each was a twentieth
// of a report's instructions (S3586).
type Pool<'a> = HashMap<&'a str, Vec<&'a (f64, Value)>>;

fn by_tree(pool: &[(f64, Value)]) -> Pool<'_> {
    let mut out = Pool::new();
    for line in pool {
        out.entry(tree_of(&line.1)).or_default().push(line);
    }
    out
}

// Those of the tree `tree`.
fn own<'a>(
    pool: &'a Pool,
    tree: &str,
) -> impl DoubleEndedIterator<Item = &'a (f64, Value)> + use<'a> {
    pool.get(tree).into_iter().flatten().copied()
}

// Has each builder of `stays` that is still at work `now`, its last word a while ago, at work till then.
fn living(stays: &mut [Stay], pool: &Pool, now: f64) {
    for n in 0..stays.len() {
        let (s, later) = (&stays[n], &stays[n + 1..]);
        let over = |(t, l): &(f64, Value)| {
            let ends = ["done", "withdrawn", "builder-ended", "release"];
            *t >= s.from && ends.contains(&text(l, "event"))
        };
        let next = later.iter().any(|o| o.tree == s.tree);
        if !next && now - s.to < QUIET_S && !own(pool, &s.tree).any(over) {
            stays[n].to = now;
        }
    }
}

// The builders of `stays`, each with its task by the pool's log `pool`; `done` the tasks finished in the window that ends at `hi`.
fn works(stays: &[Stay], (pool, briefs): (&Pool, &Briefs), done: &Ids, hi: f64) -> Vec<Work> {
    let mut ends: HashMap<(&str, &str), Vec<f64>> = HashMap::new();
    for (t, l) in pool.values().flatten() {
        let end = (text(l, "event"), text(l, "detail"));
        ends.entry(end).or_default().push(*t);
    }
    let ended = |event: &str, detail: &str, from: f64| {
        let times = ends.get(&(event, detail));
        times.into_iter().flatten().any(|t| *t >= from && *t <= hi)
    };
    // when the builder before it in its tree began, and till when any was at work there
    let mut before: HashMap<&str, (f64, f64)> = HashMap::new();
    let mut out = Vec::new();
    for s in stays {
        let none = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        let (last, till) = before.insert(&s.tree, none).unwrap_or(none);
        let brief = briefs.of(&s.tree, s.from, last);
        let (from, to) = (brief.map_or(s.from, |b| b.from).max(till), s.to);
        before.insert(&s.tree, (s.from, till.max(to)));
        if to <= from || from >= hi {
            continue;
        }
        // its brief is written before it is started
        let brief = own(pool, &s.tree)
            .take_while(|(t, _)| *t <= s.from)
            .filter(|(_, l)| l["event"] == "brief")
            .last();
        let brief = brief.map_or(&Value::Null, |b| &b.1);
        let detail = text(brief, "detail");
        let tasks = ids(detail);
        let finished = !tasks.is_disjoint(done);
        let came = if brief["repair"].is_string() {
            Came::Repair
        } else if finished {
            Came::Finished
        } else if ended("withdrawn", detail, s.from) {
            Came::Withdrawn
        } else if ended("done", detail, s.from) {
            Came::HandedIn
        } else {
            Came::Unfinished
        };
        out.push(Work {
            from,
            to,
            tasks,
            came,
            light: s.light(),
            beside: brief["outside"] == true,
        });
    }
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    out
}

// The trees kept for a task whose builder stopped, longest first: each time that a tree stood held with no builder in it after one had worked there.
fn kept(stays: &[Stay], pool: &Pool, lane: &[(f64, Value)], (lo, hi): (f64, f64)) -> Vec<Kept> {
    let mut out: Vec<Kept> = Vec::new();
    for (n, s) in stays.iter().enumerate().filter(|(_, s)| !s.light()) {
        // its tree's release, which its hand-in makes a moment before its last word
        let mut after = own(pool, &s.tree).filter(|(t, _)| *t >= s.from);
        let next = stays[n + 1..].iter().find(|o| o.tree == s.tree);
        let freed = after.find(|(_, l)| l["event"] == "release");
        let end = freed.map_or(hi, |f| f.0).min(next.map_or(hi, |o| o.from));
        let secs = end.min(hi) - s.to.max(lo);
        if secs <= SOON_S {
            continue;
        }
        let before = own(pool, &s.tree).filter(|(t, _)| *t <= s.from);
        let brief = before.filter(|(_, l)| l["event"] == "brief").next_back();
        let detail = brief.map_or("", |b| text(&b.1, "detail"));
        let mut said = lane.iter().filter(|(t, l)| {
            l["move"] == "run-early" && text(l, "task") == detail && *t >= s.from && *t <= end
        });
        let said = said.next_back().map_or(&Value::Null, |l| &l.1);
        let on = match (text(said, "after"), text(said, "until"), text(said, "why")) {
            ("", "", "") => (On::Unsaid, String::new()),
            ("", "", why) => (On::Said, why.replace('`', "")),
            ("", until, _) => (On::Until, until.to_owned()),
            (after, _, _) => (On::After, called(after)),
        };
        out.push(Kept {
            task: called(detail),
            secs,
            on,
        });
    }
    out.sort_by(|a, b| b.secs.total_cmp(&a.secs));
    out
}

// How long each empty place stood so: the time it fell empty and the time it was filled. The place that fell empty last is filled first, so
// that a start soon after an end is the change from one task to the next, and the others stand on. `steps` are the times at which the
// number of them changes, each with the number from then on.
fn gaps(steps: &[(f64, usize)], hi: f64) -> Vec<(f64, f64)> {
    let (mut open, mut out) = (Vec::new(), Vec::new());
    for (at, empty) in steps {
        while open.len() < *empty {
            open.push(*at);
        }
        out.extend(open.drain(*empty..).map(|from| (from, *at)));
    }
    out.extend(open.into_iter().map(|from| (from, hi)));
    out
}

// The time of the builders of the clone of `common` in the window `span`, whose transcripts stand under `projects`; `done` the tasks finished in
// it. None where the logs name no builder count of that time.
pub fn account(
    common: &Path,
    projects: &[PathBuf],
    (span, back, now): ((f64, f64), f64, f64),
    done: &[(String, String)],
    briefs: &Briefs,
) -> Option<Account> {
    let (lo, hi) = (span.0, span.1.min(now));
    let day = iso_of(back);
    let read = |file: &Path, tokens: &[&str]| -> Vec<(f64, Value)> {
        let lines = lines_with_from(file, tokens, day.trim_end_matches('Z')).into_iter();
        lines
            .filter_map(|l| Some((at(&l).filter(|t| *t >= back && *t <= hi)?, l)))
            .collect()
    };
    let events = [
        "\"take\"",
        "\"brief\"",
        "\"done\"",
        "\"withdrawn\"",
        "\"release\"",
        "\"builder-ended\"",
    ];
    let pool = read(&common.join(POOL_LOG), &events);
    let lane = common.join("karo-lane/lane.jsonl");
    let lane = read(&lane, &["\"run-places\"", "\"run-early\""]);
    let places = || lane.iter().filter(|(_, l)| l["move"] == "run-places");
    let mut counts: Vec<(f64, usize)> = pool
        .iter()
        .chain(places())
        .filter_map(|(t, l)| Some((*t, usize::try_from(l["builders"].as_u64()?).ok()?)))
        .collect();
    counts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let first = counts.first()?.1;
    let said: Vec<Said> = places()
        .map(|(t, l)| Said {
            at: *t,
            why: text(l, "why").to_owned(),
            held: serde_json::from_value(l["held"].clone()).unwrap_or_default(),
            left: serde_json::from_value(l["left"].clone()).ok(),
        })
        .collect();
    let (mut stays, mut since) = (Vec::new(), f64::INFINITY);
    for folder in projects {
        let read = at_work::read(common, folder, (back, hi + BRIEFED_S));
        since = since.min(read.since);
        stays.extend(read.stays);
    }
    // one whose first word is past the end may have been briefed before it
    stays.retain(|s: &Stay| s.to > back && s.from < hi + BRIEFED_S);
    stays.sort_by(|a, b| a.from.total_cmp(&b.from));
    let pool = by_tree(&pool);
    living(&mut stays, &pool, now);
    let done: Ids = done
        .iter()
        .flat_map(|(f, id)| ids(&format!("{f} {id}")))
        .collect();
    let works = works(&stays, (&pool, briefs), &done, hi);

    let (cuts, rows) = cut_moments(&works, &counts, &said, (lo, hi));
    let mut a = Account {
        span: (lo, hi),
        places: (usize::MAX, 0),
        whole: 0.0,
        work: BTreeMap::new(),
        empty: BTreeMap::new(),
        files: BTreeMap::new(),
        past: (0.0, 0.0),
        light: 0.0,
        hours: vec![Hour::default(); rows.len()],
        kept: kept(&stays, &pool, &lane, (lo, hi)),
        spent: Vec::new(),
        missing: Some(since).filter(|s| *s > lo && s.is_finite()),
    };
    let (spent, steps) = booked(&mut a, &works, (&cuts, &rows), &counts, first);
    a.spent = works.iter().map(|w| w.tasks.clone()).zip(spent).collect();
    booked_empty(&mut a, (&cuts, &rows), &steps, &said, hi);
    Some(a)
}

// The window `span` cut at each moment that something changes, and where each row of the table begins.
fn cut_moments(
    works: &[Work],
    counts: &[(f64, usize)],
    said: &[Said],
    span: (f64, f64),
) -> (Vec<f64>, Vec<f64>) {
    let (lo, hi) = span;
    let row = if hi - lo > BY_DAY_S { 86_400.0 } else { 3600.0 };
    let mut cuts: Vec<f64> = works.iter().flat_map(|w| [w.from, w.to]).collect();
    cuts.extend(counts.iter().map(|c| c.0).chain(said.iter().map(|s| s.at)));
    let mut rows = vec![(lo / row).floor() * row];
    while let Some(next) = rows.last().map(|r| r + row).filter(|r| *r < hi) {
        rows.push(next);
    }
    cuts.extend(&rows);
    cuts.retain(|t| *t > lo && *t < hi);
    cuts.extend([lo, hi]);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    (cuts, rows)
}

// Each stretch between two cuts booked to what held the builders' places: the seconds of each work, and the places left empty.
fn booked(
    a: &mut Account,
    works: &[Work],
    (cuts, rows): (&[f64], &[f64]),
    counts: &[(f64, usize)],
    first: usize,
) -> (Vec<[f64; 4]>, Vec<(f64, usize)>) {
    let lo = a.span.0;
    let nth = |at: f64| rows.partition_point(|r| *r <= at) - 1;
    let mut spent: Vec<[f64; 4]> = works
        .iter()
        .map(|w| [0.0, 0.0, 0.0, (w.to.min(lo) - w.from).max(0.0)])
        .collect();
    let mut steps: Vec<(f64, usize)> = Vec::new();
    for cut in cuts.windows(2) {
        let (from, to) = (cut[0], cut[1]);
        let secs = to - from;
        let count = counts.iter().rev().find(|c| c.0 <= from);
        let count = count.map_or(first, |c| c.1);
        a.places = (a.places.0.min(count), a.places.1.max(count));
        a.whole += secs * whole_number(count);
        let hour = nth(from);
        a.hours[hour].at = rows[hour].max(lo);
        a.hours[hour].whole += secs * whole_number(count);
        let mut taken = 0;
        for (n, w) in works.iter().enumerate() {
            if w.from > from || w.to <= from {
                continue;
            }
            let kind = if w.light {
                a.light += secs;
                2
            } else if w.beside || taken == count {
                a.past.0 += secs;
                if w.came == Came::Repair {
                    a.past.1 += secs;
                }
                1
            } else {
                taken += 1;
                *a.work.entry(w.came).or_default() += secs;
                a.hours[hour].work += secs;
                0
            };
            spent[n][kind] += secs;
        }
        steps.push((from, count - taken));
    }
    (spent, steps)
}

// The empty places of each stretch booked to why they stood empty.
fn booked_empty(
    a: &mut Account,
    (cuts, rows): (&[f64], &[f64]),
    steps: &[(f64, usize)],
    said: &[Said],
    hi: f64,
) {
    let nth = |at: f64| rows.partition_point(|r| *r <= at) - 1;
    let long = gaps(steps, hi);
    let long: Vec<(f64, f64)> = long.into_iter().filter(|g| g.1 - g.0 > SOON_S).collect();
    for (cut, (from, empty)) in cuts.windows(2).zip(steps) {
        let to = cut[1];
        let standing = long.iter().filter(|g| g.0 <= *from && g.1 > *from).count();
        let line = said.iter().rev().find(|s| s.at <= *from);
        let mut whys = vec![(Why::Between, None); empty - standing];
        whys.extend(line.map_or(vec![(Why::Untold, None); standing], |l| l.whys(standing)));
        let mut each: BTreeMap<Why, usize> = BTreeMap::new();
        for (why, path) in whys {
            *each.entry(why).or_default() += 1;
            if let Some(path) = path {
                *a.files.entry(path.to_owned()).or_default() += to - from;
            }
        }
        for (why, places) in each {
            a.empty.entry(why).or_default().add((*from, to), places);
            *a.hours[nth(*from)].empty.entry(why).or_default() +=
                (to - from) * whole_number(places);
        }
    }
}

impl Account {
    fn at_work(&self) -> f64 {
        added(self.work.values())
    }

    fn stood_empty(&self) -> f64 {
        added(self.empty.values().map(|s| &s.secs))
    }

    // The causes that places stood empty for, the greatest first.
    fn causes(&self) -> Vec<(Why, Stood)> {
        let mut out: Vec<(Why, Stood)> = self.empty.iter().map(|(w, s)| (*w, *s)).collect();
        out.retain(|(_, s)| s.secs > 0.0);
        out.sort_by(|a, b| b.1.secs.total_cmp(&a.1.secs));
        out
    }

    // The account as fields, for `report.jinja`; `told` the tasks that the page tells of, and all their time by the page.
    pub fn told(&self, told: Option<(&Ids, f64)>) -> Value {
        let (causes, empty) = (self.causes(), self.stood_empty());
        let unknown = causes
            .iter()
            .filter(|c| [Why::Untold, Why::Silent, Why::Other].contains(&c.0));
        let unknown = added(unknown.map(|c| &c.1.secs));
        let parts = self.at_work() + empty;
        let long = self.span.1 - self.span.0;
        let some = |secs: f64| (secs > 0.0).then(|| minutes(secs));
        let work = self.work.iter();
        let work = work.map(|(came, secs)| json!({"took": minutes(*secs), "came": came.key()}));
        let causes = causes.iter().map(|(why, s)| {
            json!({"took": minutes(s.secs), "why": why.key(), "longest": minutes(s.longest)})
        });
        let mut files: Vec<(&String, &f64)> = self.files.iter().collect();
        files.sort_by(|a, b| b.1.total_cmp(a.1));
        let named = files.iter().take(NAMED);
        let named = named.map(|(path, secs)| json!({"took": minutes(**secs), "path": path}));
        let kept = self.kept.iter().take(NAMED);
        let kept = kept.map(
            |k| json!({"took": minutes(k.secs), "task": k.task, "on": k.on.0.key(), "what": k.on.1}),
        );
        let rows = self.hours.iter().map(|h| {
            let empty = added(h.empty.values());
            let most = h.empty.iter().max_by(|a, b| a.1.total_cmp(b.1));
            let most = most.filter(|_| empty > 0.0).map(|m| m.0.key());
            json!({"at": iso_of(h.at), "whole": minutes(h.whole), "work": minutes(h.work), "empty": minutes(empty), "why": most})
        });
        let past =
            some(self.past.0).map(|took| json!({"took": took, "repairs": minutes(self.past.1)}));
        let stopped = (!self.kept.is_empty()).then(|| {
            json!({"took": minutes(added(self.kept.iter().map(|k| &k.secs))), "each": kept.collect::<Value>(),
                "more": more(self.kept.iter().map(|k| &k.secs))})
        });
        json!({"whole": minutes(self.whole), "long": minutes(long), "least": self.places.0, "most": self.places.1,
            "at_work": minutes(self.at_work()), "work": work.collect::<Value>(), "empty": minutes(empty), "causes": causes.collect::<Value>(),
            "files": named.collect::<Value>(), "more_files": more(files.iter().map(|f| f.1)),
            "parts": minutes(parts), "adds": (parts - self.whole).abs() <= OFF * self.whole,
            "past": past, "light": some(self.light), "told": told.map(|t| self.of_tasks(t)), "missing": self.missing.map(iso_of), "kept": stopped,
            "days": long > BY_DAY_S, "rows": rows.collect::<Value>(),
            "unknown": fixed(100.0 * unknown / f64::max(empty, 1.0), 0)})
    }

    // How the times of the tasks `tasks` on the page, `page` in all, stand to the account.
    fn of_tasks(&self, (tasks, page): (&Ids, f64)) -> Value {
        let mut sum = [0.0; 4];
        for (own, spent) in &self.spent {
            if !own.is_disjoint(tasks) {
                for (sum, s) in sum.iter_mut().zip(spent) {
                    *sum += s;
                }
            }
        }
        let [at, past, light, before] = sum;
        let none = page - added(sum.iter());
        let each = [
            (Apart::Past, past),
            (Apart::Light, light),
            (Apart::Before, before),
            (Apart::NoBuilder, none),
        ];
        let each = each.iter().filter(|(_, secs)| secs.abs() > OFF * page);
        let each = each.map(|(what, secs)| json!({"what": what.key(), "took": minutes(*secs)}));
        json!({"took": minutes(page), "counted": minutes(at), "apart": each.collect::<Value>()})
    }
}

// What of `each`, the times of a list, stands past the first [`NAMED`]: how many, and their sum; none where there is none.
fn more<'a>(each: impl Iterator<Item = &'a f64> + Clone) -> Option<Value> {
    let n = each.clone().skip(NAMED).count();
    let secs = added(each.skip(NAMED));
    (n > 0).then(|| json!({"n": n, "took": minutes(secs)}))
}

#[cfg(test)]
mod tests;
