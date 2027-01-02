// ONE RANKING FOR A SWEEP OF STARTS. The lane's runner fills every free tree in one sweep, a pick for each. Each tree it takes changes the
// registry, which the kept ranking's print holds ([`super::kept`]), so without this each pick ranked every open task afresh, seconds each,
// while the other trees stood empty. While a [`Sweep`] stands on a thread, its first ranking is given again to each later pick, less what
// the trees taken since rule out ([`less`]). The walk still asks the handout of each pick as it is made (the count, the memory line).
//
// THE HANDOUTS' THREAD HOLDS ONE ACROSS ITS PASSES (S3377), so that a place that comes free is given a ranking already made. A thread beside
// it makes the next one ([`warm`]) into what the two share ([`Shared`]), and the last one serves until that is there.
//
// A HAND-IN ENDS NO RANKING. It moves `staging` in the second it frees its tree, and four in ten file or edit a task beside closing their own.
// What it closed is taken off the ranking ([`changes`]), as a tree taken takes its own; what it filed or edited, and each task that was passed
// over for one now closed ([`lets`]), is ranked in ([`super::ranked::anew`], S3403). The thread beside makes a whole one meanwhile,
// which finds what a task ranked in may change for the others: the picks wait for neither.
//
// The runner's own brief ranks nothing (`builder_brief/departure.rs`), so a stale pick is bounded here alone: the ranking
// is made again where work was held, freed while open or left by a moved `HEAD`, a repair of the lane came to be owed, or a task came to be held
// off as too early or is so no longer ([`super::early`]), since it ([`Asked`]), and past [`super::kept::HELD_SECS`] whatever moved, since
// a sweep waits on its briefs. What neither shows (a settings file edited, a place the lane's log frees) waits out that time.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use karo_lane::lane_wake::Reading;
use karo_lane::pool_hold::designated::{self, Designated};
use karo_lane::pool_hold::run::PRIORITY_FILE;
use karo_records::features::lookup::{self, task_file};
use karo_text::py_text::is_standalone;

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
    // Whether it was made whole, no task ranked into it since.
    whole: bool,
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
    clone: PathBuf,
    head: Option<String>,
    // The commits of [`TIPS`], none for one that is no branch here.
    tips: Vec<Option<String>>,
    // What `make prioritize` put first, which a hand-in takes its task off and a filing may join.
    first: Vec<String>,
    // The designated work, to which a filing writes its task.
    designated: Option<Designated>,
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
        Self {
            clone: clone.to_path_buf(),
            head: git_ok(clone, &["rev-parse", "HEAD"]),
            tips: tips
                .iter()
                .map(|r| karo_os::ref_tips::id(clone, r))
                .collect(),
            first: karo_lane::pool_hold::run::standing_priority(common),
            designated: designated::read(common),
            files: files(common)
                .filter(|f| !f.ends_with(PRIORITY_FILE) && !f.ends_with(designated::FILE))
                .map(|f| super::kept::stat(&f))
                .collect(),
            repairs: ready.into_iter().map(|r| r.id).collect(),
            early: super::early::standing(common, clone, karo_os::iso::now())
                .into_iter()
                .map(|e| e.name)
                .collect(),
        }
    }

    // What moved since a ranking was made over `self`, where it still stands at `now` but for that; none where it does not. A repair
    // gone is no new work: a tree took it, or it was answered.
    fn moved(&self, now: &Self, clone: &Path) -> Option<Moved> {
        (self.head == now.head)
            .then(|| self.moved_past(now, clone))
            .flatten()
    }

    // [`Asked::moved`] whether the clone's `HEAD` moved or not, what its commits changed of the specs taken in as a branch's are: for a reader of
    // the designated work's set. What else that reads of a commit (a knob, a fix's ruling) waits out the ranking's time, as everywhere here.
    fn moved_past(&self, now: &Self, clone: &Path) -> Option<Moved> {
        let same = self.clone == now.clone
            && self.files == now.files
            && self.early == now.early
            && named(self.designated.as_ref()) == named(now.designated.as_ref())
            && now.repairs.iter().all(|r| self.repairs.contains(r));
        if !same {
            return None;
        }
        let mut moved = Moved::default();
        let tips = self.tips.iter().zip(&now.tips);
        let head = std::iter::once((&self.head, &now.head));
        for (was, is) in tips.chain(head).filter(|(a, b)| a != b) {
            let range = [was.as_deref()?.trim(), is.as_deref()?.trim()];
            let diff = ["diff", "--name-status", "--no-renames"];
            let said = git_ok(clone, &[&diff[..], &range, &["--", "specs"]].concat())?;
            let of = changes(&said)?;
            moved.closed.extend(of.closed);
            moved.anew.extend(of.anew);
            moved.features.extend(of.features);
        }
        // a name put first may be of a feature not put forward else
        let open = |t: &&String| !moved.closed.contains(*t);
        let was: Vec<&String> = self.first.iter().filter(open).collect();
        let is: Vec<&String> = now.first.iter().filter(open).collect();
        moved.order = was != is;
        let joined = is.iter().filter(|t| !was.contains(t));
        let left = was.iter().filter(|t| !is.contains(t));
        let turned: Vec<String> = joined.chain(left).map(|t| (*t).clone()).collect();
        moved.anew.extend(turned);
        // what a filing wrote of its task into the designated work
        if let Some((was, is)) = self.designated.as_ref().zip(now.designated.as_ref()) {
            let parents = is
                .parents
                .iter()
                .filter(|(n, of)| was.parents.get(*n) != Some(of));
            let marks = is
                .marks
                .iter()
                .filter(|(n, why)| was.marks.get(*n) != Some(why));
            let wrote = parents.map(|(n, _)| n).chain(marks.map(|(n, _)| n));
            moved.anew.extend(wrote.cloned());
        }
        Some(moved)
    }
}

// What `make designate` named of the designated work `d`, and its end: a change of it takes in or lets go what no filing says.
fn named(d: Option<&Designated>) -> Option<(&[String], &[String], &[String], Option<u64>)> {
    d.map(|d| (&*d.names, &*d.last, &*d.finishing, d.reset))
}

// What moved under a ranking that else stands, each task as `<key> <task>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Moved {
    // The tasks closed or taken out.
    pub closed: BTreeSet<String>,
    // The tasks to rank in: filed, edited, put first or let start.
    pub anew: BTreeSet<String>,
    // The keys of the features whose own pages moved, each task of which is ranked in.
    pub features: BTreeSet<String>,
    // Whether the names put first, or their order, moved.
    pub order: bool,
}

impl Moved {
    // Whether a ranking needs no more than its closed tasks taken off.
    fn closes_alone(&self) -> bool {
        self.anew.is_empty() && self.features.is_empty() && !self.order
    }
}

// The task that the file or the ruling called `stem` is of (`S8`, `F537.T02`).
fn task_of(stem: &str) -> Option<String> {
    if is_standalone(stem) {
        return Some(format!("{} {stem}", karo_text::names::STANDALONE));
    }
    task_file(stem).map(|(key, id)| format!("{key} {id}"))
}

// What the spec changes `said` (`git diff --name-status`'s lines) move; none where one is of a page that no task and no feature owns. A
// closed task's file leaves its folder for the closed one, a feature's section with it from `plan.md` to `plan-done.md`; what stands in a
// closed folder or among measurements is no open work.
fn changes(said: &str) -> Option<Moved> {
    let all = said.lines().filter_map(|l| l.split_once('\t'));
    let open = |p: &str| !p.split('/').any(|d| d == "closed" || d == "measurements");
    let lines: Vec<(&str, &str)> = all.filter(|(_, p)| open(p)).collect();
    let mut out = Moved::default();
    let (mut pages, mut ruled) = (Vec::new(), Vec::new());
    for (s, p) in lines {
        let (_, file) = p.rsplit_once('/')?;
        let (stem, kind) = file.rsplit_once('.')?;
        match task_of(stem) {
            Some(t) if kind != "md" => ruled.push(t),
            Some(t) if s == "D" => drop(out.closed.insert(t)),
            Some(t) => drop(out.anew.insert(t)),
            None => pages.push((p, file)),
        }
    }
    // a task's file that only moved between open folders
    out.closed.retain(|t| !out.anew.contains(t));
    ruled.retain(|t| !out.closed.contains(t));
    out.anew.extend(ruled);
    for (p, file) in pages {
        // a standalone task's page is named for its task, so none is here
        let name = lookup::read(p)?.unit.name();
        let key = karo_text::names::key_of(name);
        // a feature's task closed, and its section with it
        let ours = out
            .closed
            .iter()
            .any(|t| t.split(' ').next() == Some(&*key));
        if !(ours && ["plan.md", "plan-done.md"].contains(&file)) {
            out.features.insert(key);
        }
    }
    Some(out)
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
    let young = |m: &Made| m.whole && m.at.elapsed().as_secs() < WARM_SECS;
    let made = shared.get().filter(young);
    let moved = made.and_then(|m| since(&m, &asked, clone, logs));
    if !moved.is_some_and(|(_, moved)| moved.closes_alone()) {
        // or the thread's own copy of the same ranking would be given again, dated as new
        let rank = || super::kept::unheld(|| super::kept::afresh(clone, logs));
        make(&shared, (begun, asked), rank);
    }
}

// The ranking of `clone` for this thread: `rank`'s, or under a [`Sweep`] the one made last, less what was taken or closed since.
pub(super) fn ranked(clone: &Path, logs: &Reading, rank: impl FnOnce() -> Ranking) -> Ranking {
    let Some(shared) = SWEEP.with_borrow(|s| Some(s.as_ref()?.made.clone())) else {
        return rank();
    };
    // read before a ranking is made, so what moves while it is made is seen at the next pick
    let (begun, asked) = (Instant::now(), Asked::read(clone, logs));
    let kept = shared
        .get()
        .and_then(|m| given(&shared, m, &asked, clone, logs));
    kept.unwrap_or_else(|| make(&shared, (begun, asked), rank))
}

// The designated work's set over `clone` by the ranking this thread's [`Sweep`] keeps, with what moved since taken in, and when that ranking was
// begun; none where none stands. It ranks nothing: a stopped builder's tree asks the set alone, before any pick.
pub(crate) fn set(clone: &Path, logs: &Reading) -> Option<(Instant, super::designated::Set)> {
    let m = SWEEP.with_borrow(|s| s.as_ref()?.made.get())?;
    if m.at.elapsed().as_secs() >= super::kept::HELD_SECS {
        return None;
    }
    let moved = m.asked.moved_past(&Asked::read(clone, logs), clone)?;
    let set = super::ranked::set_anew(m.ranking.set?, &moved, clone, logs)?;
    Some((m.begun, set))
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
        whole: true,
    });
    ranking
}

// The pool's held trees as `m` may be given over them at `asked`, and what moved since it was made; none where it is stale.
fn since(m: &Made, asked: &Asked, clone: &Path, logs: &Reading) -> Option<(Vec<Tree>, Moved)> {
    if m.at.elapsed().as_secs() >= super::kept::HELD_SECS {
        return None;
    }
    let mut moved = m.asked.moved(asked, clone)?;
    let mut now = karo_text::builder_pool::read(logs.common());
    now.retain(|t| !t.free());
    moved.anew.extend(lets(&m.ranking, &now, &moved.closed)?);
    Some((now, moved))
}

// The ranking `m` of `shared` as it may be given at `asked`, less what was taken or closed since and with what moved ranked in, which the
// later picks are given too; none where it is stale.
fn given(shared: &Shared, m: Made, asked: &Asked, clone: &Path, logs: &Reading) -> Option<Ranking> {
    let (now, moved) = since(&m, asked, clone, logs)?;
    let mut r = m.ranking;
    let gone = |key: &str, t: &String| moved.closed.contains(&format!("{key} {t}"));
    r.work
        .retain(|w| !w.work.tasks.iter().any(|t| gone(&w.work.key, t)));
    r = less(r, now, &moved, clone, logs);
    if moved.closes_alone() {
        return Some(r);
    }
    let ranking = super::ranked::anew(r, &moved, clone, logs);
    shared.put(Made {
        asked: asked.clone(),
        ranking: ranking.clone(),
        whole: false,
        ..m
    });
    Some(ranking)
}

// The tasks that `r` passes over and that the tasks `closed` since it was made may let start: each it says one of them as the reason of, and
// each kept for the last. None where a tree it found held stands free with its own task open, whose hand-in is not in the ranking.
fn lets(r: &Ranking, now: &[Tree], closed: &BTreeSet<String>) -> Option<BTreeSet<String>> {
    let mut freed = r.held.iter().filter(|t| !now.contains(t));
    let open = |t: &Tree| {
        let names = t.tasks.iter().map(|x| format!("{} {x}", t.feature));
        names.into_iter().any(|n| !closed.contains(&n))
    };
    if freed.any(open) {
        return None;
    }
    // by its bare id, as a line may name a task of its own feature
    let ids: Vec<&str> = closed.iter().filter_map(|t| t.split(' ').nth(1)).collect();
    let word = |why: &str| {
        let mut words = why.split(|c: char| !c.is_ascii_alphanumeric());
        words.any(|w| ids.contains(&w))
    };
    // a task kept for the last names none of those it waits for
    let last = |why: &str| why == super::designated::LAST && !closed.is_empty();
    let may = r.passed.iter().filter(|p| last(&p.why) || word(&p.why));
    Some(may.map(|p| p.name.clone()).collect())
}

// `r` over the pool as it now stands, its held trees `now`: the work of each tree taken since it was made is gone, and so is what overlaps
// that tree ([`held::unclash`]), said as a ranking says it. A tree whose own task `moved` is asked again, as it may name other paths.
fn less(mut r: Ranking, now: Vec<Tree>, moved: &Moved, clone: &Path, logs: &Reading) -> Ranking {
    let was = std::mem::replace(&mut r.held, now);
    let turned = |t: &&Tree| {
        let names = t.tasks.iter().map(|x| format!("{} {x}", t.feature));
        moved.features.contains(&t.feature) || names.into_iter().any(|n| moved.anew.contains(&n))
    };
    let new: Vec<Tree> = r
        .held
        .iter()
        .filter(|t| !was.contains(t) || turned(t))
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
