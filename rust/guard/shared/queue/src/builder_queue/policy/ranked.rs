// PROCESS: BUILDER_SCHEDULING_POLICY.one_ranking
// THE ONE READER every handout path asks, so no two of them hand out by different orders, and its form over the pool-idle Stop's
// one reading of the logs ([`ranked_in`]).

use std::collections::HashMap;

#[allow(
    clippy::wildcard_imports,
    reason = "the reader moved whole from its parent, whose names it reads"
)]
use super::*;

// What [`ranked`] finds.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Ranking {
    // The record as read.
    pub read: Read,
    // Every piece of work a free builder could take now, best first: the policy's pick is the first.
    pub work: Vec<Ranked>,
    // The trees held when it was read, by which a handout path judges whether a brief departs from the policy ([`departs`]).
    pub held: Vec<Tree>,
    // The tasks passed over as owed their tick, their hand-in already on origin/main or develop, or owed their promotion, on staging
    // only ([`on_main::Owed::promotion`]), in each feature's `tasks.md` order.
    pub owed: Vec<on_main::Owed>,
    // The tasks set aside, their own brief refused by the sizing rule ([`passed::unlisted_aside`]).
    pub oversized: Vec<Unsized>,
    // The open tasks the ranking would offer but for one reason, with why ([`passed`]).
    pub passed: Vec<Passed>,
    // The tasks a hand-in left open to a rest still open, by name ([`Ground::left`]).
    #[serde(default)]
    pub left: BTreeMap<String, on_main::Left>,
    // The designated work's set and the keys of the features their last review passed ([`Ground::unqueued`]), as it read them.
    #[serde(default)]
    pub set: Option<designated::Set>,
    #[serde(default)]
    pub unqueued: BTreeSet<String>,
    // The lane's repairs as offered when it was read: a handout path says them with no second read.
    pub offered: super::super::repairs::Offer,
    // Every spec file read, by its path in the clone, which [`asked`] reads before the file.
    pub specs: BTreeMap<PathBuf, String>,
    // The run list standing when it was read, with what is left of it ([`run`]); none where none stands.
    #[serde(default)]
    pub run: Option<run::State>,
    // The tasks `make prioritize` ranks with no run standing, not ticked, each with its place ([`run::priority_over`]).
    #[serde(default)]
    pub priority: Vec<(usize, String)>,
}

// The ranking of the clone at `clone`: its record, pool, done refs, lane repairs and unlisted tasks, ranked by the
// policy, `prefer` the caller's feature key (empty for none).
#[must_use]
pub fn ranked(clone: &Path, prefer: &str) -> Ranking {
    ranked_in(
        clone,
        prefer,
        &super::super::memo::reading(&super::super::common_of(clone)),
    )
}

// [`ranked`] over `logs`, the pool-idle Stop's one reading of the clone's lane and pool logs, so the ranking does not parse them
// again.
#[must_use]
pub fn ranked_in(clone: &Path, prefer: &str, logs: &karo_lane::lane_wake::Reading) -> Ranking {
    let _memo = super::super::memo::Scope::begin(); // what one ranking reads is kept for its length
                                                    // the common directory through the layout resolver, so it is right for the coordinator's worktree too
    let common = super::super::common_of(clone);
    let trees = karo_text::builder_pool::read(&common);
    let held: Vec<Tree> = trees.iter().filter(|t| !t.free()).cloned().collect();
    // the logs, the done refs and the ancestry it asks, read once a ranking
    let reads = super::super::Reads::over(clone, logs);
    let read = read(clone);
    // the spec files the record's features and the held trees ask, read in one git call at `staging`
    reads.preload(&spec_reads::first(clone, &read.policy, &held, &reads));
    // an open box whose id tasks-done.md holds ticked is settled, owed no tick
    let open_of = |k: &str| -> Vec<String> {
        let dir = dir_of(clone, k);
        dir.as_deref()
            .map(|d| {
                let ticked = karo_records::features::tasks::ticked_ids(&reads.done(d));
                open_boxes(d, &reads)
                    .into_iter()
                    .map(|(id, _)| id)
                    .filter(|id| !ticked.contains(id))
                    .collect()
            })
            .unwrap_or_default()
    };
    // the tasks handed in with their boxes open, and those a hand-in left open to a filed rest
    let (owed, left) =
        on_main::read_from(clone, reads.fix_ups(), reads.pool(), reads.lane(), &open_of);
    // the open repairs, from the Stop's reading, which built them already for its count of the runners' trees
    let offered = super::super::repairs::offer_in(&held, logs);
    let mut ground = Ground {
        clone,
        held: &held,
        // a build half's ref keeps its commit for its closing half, which is left to do: it quiets nothing
        uncarried: &reads.refs - &super::half::kept(reads.hand_ins()),
        repairs: offered.ready.clone(),
        unlisted: Vec::new(),
        bugfixes: BTreeSet::new(),
        // a target handed in onto staging or develop is no new mechanism
        known: super::unpromoted::known(clone),
        on_main: owed.iter().map(on_main::Owed::name).collect(),
        left: left.into_iter().map(|l| (l.name(), l)).collect(),
        unqueued: BTreeSet::new(),
        unqueued_err: None,
        reads: &reads,
        only: None,
    };
    put_forward(&mut ground, &common, prefer);
    // and the features the ground puts forward, read in one more call before the gather asks them
    reads.preload(&spec_reads::ground(&ground));
    let gathered = gather_passed(&read.policy, &ground);
    let r = finished(&read.policy, &ground, gathered, prefer);
    let left = std::mem::take(&mut ground.left);
    Ranking {
        left,
        offered,
        specs: reads.into_texts(),
        read,
        held,
        owed,
        ..r
    }
}

// The gathered `work` and what it `passed` over as a ranking gives them: what a run list or the designated work leaves out taken off, what no
// brief takes set aside, and the rest in its order.
fn finished(
    policy: &Policy,
    ground: &Ground,
    (mut work, mut passed): (Vec<Work>, Vec<Passed>),
    prefer: &str,
) -> Ranking {
    // with a run list standing, only its work is offered
    let run = run::confine(&mut work, ground, &mut passed);
    // a task whose own brief the sizing refuses is set aside
    let oversized = passed::unlisted_aside(&mut work);
    // the priority's unticked names are kept, so each one left out is said with its reason
    let list = run.as_ref().filter(|s| s.run.designated.is_none());
    let first = list
        .is_none()
        .then(|| run::priority_of(ground.clone))
        .unwrap_or_default();
    let priority = run::unticked(ground, &first, &mut passed);
    let mut work = rank(policy, work, ground.held, prefer);
    placed(&mut work, list, &first);
    // a run list is an order of its own
    if list.is_none() {
        clear_way::held_back(&mut work, (policy, &first), ground, &mut passed);
    }
    Ranking {
        run,
        priority,
        work,
        oversized,
        passed,
        set: designated::of(ground),
        unqueued: ground.unqueued.clone(),
        ..Ranking::default()
    }
}

// PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
// THE KEPT RANKING `r` WITH WHAT `moved` RANKED IN (S3403): each task filed or edited, or let start by one closed, and every task of a
// feature whose own pages moved, with those a wait ties to them ([`tied`]), is gathered as a whole ranking gathers it, and takes the place of what `r` said of it. All are then
// ordered again, which costs nothing beside the gathering. `r.held` is the pool as it stands, and the tasks closed are off `r` already.
//
// WHAT IS TAKEN FROM `r` and not read again: the tasks handed in with their boxes open, those left open to a rest, and the repairs. Each
// moves with a hand-in that frees its tree with its task open, or with a repair come to be owed, and either ends the kept ranking
// ([`super::sweep`]). The designated work's set is `r`'s with what moved taken in ([`designated::taken`]), and the class
// walks read the features of what moved alone: the two were over half of the time.
pub(super) fn anew(
    mut r: Ranking,
    moved: &super::sweep::Moved,
    clone: &Path,
    logs: &karo_lane::lane_wake::Reading,
) -> Ranking {
    let _memo = super::super::memo::Scope::begin();
    let common = super::super::common_of(clone);
    let reads = super::super::Reads::over(clone, logs);
    let key = |n: &str| n.split(' ').next().unwrap_or_default().to_owned();
    let features = &moved.features;
    let names = moved.closed.iter().chain(&moved.anew).map(|n| key(n));
    let keys: BTreeSet<String> = names.chain(features.iter().cloned()).collect();
    let dirs: Vec<PathBuf> = keys.iter().filter_map(|k| dir_of(clone, k)).collect();
    // the pages of a feature in which nothing moved are those `r` was made from
    reads.given(std::mem::take(&mut r.specs), &dirs);
    // the plan and the done tasks of the standalone ones are their thousands of files' texts, and the moved ones' own are read alone
    let (home, of): (Vec<PathBuf>, Vec<PathBuf>) = dirs
        .iter()
        .cloned()
        .partition(|d| karo_records::features::lookup::is_home_dir(d));
    reads.preload(&of);
    reads.preload_open(&home);
    // the designated work takes in what moved alone, not what is ranked in for it
    let turned = turned(moved, &dirs, &reads);
    let mut only = turned.clone();
    only.extend(tied(&r, &turned, &keys, clone, &reads));
    let held = std::mem::take(&mut r.held);
    let mut ground = Ground {
        clone,
        held: &held,
        uncarried: &reads.refs - &super::half::kept(reads.hand_ins()),
        repairs: Vec::new(),
        unlisted: Vec::new(),
        bugfixes: BTreeSet::new(),
        known: super::unpromoted::known(clone),
        on_main: r.owed.iter().map(on_main::Owed::name).collect(),
        left: std::mem::take(&mut r.left),
        unqueued: BTreeSet::new(),
        unqueued_err: None,
        reads: &reads,
        only: Some(&only),
    };
    // the walks ask the features of what moved alone, and their reviews as `r` read them where no page of a feature moved
    super::super::facts::staged_alone(clone, &dirs, &reads);
    if features.is_empty() {
        let passed = dirs
            .iter()
            .filter(|d| r.unqueued.contains(&super::super::key_of(d)));
        let names = passed.map(|d| karo_records::features::spec_dir::name(d));
        super::super::memo::kept("unqueued", clone, || names.collect::<Vec<String>>());
    }
    put_forward(&mut ground, &common, "");
    let set = r.set.take();
    if let Some(set) = set.and_then(|s| set_with(s, (&moved.closed, &turned), clone, &reads)) {
        designated::given(clone, &set);
    }
    let stays = |n: &String| !only.contains(n) && !features.contains(&key(n));
    let (mut work, mut passed) = gather_passed(&r.read.policy, &ground);
    let mut old: Vec<Work> = r.work.into_iter().map(|w| w.work).collect();
    old.retain(|w| matches!(w.source, super::Source::Repair(_)) || stays(&w.name()));
    // each one's place among the boxes of a feature that lost or gained some, those boxes read once
    let places = dirs.iter().map(|d| {
        let ids = open_boxes(d, &reads).into_iter().enumerate();
        let of: HashMap<String, usize> = ids.map(|(n, (id, _))| (id, n)).collect();
        (super::super::key_of(d), of)
    });
    let places: BTreeMap<String, HashMap<String, usize>> = places.collect();
    for w in &mut old {
        let of = places.get(&w.key);
        let at = of.and_then(|of| w.tasks.iter().filter_map(|t| of.get(t)).min());
        if let (super::Source::Unlisted(k), Some(n)) = (&mut w.source, at) {
            *k = *n;
        }
    }
    work.extend(old);
    // a handed-in name of the priority is said anew by [`finished`]
    let old = r.passed.into_iter();
    passed.extend(old.filter(|p| stays(&p.name) && p.why != run::HANDED));
    let mut new = finished(&r.read.policy, &ground, (work, passed), "");
    let aside = r.oversized.into_iter().filter(|u| stays(&u.name));
    new.oversized.extend(aside);
    let left = std::mem::take(&mut ground.left);
    r.unqueued.retain(|k| !keys.contains(k));
    new.unqueued.extend(r.unqueued);
    Ranking {
        left,
        offered: r.offered,
        specs: reads.into_texts(),
        read: r.read,
        held,
        owed: r.owed,
        ..new
    }
}

// The tasks `moved` as a kept ranking takes them in: each that moved itself, and each open one of a feature whose own pages moved, by `dirs`,
// the directories of what moved.
fn turned(
    moved: &super::sweep::Moved,
    dirs: &[PathBuf],
    reads: &super::super::Reads,
) -> BTreeSet<String> {
    let mut out = moved.anew.clone();
    for d in dirs {
        let k = super::super::key_of(d);
        if moved.features.contains(&k) {
            let open = open_boxes(d, reads).into_iter();
            out.extend(open.map(|(id, _)| format!("{k} {id}")));
        }
    }
    out
}

// The designated work's `set` with the tasks `closed` let go and those `turned` taken in by their boxes as `reads` has them; none where nothing is
// designated any more.
fn set_with(
    set: designated::Set,
    (closed, turned): (&BTreeSet<String>, &BTreeSet<String>),
    clone: &Path,
    reads: &super::super::Reads,
) -> Option<designated::Set> {
    let common = super::super::common_of(clone);
    let d = karo_lane::pool_hold::designated::read(&common)?;
    let line_of = |n: &str| {
        let (k, id) = n.split_once(' ')?;
        let open = open_boxes(&dir_of(clone, k)?, reads).into_iter();
        open.into_iter().find(|(t, _)| t == id).map(|(_, l)| l)
    };
    let of = (closed, turned);
    Some(designated::taken(set, &d, of, &line_of, &common))
}

// The set of a kept ranking with what `moved` taken in as [`anew`] takes it in, for a reader that asks no work of it (S3497): only the open
// boxes of what moved are read.
pub(super) fn set_anew(
    set: designated::Set,
    moved: &super::sweep::Moved,
    clone: &Path,
    logs: &karo_lane::lane_wake::Reading,
) -> Option<designated::Set> {
    let _memo = super::super::memo::Scope::begin();
    let reads = super::super::Reads::over(clone, logs);
    let key = |n: &String| n.split(' ').next().unwrap_or_default().to_owned();
    let keys: BTreeSet<String> = moved.anew.iter().map(key).collect();
    let keys = keys.union(&moved.features);
    let dirs: Vec<PathBuf> = keys.filter_map(|k| dir_of(clone, k)).collect();
    reads.preload_open(&dirs);
    let turned = turned(moved, &dirs, &reads);
    set_with(set, (&moved.closed, &turned), clone, &reads)
}

// The tasks of `r` that did not move but are ranked in with the tasks `moved`, of features `keys`, since a wait ties them: each that a moved
// one's line says it lands before, which it held back or now does; each whose own line or whose reason names a moved one; and, in
// the features of what moved, each with a `(waits: ...)` clause, which may name a range. Without it a freed place could be given a task
// whose prerequisite a hand-in had filed a moment before.
fn tied(
    r: &Ranking,
    moved: &BTreeSet<String>,
    keys: &BTreeSet<String>,
    clone: &Path,
    reads: &super::super::Reads,
) -> BTreeSet<String> {
    let mut lines: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut line = |name: &str| -> Option<String> {
        let (key, id) = name.split_once(' ')?;
        let of = lines.entry(key.to_owned()).or_insert_with(|| {
            let dir = dir_of(clone, key);
            let open = dir.map(|d| open_boxes(&d, reads)).unwrap_or_default();
            open.into_iter().collect()
        });
        of.get(id).cloned()
    };
    // a bare id is of the text's own feature, a standalone one of any
    let names_one = |key: &str, text: &str| {
        let words = text.split(|c: char| !c.is_ascii_alphanumeric());
        let words: BTreeSet<&str> = words.collect();
        moved
            .iter()
            .filter_map(|m| m.split_once(' '))
            .any(|(k, id)| {
                let whose = k == key || karo_text::py_text::is_standalone(id);
                words.contains(id)
                    && (whose || words.iter().any(|w| w.trim_start_matches('F') == k))
            })
    };
    let mut out = BTreeSet::new();
    for m in moved {
        let (Some((key, _)), Some(text)) = (m.split_once(' '), line(m)) else {
            continue;
        };
        let before = crate::builder_queue::readings::lands_before(&text);
        out.extend(before.into_iter().map(|t| format!("{key} {t}")));
    }
    for w in &r.work {
        let (key, name) = (&w.work.key, w.work.name());
        let ties = |l: String| names_one(key, &l) || (keys.contains(key) && l.contains("(waits:"));
        if matches!(w.work.source, super::Source::Unlisted(_)) && line(&name).is_some_and(ties) {
            out.insert(name);
        }
    }
    let named = r.passed.iter().filter(|p| {
        let key = p.name.split_once(' ').map(|(key, _)| key);
        key.is_some_and(|key| names_one(key, &p.why))
    });
    out.extend(named.map(|p| p.name.clone()));
    out
}

// What `g` puts forward by class and by its feature's review, read for it: the caller's feature keyed `prefer` first.
fn put_forward(g: &mut Ground, common: &Path, prefer: &str) {
    // the caller's feature's directory, which the active walk counts active whether started or not, as `unlisted` does
    let prefer_dir = dir_of(g.clone, prefer)
        .filter(|_| !prefer.is_empty())
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let unqueued = crate::builder_queue::readings::open_unqueued(g.clone, common);
    g.unlisted = super::super::unlisted(g.clone, common, prefer);
    g.bugfixes = crate::builder_queue::readings::open_bugfix(g.clone, common, &prefer_dir)
        .unwrap_or_default()
        .into_iter()
        .map(|t| format!("{} {}", super::super::key_of(Path::new(&t.feature)), t.id))
        .collect();
    g.unqueued = unqueued
        .iter()
        .flatten()
        .map(|f| super::super::key_of(Path::new(f)))
        .collect();
    // its reading's error is kept, so a feature it would have put forward is never said set down
    g.unqueued_err = unqueued.err();
}

// `work` under the run list `list`, or with none under the priority `first` of make prioritize, whose names rank first after an owed repair,
// [blocking] work and what a label weighs next.
fn placed(work: &mut [Ranked], list: Option<&run::State>, first: &[String]) {
    match list {
        Some(s) => run::order(work, &s.run),
        None => run::prioritized(work, first),
    }
}

// The work of the ranking `r` of `clone` as it would stand with the labels `labels`: the same work, each task's labels read
// again, since `labels` may find them otherwise.
#[must_use]
pub fn reweighed(r: &Ranking, clone: &Path, labels: &super::labels::Labels) -> Vec<Ranked> {
    let policy = super::Policy {
        labels: labels.clone(),
        ..r.read.policy.clone()
    };
    let _kept = super::super::memo::Scope::begin();
    let again = |w: &Ranked| {
        let mut work = w.work.clone();
        if matches!(work.source, super::Source::Unlisted(_)) {
            let lines = work.tasks.iter().filter_map(|t| {
                let line = run::line_of(clone, &format!("{} {t}", work.key))?;
                Some(line.split_once(t.as_str())?.1.trim_start().to_owned())
            });
            work.labels = lines.flat_map(|l| labels.carried(&l)).collect();
        }
        work
    };
    let work = r.work.iter().map(again).collect();
    let mut work = rank(&policy, work, &r.held, "");
    let list = r.run.as_ref().filter(|s| s.run.designated.is_none());
    let first = list.is_none().then(|| run::priority_of(clone));
    placed(&mut work, list, &first.unwrap_or_default());
    work
}
