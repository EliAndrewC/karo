// ONE RANKING FOR A SWEEP OF STARTS. The lane's runner fills every free tree in one sweep, a pick for each. Each tree it takes changes the
// registry, which the kept ranking's print holds ([`super::kept`]), so without this each pick ranked every open task afresh, seconds each,
// while the other trees stood empty. While a [`Sweep`] stands on a thread, its first ranking is given again to each later pick, less what
// the trees taken since rule out ([`less`]). The walk still asks the handout of each pick as it is made (the count, the memory line).
//
// THE HANDOUTS' THREAD HOLDS ONE ACROSS ITS PASSES (S3377), so that a place that comes free is given a ranking already made. A thread beside
// it makes the next one ([`warm`]) into what the two share ([`Shared`]), and the last one serves until that is there. A hand-in moves `staging` in the second it frees its tree, so a tip that moved ends the
// ranking only where an open task's text did: what closes tasks alone takes those off it ([`closes`]), as a tree taken takes its own. A task
// that was passed over for one now closed or freed may start, and is ranked anew ([`frees`]).
//
// The runner's own brief ranks nothing (`builder_brief/departure.rs`), so a stale pick is bounded here alone: the ranking
// is made again where work was filed, landed, held, freed or put first, a repair of the lane came to be owed, or a task came to be held
// off as too early or is so no longer ([`super::early`]), since it ([`Asked`]), and past [`super::kept::HELD_SECS`] whatever moved, since
// a sweep waits on its briefs. What neither shows (a settings file edited, a place the lane's log frees) waits out that time.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use karo_lane::lane_wake::Reading;

use super::{cover, held, Ranking, Tree};
use crate::builder_queue::facts::git_ok;

thread_local! {
    // The sweep under way on this thread, if any, with the ranking it made and when.
    // PROCESS: NONE
    static SWEEP: RefCell<Option<Under>> = const { RefCell::new(None) };
}

// A sweep under way, with the ranking it has made, none before its first pick.
struct Under {
    made: Shared,
}

// The ranking last made by the sweeps that share it, of one thread or of two.
#[derive(Clone, Default)]
pub struct Shared(Arc<Mutex<Option<Made>>>);

impl Shared {
    fn get(&self) -> Option<Made> {
        let made = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        made.clone()
    }

    // `new` kept, unless the other thread's was begun later, over newer work.
    fn put(&self, new: Made) {
        let mut made = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if made.as_ref().is_none_or(|m| m.begun <= new.begun) {
            *made = Some(new);
        }
    }
}

// The ranking a sweep made: when it was begun and done, over what, and what it is.
#[derive(Clone)]
struct Made {
    begun: Instant,
    at: Instant,
    asked: Asked,
    ranking: Ranking,
}

// The files of [`super::kept::COMMON`] that a start itself moves, so a sweep that watched them would rank for each tree: [`less`] reads
// the trees' registry, and a repair is asked of the lane's records as the offer asks it, not of their files.
const STARTS_MOVE: [&str; 6] = [
    "builder-pool.json",
    "builder-pool.log",
    "task-starts.jsonl",
    "karo-lane/lane.jsonl",
    "karo-lane/repairs.jsonl",
    "worktrees",
];

// What makes other work the first: the commits the tasks are read at, the files of the holds, the passes and the priorities, and the
// repairs of the lane a builder may take, which rank before all else and move no commit. And the tasks held off as too early: a builder's
// end, read beside the sweep, writes its hold in the lane's log, which is not watched ([`STARTS_MOVE`]), and a ranking made before it
// gave the task to the next tree (S1955).
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
#[derive(Clone)]
struct Asked {
    head: Option<String>,
    // The commits of [`TIPS`], none for one that is no branch here.
    tips: Vec<Option<String>>,
    // `pool-priority.json`, which a hand-in rewrites without its task.
    first: Option<serde_json::Value>,
    files: Vec<Option<super::kept::Stat>>,
    repairs: Vec<String>,
    early: Vec<String>,
}

// The files under `common` that a kept ranking stands on, less those that the sweep's own starts move.
pub fn files(common: &Path) -> impl Iterator<Item = std::path::PathBuf> + '_ {
    let own = |f: &&&str| !STARTS_MOVE.contains(*f);
    super::kept::COMMON
        .iter()
        .filter(own)
        .map(|f| common.join(f))
}

impl Asked {
    fn read(clone: &Path, logs: &Reading) -> Self {
        let _tips = karo_os::ref_tips::Reading::begin(); // as `repairs::offer`'s
        let common = logs.common();
        let mut held = karo_text::builder_pool::read(common);
        held.retain(|t| !t.free());
        let ready = crate::builder_queue::repairs::offer_in(&held, logs).ready;
        let tips = [
            *crate::builder_queue::facts::STAGING,
            *crate::builder_queue::staging_start::DEVELOP,
        ];
        let first = std::fs::read_to_string(common.join(PRIORITY)).ok();
        Self {
            head: git_ok(clone, &["rev-parse", "HEAD"]),
            tips: tips
                .iter()
                .map(|r| karo_os::ref_tips::id(clone, r))
                .collect(),
            first: first.and_then(|t| serde_json::from_str(&t).ok()),
            files: files(common)
                .filter(|f| !f.ends_with(PRIORITY))
                .map(|f| super::kept::stat(&f))
                .collect(),
            repairs: ready.into_iter().map(|r| r.id).collect(),
            early: super::early::standing(common, clone, karo_os::iso::now())
                .into_iter()
                .map(|e| e.name)
                .collect(),
        }
    }

    // The tasks closed since a ranking was made over `self`, where it still stands at `now` less those; none where it does not. A repair
    // gone is no new work: a tree took it, or it was answered.
    fn closed(&self, now: &Self, clone: &Path) -> Option<BTreeSet<String>> {
        let same = self.head == now.head
            && self.files == now.files
            && self.early == now.early
            && now.repairs.iter().all(|r| self.repairs.contains(r));
        if !same {
            return None;
        }
        let mut closed = BTreeSet::new();
        for (was, is) in self.tips.iter().zip(&now.tips).filter(|(a, b)| a != b) {
            let range = [was.as_deref()?, is.as_deref()?];
            let diff = ["diff", "--name-status", "--no-renames"];
            let said = git_ok(clone, &[&diff[..], &range, &["--", "specs"]].concat())?;
            closed.extend(closes(&said)?);
        }
        let less = |v: &Option<serde_json::Value>| {
            let mut v = v.clone();
            let tasks = v.as_mut().and_then(|v| v["tasks"].as_array_mut());
            if let Some(tasks) = tasks {
                tasks.retain(|t| !t.as_str().is_some_and(|t| closed.contains(t)));
            }
            v
        };
        (less(&self.first) == less(&now.first)).then_some(closed)
    }
}

// The file of `make prioritize`, whose tasks a hand-in takes itself off.
const PRIORITY: &str = "pool-priority.json";

// The tasks, as `<feature> <task>`, that the spec changes `said` (`git diff --name-status`'s lines) close, where they do nothing else that
// a ranking reads; none where a task was filed, edited or opened again. A closed task's file leaves its folder for the closed one, a
// feature's section with it from `plan.md` to `plan-done.md`; what stands in a closed folder or among measurements is no open work.
fn closes(said: &str) -> Option<BTreeSet<String>> {
    let lines: Vec<(&str, &str)> = said.lines().filter_map(|l| l.split_once('\t')).collect();
    let open = |p: &str| !p.split('/').any(|d| d == "closed" || d == "measurements");
    let mut closed = BTreeSet::new();
    let mut homes = HashSet::new();
    for (_, p) in lines.iter().filter(|(s, p)| *s == "D" && open(p)) {
        let (dir, file) = p.rsplit_once('/')?;
        let id = file.strip_suffix(".md")?;
        // closed, and not dropped or renamed: the same file came into a closed folder
        let moved = |(s, q): &&(&str, &str)| *s != "D" && !open(q) && q.ends_with(&p[dir.len()..]);
        lines.iter().find(moved)?;
        closed.insert(match id.split_once('.') {
            Some((key, task)) => format!("{} {task}", key.trim_start_matches('F')),
            None => format!("{} {id}", karo_text::names::STANDALONE),
        });
        homes.insert(dir.strip_suffix("/tasks").unwrap_or(dir));
    }
    let ours = |p: &str| {
        let part = p.rsplit_once('/');
        part.is_some_and(|(d, f)| homes.contains(d) && ["plan.md", "plan-done.md"].contains(&f))
    };
    let rest = |(s, p): &&(&str, &str)| open(p) && *s != "D" && !ours(p);
    lines.iter().find(rest).is_none().then_some(closed)
}

// A sweep's length: its ranking is dropped with it. One begun while another stands on the thread is part of that one, whose ranking it
// shares and leaves standing.
#[must_use = "the ranking is kept only while the sweep is held"]
pub struct Sweep {
    outer: bool,
}

impl Sweep {
    // A sweep begun on this thread.
    pub fn begin() -> Self {
        Self::over(&Shared::default())
    }

    // [`Sweep::begin`], its ranking `made` with another thread's sweep.
    pub fn over(made: &Shared) -> Self {
        let outer = SWEEP.with_borrow(Option::is_none);
        if outer {
            SWEEP.set(Some(Under { made: made.clone() }));
        }
        Self { outer }
    }
}

impl Drop for Sweep {
    fn drop(&mut self) {
        if self.outer {
            SWEEP.set(None);
        }
    }
}

// How old, in seconds, a ranking is made again ahead of its lapse ([`warm`]): short of [`super::kept::HELD_SECS`], past which a pick would
// make it, by more than a poll and a ranking take (5 s, and some 10 s by the clock at a load of 50). A GUESS, a knob.
// PROCESS: GUESS
const WARM_SECS: u64 = super::kept::HELD_SECS / 2;

// The ranking the next pick of this thread's [`Sweep`] is to be given, made now where the one standing would be refused or is soon to
// lapse; nothing outside a sweep. The runner calls it on a thread beside its picks, which are given the one standing meanwhile.
pub fn warm(clone: &Path, logs: &Reading) {
    let Some(shared) = SWEEP.with_borrow(|s| Some(s.as_ref()?.made.clone())) else {
        return;
    };
    let (begun, asked) = (Instant::now(), Asked::read(clone, logs));
    let young = |m: &Made| m.at.elapsed().as_secs() < WARM_SECS;
    let made = shared.get().filter(young);
    if made.and_then(|m| given(m, &asked, clone, logs)).is_none() {
        // or the thread's own copy of the same ranking would be given again, dated as new
        super::kept::drop_held();
        make(&shared, (begun, asked), || super::kept::afresh(clone, logs));
    }
}

// The ranking of `clone` for this thread: `rank`'s, or under a [`Sweep`] the one made last, less what was taken or closed since.
pub(super) fn ranked(clone: &Path, logs: &Reading, rank: impl FnOnce() -> Ranking) -> Ranking {
    let Some(shared) = SWEEP.with_borrow(|s| Some(s.as_ref()?.made.clone())) else {
        return rank();
    };
    // read before a ranking is made, so what moves while it is made is seen at the next pick
    let (begun, asked) = (Instant::now(), Asked::read(clone, logs));
    let kept = shared.get().and_then(|m| given(m, &asked, clone, logs));
    kept.unwrap_or_else(|| make(&shared, (begun, asked), rank))
}

// `rank`'s ranking over `asked`, kept in `shared`.
fn make(
    shared: &Shared,
    (begun, asked): (Instant, Asked),
    rank: impl FnOnce() -> Ranking,
) -> Ranking {
    let ranking = rank();
    shared.put(Made {
        begun,
        at: Instant::now(),
        asked,
        ranking: ranking.clone(),
    });
    ranking
}

// The ranking `m` as it may be given at `asked`, less what was taken or closed since; none where it is stale.
fn given(m: Made, asked: &Asked, clone: &Path, logs: &Reading) -> Option<Ranking> {
    if m.at.elapsed().as_secs() >= super::kept::HELD_SECS {
        return None;
    }
    let closed = m.asked.closed(asked, clone)?;
    let mut now = karo_text::builder_pool::read(logs.common());
    now.retain(|t| !t.free());
    let mut r = m.ranking;
    if frees(&r, &now, &closed) {
        return None;
    }
    let gone = |key: &str, t: &String| closed.contains(&format!("{key} {t}"));
    r.work
        .retain(|w| !w.work.tasks.iter().any(|t| gone(&w.work.key, t)));
    Some(less(r, now, clone, logs))
}

// Whether the tasks `closed` since `r` was made, or a tree it found held and `now` does not hold, may let a task start that `r` passes
// over: one it names as the reason, any at all for a task `LAST=` named, or the freed tree's own where that is still open.
fn frees(r: &Ranking, now: &[Tree], closed: &BTreeSet<String>) -> bool {
    let freed = r.held.iter().filter(|t| !now.contains(t));
    let of = |t: &Tree| -> Vec<String> {
        let names = t.tasks.iter().map(|x| format!("{} {x}", t.feature));
        names.collect()
    };
    let freed: Vec<String> = freed.flat_map(of).collect();
    if freed.iter().any(|t| !closed.contains(t)) {
        return true;
    }
    // by its bare id, as a line may name a task of its own feature
    let ids: Vec<&str> = closed.iter().filter_map(|t| t.split(' ').nth(1)).collect();
    let word = |why: &str| {
        let mut words = why.split(|c: char| !c.is_ascii_alphanumeric());
        words.any(|w| ids.contains(&w))
    };
    // a task kept for the last names none of those it waits for
    let last = |why: &str| why == super::designated::LAST && !closed.is_empty();
    r.passed.iter().any(|p| last(&p.why) || word(&p.why))
}

// `r` over the pool as it now stands, its held trees `now`: the work of each tree taken since it was made is gone, and so is what overlaps
// that tree ([`held::unclash`]), said as a ranking says it.
fn less(mut r: Ranking, now: Vec<Tree>, clone: &Path, logs: &Reading) -> Ranking {
    let was = std::mem::replace(&mut r.held, now);
    let new: Vec<Tree> = r
        .held
        .iter()
        .filter(|t| !was.contains(t))
        .cloned()
        .collect();
    if new.is_empty() {
        return r;
    }
    for t in &new {
        let ours = |key: &str, tasks: &[String]| {
            t.feature == key && tasks.iter().any(|x| t.tasks.contains(x))
        };
        r.work.retain(|w| !ours(&w.work.key, &w.work.tasks));
    }
    let reads = crate::builder_queue::Reads::over(clone, logs);
    let mut work = r.work.iter().map(|w| w.work.clone()).collect();
    held::unclash(&mut work, clone, &reads, &new, &mut r.passed);
    cover::held_back(&mut work, clone, &reads, &new, &mut r.passed);
    let left: HashSet<String> = work.iter().map(super::Work::name).collect();
    r.work.retain(|w| left.contains(&w.work.name()));
    r
}

#[cfg(test)]
mod tests;
