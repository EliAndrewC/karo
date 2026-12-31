// WHERE THE BUILDERS' TIME WENT (S3347; the GM, 2026-12-31: "are we losing builder minutes to things that could be easily sped up? ... because it
// doesn't actually show up in our numbers for individual tasks?"): the builder count in force at each moment, times the time, is the whole; a
// builder at work or a place that stood empty is each part of it.
//
// AT WORK is by the builders' own transcripts (`karo_lane_facts::at_work`), the clocks that the page tells its tasks by; whose a builder was, and
// what came of it, by the pool's log. Where more builders ran than there were places, the latest started are past the count and in no part
// of it, and so is each repair that the runner starts beside the count.
//
// EMPTY is told by the line that the lane's runner last wrote of its empty places (`run-places`, `lane_dispatch`'s `run/empty.rs`), but for a
// place whose next builder came within [`SOON_S`]. A line that tells how many tasks were held by each cause fills as many places by it: with one
// task that overlaps and three places empty, one stood empty for the overlap. A longer time after a line that says no place is empty, or that one
// was just freed, has no cause: a runner that stopped writes nothing, and its hours are never told as the change between two tasks. A line of before S3347 counts the overlaps alone.
//
// A TREE KEPT FOR A STOPPED TASK is no empty place, since its place goes to another builder: told apart.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_lane::lane_log::lines_with;
use karo_lane_facts::at_work::{self, Stay};
use karo_text::names::POOL_LOG;
use serde_json::Value;

use super::super::super::super::events::{fixed, ts};
use super::super::super::super::shared::iso_of;
use super::super::{id_key, number};
use super::told::{bullet, several};
use super::{called, head, line, whole_number};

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

// How the account opens, and what it says of itself.
pub const HEAD: &str = "Where the builders' time went, in minutes of one builder's place:";
const GAIN: &str =
    "* An empty place is no loss by itself: work started only to fill one gains nothing\n";

// What came of a builder's work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Came {
    Finished,
    HandedIn,
    Unfinished,
    Repair,
    Withdrawn,
}

impl Came {
    fn said(self) -> &'static str {
        match self {
            Self::Finished => "on the tasks finished in this time, those of the next table",
            Self::HandedIn => "on tasks handed in that were not on `develop` yet by the end of it",
            Self::Unfinished => "on tasks not finished by the end of it",
            Self::Repair => "on repairs of work that failed a check after its hand-in",
            Self::Withdrawn => {
                "on tasks given up, as their work was found done already or not needed"
            }
        }
    }
}

// Why a place stood empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Why {
    Between,
    Nothing,
    Waits,
    Overlaps,
    Memory,
    Paused,
    Gm,
    Held,
    Refused,
    Untold,
    Silent,
    Other,
}

impl Why {
    fn said(self) -> &'static str {
        match self {
            Self::Between => "between two tasks, the next builder started within 2 min",
            Self::Nothing => "no task was left to start",
            Self::Waits => "a task was left, but it waits for another task to be done",
            Self::Overlaps => "a task was left, but it changes files of a task at work",
            Self::Memory => "the machine had no memory free for one more builder",
            Self::Paused => "the builders were paused",
            Self::Gm => "a task was left, but it waits for the GM's word",
            Self::Held => "a task was left, but it is held back until a set time, by a note or for its size",
            Self::Refused => "a task was left, but its builder could not be started",
            Self::Untold => "no task could start; whether any was left was not logged then",
            Self::Silent => "the log gives no cause: the program that starts the builders had written nothing new",
            Self::Other => "for another reason that the log gives",
        }
    }

    // The same in the table's few words.
    fn brief(self) -> &'static str {
        match self {
            Self::Between => "between two tasks",
            Self::Nothing => "no task left",
            Self::Waits => "tasks waiting for others",
            Self::Overlaps => "tasks changing the same files",
            Self::Memory => "no memory free",
            Self::Paused => "paused",
            Self::Gm => "waiting for the GM",
            Self::Held => "tasks held back",
            Self::Refused => "builder not started",
            Self::Untold => "no task could start, why not logged",
            Self::Silent => "no cause in the log",
            Self::Other => "another reason",
        }
    }
}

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
        let mut out: Vec<_> = (0..overlaps).map(|n| (Why::Overlaps, path(n))).collect();
        for (cause, why) in [
            ("waits", Why::Waits),
            ("gm", Why::Gm),
            ("held", Why::Held),
            ("refused", Why::Refused),
        ] {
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
    on: String,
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

fn at(l: &Value) -> Option<f64> {
    ts(l["utc"].as_str()?).ok()
}

fn text<'a>(l: &'a Value, key: &str) -> &'a str {
    l[key].as_str().unwrap_or_default()
}

// The name of the pool tree that a line of its log is of.
fn tree_of(l: &Value) -> &str {
    text(l, "tree").rsplit('/').next().unwrap_or_default()
}

// Has each builder of `stays` that is still at work `now`, its last word a while ago, at work till then.
fn living(stays: &mut [Stay], pool: &[(f64, Value)], now: f64) {
    for n in 0..stays.len() {
        let (s, later) = (&stays[n], &stays[n + 1..]);
        let over = |(t, l): &(f64, Value)| {
            let ends = ["done", "withdrawn", "builder-ended", "release"];
            *t >= s.from && tree_of(l) == s.tree && ends.contains(&text(l, "event"))
        };
        let next = later.iter().any(|o| o.tree == s.tree);
        if !next && now - s.to < QUIET_S && !pool.iter().any(over) {
            stays[n].to = now;
        }
    }
}

// The builders of `stays`, each with its task by the pool's log `pool`; `done` the tasks finished in the window that ends at `hi`.
fn works(stays: &[Stay], pool: &[(f64, Value)], done: &Ids, hi: f64) -> Vec<Work> {
    let ended = |event: &str, detail: &str, from: f64| {
        pool.iter().any(|(t, l)| {
            *t >= from && *t <= hi && l["event"] == event && text(l, "detail") == detail
        })
    };
    let mut till: HashMap<&str, f64> = HashMap::new();
    let mut out = Vec::new();
    for s in stays {
        let own = |(_, l): &&(f64, Value)| tree_of(l) == s.tree;
        let till = till.entry(&s.tree).or_insert(f64::NEG_INFINITY);
        let (from, to) = (s.from.max(*till), s.to);
        *till = till.max(to);
        if to <= from {
            continue;
        }
        // its brief is written before it is started
        let brief = pool.iter().filter(own);
        let brief = brief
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
fn kept(
    stays: &[Stay],
    pool: &[(f64, Value)],
    lane: &[(f64, Value)],
    (lo, hi): (f64, f64),
) -> Vec<Kept> {
    let mut out: Vec<Kept> = Vec::new();
    for (n, s) in stays.iter().enumerate().filter(|(_, s)| !s.light()) {
        let own = |(_, l): &&(f64, Value)| tree_of(l) == s.tree;
        // its tree's release, which its hand-in makes a moment before its last word
        let mut after = pool.iter().filter(own).filter(|(t, _)| *t >= s.from);
        let next = stays[n + 1..].iter().find(|o| o.tree == s.tree);
        let freed = after.find(|(_, l)| l["event"] == "release");
        let end = freed.map_or(hi, |f| f.0).min(next.map_or(hi, |o| o.from));
        let secs = end.min(hi) - s.to.max(lo);
        if secs <= SOON_S {
            continue;
        }
        let before = pool.iter().filter(own).filter(|(t, _)| *t <= s.from);
        let brief = before.filter(|(_, l)| l["event"] == "brief").last();
        let detail = brief.map_or("", |b| text(&b.1, "detail"));
        let said = lane.iter().filter(|(t, l)| {
            l["move"] == "run-early" && text(l, "task") == detail && *t >= s.from && *t <= end
        });
        let said = said.last().map_or(&Value::Null, |l| &l.1);
        let on = match (text(said, "after"), text(said, "until"), text(said, "why")) {
            ("", "", "") => "the log does not say what it waits for".to_owned(),
            ("", "", why) => format!("its builder said: {}", why.replace('`', "")),
            ("", until, _) => format!("it waits until {until}"),
            (after, _, _) => format!("it waits for {}", called(after)),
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
) -> Option<Account> {
    let (lo, hi) = (span.0, span.1.min(now));
    let read = |file: &Path, tokens: &[&str]| -> Vec<(f64, Value)> {
        let lines = lines_with(file, tokens).into_iter();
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
        let read = at_work::read(common, folder);
        since = since.min(read.since);
        stays.extend(read.stays);
    }
    stays.retain(|s: &Stay| s.to > back && s.from < hi);
    stays.sort_by(|a, b| a.from.total_cmp(&b.from));
    living(&mut stays, &pool, now);
    let done: Ids = done
        .iter()
        .flat_map(|(f, id)| ids(&format!("{f} {id}")))
        .collect();
    let works = works(&stays, &pool, &done, hi);

    // the window cut at each moment that something changes, and where each row of the table begins
    let row = if hi - lo > BY_DAY_S { 86_400.0 } else { 3600.0 };
    let mut cuts: Vec<f64> = works.iter().flat_map(|w| [w.from, w.to]).collect();
    cuts.extend(counts.iter().map(|c| c.0).chain(said.iter().map(|s| s.at)));
    let mut rows = vec![(lo / row).floor() * row];
    while let Some(next) = rows.last().map(|r| r + row).filter(|r| *r < hi) {
        rows.push(next);
    }
    cuts.extend(&rows);
    let nth = |at: f64| rows.partition_point(|r| *r <= at) - 1;
    cuts.retain(|t| *t > lo && *t < hi);
    cuts.extend([lo, hi]);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();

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
    a.spent = works.iter().map(|w| w.tasks.clone()).zip(spent).collect();
    let long = gaps(&steps, hi);
    let long: Vec<(f64, f64)> = long.into_iter().filter(|g| g.1 - g.0 > SOON_S).collect();
    for (cut, (from, empty)) in cuts.windows(2).zip(&steps) {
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
    Some(a)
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

    // The account in one line, for the screen.
    pub fn line(&self) -> String {
        let causes = self.causes();
        let most = causes.first().map_or_else(String::new, |(why, s)| {
            format!(" (most of it, {}: {})", minutes(s.secs), why.brief())
        });
        let empty = self.stood_empty();
        let unknown = causes
            .iter()
            .filter(|c| [Why::Untold, Why::Silent, Why::Other].contains(&c.0));
        let unknown = added(unknown.map(|c| &c.1.secs));
        format!(
            "Of the builders' {}, {} went on work and in {} a place stood empty{most}; empty for a cause not known: {}%.",
            minutes(self.whole),
            minutes(self.at_work()),
            minutes(empty),
            fixed(100.0 * unknown / f64::max(empty, 1.0), 0)
        )
    }

    // The account as the page tells it; `told` the tasks that the page tells of, and all their time by the page.
    pub fn told(&self, told: Option<(&Ids, f64)>) -> String {
        let mut out = format!("{HEAD}\n\n");
        let places = match self.places {
            (least, most) if least == most => several(most, "place"),
            (least, most) => format!("{least} to {most} places"),
        };
        let long = self.span.1 - self.span.0;
        let whole = format!(
            "**{} in all**: {places} for builders, over {}",
            minutes(self.whole),
            minutes(long)
        );
        bullet(&mut out, 0, &whole);
        let work = format!("**{} at work**:", minutes(self.at_work()));
        bullet(&mut out, 0, &work);
        for (came, secs) in &self.work {
            bullet(&mut out, 1, &format!("{} {}", minutes(*secs), came.said()));
        }
        let empty = format!(
            "**{} with a place empty** (in brackets, the longest time without a break):",
            minutes(self.stood_empty())
        );
        bullet(&mut out, 0, &empty);
        for (why, s) in self.causes() {
            let long = minutes(s.longest);
            bullet(
                &mut out,
                1,
                &format!("{} {} ({long})", minutes(s.secs), why.said()),
            );
            if why == Why::Overlaps {
                self.files(&mut out);
            }
        }
        let parts = self.at_work() + self.stood_empty();
        bullet(
            &mut out,
            0,
            &if (parts - self.whole).abs() <= OFF * self.whole {
                "The parts add up to the whole".to_owned()
            } else {
                format!(
                    "The parts come to {}, which is not the whole",
                    minutes(parts)
                )
            },
        );
        out.push_str(GAIN);
        self.beside(&mut out, told);
        self.stopped(&mut out);
        self.table(&mut out);
        out
    }

    // The files that a task at work had and the tasks left needed, the longest first.
    fn files(&self, out: &mut String) {
        let mut files: Vec<(&String, &f64)> = self.files.iter().collect();
        files.sort_by(|a, b| b.1.total_cmp(a.1));
        for (path, secs) in files.iter().take(NAMED) {
            bullet(out, 2, &format!("{} by `{path}`", minutes(**secs)));
        }
        let rest = added(files.iter().skip(NAMED).map(|f| f.1));
        if rest > 0.0 {
            let n = several(files.len() - NAMED, "other path");
            bullet(out, 2, &format!("{} by {n}", minutes(rest)));
        }
    }

    // What is in no part of the whole, and how the tasks' own times on the page stand to it.
    fn beside(&self, out: &mut String, told: Option<(&Ids, f64)>) {
        let (past, repairs) = self.past;
        if past > 0.0 {
            let said = format!(
                "Not counted above: {} of builders started beyond the places, {} of it on repairs",
                minutes(past),
                minutes(repairs)
            );
            bullet(out, 0, &said);
        }
        if self.light > 0.0 {
            let said = format!(
                "Not counted above: {} of builders of documents alone, which take no place",
                minutes(self.light)
            );
            bullet(out, 0, &said);
        }
        if let Some((tasks, page)) = told {
            let mut sum = [0.0; 4];
            for (own, spent) in &self.spent {
                if !own.is_disjoint(tasks) {
                    for (sum, s) in sum.iter_mut().zip(spent) {
                        *sum += s;
                    }
                }
            }
            let [at, past, light, before] = sum;
            let mut said = format!(
                "The tasks of the next table took {} in all: {} is counted above",
                minutes(page),
                minutes(at)
            );
            let each = [
                (past, "beyond the places"),
                (light, "of documents alone"),
                (before, "before this time began, so cut off here"),
                (page - added(sum.iter()), "of which no builder is found"),
            ];
            for (secs, what) in each {
                if secs.abs() > OFF * page {
                    let _ = write!(said, ", {} {what}", minutes(secs));
                }
            }
            bullet(out, 0, &said);
        }
        if let Some(since) = self.missing {
            let said = format!(
                "Builders from before {} are missing: what they wrote is deleted by now",
                iso_of(since)
            );
            bullet(out, 0, &said);
        }
    }

    // The trees that a stopped task kept.
    fn stopped(&self, out: &mut String) {
        if self.kept.is_empty() {
            return;
        }
        let secs = added(self.kept.iter().map(|k| &k.secs));
        let said = format!(
            "Stopped tasks kept their working folders for {}: no place stood empty for it, another task took it",
            minutes(secs)
        );
        bullet(out, 0, &said);
        for k in self.kept.iter().take(NAMED) {
            bullet(out, 1, &format!("{} {}: {}", minutes(k.secs), k.task, k.on));
        }
        let rest = added(self.kept.iter().skip(NAMED).map(|k| &k.secs));
        if rest > 0.0 {
            let n = self.kept.len() - NAMED;
            bullet(out, 1, &format!("{} by {n} more", minutes(rest)));
        }
    }

    // A row an hour, or a day.
    fn table(&self, out: &mut String) {
        out.push('\n');
        let by = if self.span.1 - self.span.0 > BY_DAY_S {
            "from, by the day"
        } else {
            "from, by the hour"
        };
        head(out, &[by, "in all", "at work", "empty", "why, mostly"]);
        for h in &self.hours {
            let empty = added(h.empty.values());
            let most = h.empty.iter().max_by(|a, b| a.1.total_cmp(b.1));
            let most = most.filter(|_| empty > 0.0).map_or("-", |m| m.0.brief());
            let cells = [minutes(h.whole), minutes(h.work), minutes(empty)];
            let cells = [vec![iso_of(h.at)], cells.to_vec(), vec![most.to_owned()]].concat();
            line(out, &cells);
        }
    }
}

#[cfg(test)]
mod tests;
