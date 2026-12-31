// The builders at work now, for the line's head. Of the pool's trees that a task holds (the lane's, the correctness tier's, the
// coordinator's and the tools' trees are no builders' trees), it counts those that a live builder works in
// (`karo_queue::handout::idle::at_work`): a `claude` process in the tree or, for a builder inside a session's own process, a
// recent line of the event log that carries the tree, with no end of that builder recorded since. A recent line that only names
// the tree, or some other process in it, does not count: a tree whose builder has stopped would then read as busy and hide that
// it stands empty.
//
// A held tree with no builder in which its own hand-in or filing still runs ([`own_work`]) is named by that work
// ([`Active::handing_in`], [`Active::filing`]). The other held trees with no builder are named as waiting ([`Active::waiting`])
// where each task of theirs is held by `make pool-hold` or held off until what their builder's report names
// (`orphan::on_hold`), since such a tree stands idle on purpose, and as empty ([`Active::empty`]) otherwise, its task and the cause
// beside it ([`Active::empty_why`]). A tree whose builder ended with a question for the session (`orphan::asked`) is never empty, since the
// session holds it: once the question has stood unanswered for [`ASKING_S`] it is named as waiting for an answer
// ([`Active::asking`]), and until then the line leaves it out ([`Active::asked`]). Once the session has answered in a handoff
// (`karo_queue::handout::idle::answered`) nothing is owed any more: it waits to be taken up again. Left out of both is a tree whose brief is under way, and, unless its builder's end is
// recorded, one that was taken or briefed within `stopped::GRACE_S`: its builder is being started. So is one whose builder's own stop
// ([`stops`]) is no older than that and has not been read by the runner yet: the runner moves the report aside and briefs the next.
//
// The builders that the lane's runners started for a repair are outside the builder count (`repairs::runner_held_for`), so they
// are counted apart, by kind ([`mark`]). Counted with the rest, they would make the line show more builders than the system
// allows. A repair that the runner gave back to the session counts as any task does. Not counted at all is one that a stage's
// phrase already names as running, and one whose brief is still under way, since no builder is in its tree yet.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use karo_lane::lane_wake::{briefing, Reading};
use karo_queue::builder_queue::policy::early;
use karo_queue::builder_queue::repairs::{self, Repair};
use karo_queue::handout::idle::answered::answered;
use karo_queue::handout::idle::own_work::{self, Work};
use karo_queue::handout::idle::{at_work, hand, held_idle_in, stopped};
use karo_text::builder_pool::Tree;
use serde_json::Value;

use super::reused::Reused;
use super::why;
use crate::watchdog::orphan;

// The feature a pool tree held by a repair carries (`make builder-done T=r<n> F=main`).
const MAIN: &str = "main";

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.outside_count_apart
// The marks of the builders outside the count, in the order of [`Active::outside`]: a lane repair's (which takes in every repair
// that is of neither other kind), a batch's fix-up's, and that of a repair of a change the correctness tier ejected.
const MARKS: [&str; 3] = ["LR", "FU", "CR"];

// A tree outside the count: its path, its mark ([`mark`]) and its repair's id.
type Outside = (PathBuf, String, String);

// Those of `trees` outside the count, the last ones made reused where nothing they are read from moved: beside `reused`'s inputs, the
// trees, the repairs' ledger, who dispatches, which briefs are under way and whether the two runners live.
fn outside(logs: &Reading, reused: &Reused, trees: &[Tree]) -> Vec<Outside> {
    let common = logs.common();
    let ledger = common.join(karo_text::names::LANE_DIR).join(repairs::FILE);
    let ledger = std::fs::metadata(ledger).map(|m| (m.len(), m.modified().ok()));
    let held: Vec<_> = trees
        .iter()
        .map(|t| (&t.tree, &t.feature, &t.tasks))
        .collect();
    let clone = karo_lane_facts::knobs::clone_of(common);
    let also = format!(
        "{held:?} {ledger:?} {:?} {:?} {} {}",
        karo_lane_facts::knobs::value(&clone, karo_lane::tiers::LANE_DISPATCH),
        briefing::under_way(common),
        karo_lane_facts::runner::runner_lives(common),
        karo_lane_facts::runner::lock_held(common, karo_lane::lane_wake::CHECK_LOCK),
    );
    reused.get("outside", &also, || {
        let held = repairs::runner_held_for(logs, trees);
        held.into_iter()
            .map(|(t, r)| (t.tree.clone(), mark(&r).to_owned(), r.id))
            .collect()
    })
}

// The mark of repair `r`'s builder.
fn mark(r: &Repair) -> &'static str {
    if r.kind == repairs::FIXUP {
        "FU"
    } else if r.key != MAIN && r.batch.starts_with("check-") {
        "CR"
    } else {
        "LR"
    }
}

// PROCESS: STATUS_LINE_SAYS_EACH_ONCE.at_work_over_allowed
// The builders at work, each in one count.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Active {
    pub(super) counted: usize,
    // The light builders, which compile nothing and have a count of their own.
    pub(super) light: usize,
    // Those outside the count, by [`MARKS`].
    pub(super) outside: [usize; 3],
    // The names of the held trees with no builder in them whose hand-in runs, then of those whose filing does.
    pub(super) handing_in: Vec<String>,
    pub(super) filing: Vec<String>,
    // The names of those with neither a builder nor such work in them that wait, on a hold, on what their builder's report names or, their
    // question answered, on a builder; then of the rest.
    pub(super) waiting: Vec<String>,
    pub(super) empty: Vec<String>,
    // The task of each of [`Active::empty`], and why nobody works on it ([`why`]).
    pub(super) empty_why: Vec<String>,
    // The names of those whose builder's question to the session has stood for [`ASKING_S`], and of those whose question is younger.
    pub(super) asking: Vec<String>,
    pub(super) asked: Vec<String>,
}

// How long a builder's question to the session stands before the line names its tree, in seconds: the knob [`ASKING_KNOB`], or a GUESS of
// 15 minutes, within which the session's next turn mostly answers it.
// PROCESS: GUESS
// PROCESS: STATUS_SEGMENT_KEPT.asking_not_empty
const ASKING_S: f64 = 15.0 * 60.0;
const ASKING_KNOB: &str = "STATUS_ASKING_S";

// [`ASKING_S`], or the seconds the knob's value `set` gives where it is a number.
pub(super) fn asking_s(set: Option<String>) -> f64 {
    set.and_then(|v| v.trim().parse().ok()).unwrap_or(ASKING_S)
}

// The builders' trees held under `logs`' git common directory whose builder is active at `now`, the processes read under `proc`
// (`/proc`); a runner's builder of a repair the line's phrases name (`named`) is in neither count.
pub(super) fn count(
    (logs, reused): (&Reading, &Reused),
    proc: &Path,
    now: SystemTime,
    named: &BTreeSet<String>,
) -> Active {
    let common = logs.common();
    let mut held: Vec<Tree> = karo_text::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    let mut out = Active::default();
    if held.is_empty() {
        return out;
    }
    let ends: Vec<(PathBuf, Option<f64>)> = held_idle_in(common, proc, &held)
        .into_iter()
        .map(|(t, at)| (t.tree.clone(), karo_os::iso::parse(&at)))
        .collect();
    let ended: Vec<PathBuf> = ends.iter().map(|(t, _)| t.clone()).collect();
    let working: Vec<Tree> = at_work::at_work(common, (&at_work::dirs(proc), now), &held, &ended)
        .into_iter()
        .cloned()
        .collect();
    let readied = briefing::under_way(common);
    held.retain(|t| !working.contains(t));
    let runs = own_work::runs(proc);
    held.retain(|t| {
        match own_work::of(t, &runs) {
            Some(Work::HandIn) => out.handing_in.push(name(t)),
            Some(Work::Filing) => out.filing.push(name(t)),
            None => return true,
        }
        false
    });
    let briefs = pool(common, &["\"brief\""]);
    let stops = stops(common, &held);
    let on_hold = karo_lane::pool_hold::read_at_work(common);
    let idle: Vec<&Tree> = empty(&briefs, now, (&ended, &stops), &held)
        .filter(|t| !t.tasks.iter().any(|x| readied.contains(x)))
        .collect();
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let secs = secs.unwrap_or_default().as_secs_f64();
    let clone = karo_lane_facts::knobs::clone_of(common);
    // a tenth of a making's work, so read for an idle tree alone, and once a minute, the unit a hold is stated in (S3318)
    let off = if idle.is_empty() {
        Vec::new()
    } else {
        let minute = (secs / 60.0).floor().to_string();
        reused.get("early", &minute, || early::standing(common, &clone, secs))
    };
    // PROCESS: STATUS_SEGMENT_KEPT.answered_waits
    let (waiting, empty): (Vec<&Tree>, Vec<&Tree>) = idle
        .into_iter()
        .partition(|t| orphan::on_hold(&on_hold, &off, &briefs, t));
    out.waiting = waiting.into_iter().map(name).collect();
    let bound = asking_s(karo_text::env::opt(ASKING_KNOB));
    // PROCESS: STATUS_SEGMENT_KEPT.asking_not_empty
    for t in empty {
        let end = ends.iter().find(|(e, _)| *e == t.tree);
        let end = end.and_then(|(_, at)| *at);
        match orphan::asked(common, &briefs, t) {
            // PROCESS: STATUS_SEGMENT_KEPT.answered_waits
            Some(_) if end.is_some_and(|e| answered(common, t, e).is_some()) => {
                out.waiting.push(name(t));
            }
            Some(at) if secs - at >= bound => out.asking.push(name(t)),
            Some(_) => out.asked.push(name(t)),
            None => {
                out.empty.push(name(t));
                let stop = end.or_else(|| stop_of(&stops, t));
                out.empty_why.push(why::said(common, &briefs, t, stop));
            }
        }
    }
    let outside = outside(logs, reused, &working);
    // the repair of a light task holds a light tree, and is counted by its mark alone
    let light = |t: &&Tree| t.light() && !outside.iter().any(|(o, ..)| *o == t.tree);
    out.light = working.iter().filter(light).count();
    out.counted = working.len() - out.light - outside.len();
    // PROCESS: STATUS_LINE_SAYS_EACH_ONCE.said_once
    for (i, m) in MARKS.iter().enumerate() {
        out.outside[i] = outside
            .iter()
            .filter(|(_, k, r)| k == m && !named.contains(r) && !readied.contains(r))
            .count();
    }
    out
}

// The name of `t`'s directory, `b1`.
pub(super) fn name(t: &Tree) -> String {
    let name = t.tree.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// The lines of the pool's log under `common` that hold one of `marks`.
fn pool(common: &Path, marks: &[&str]) -> Vec<Value> {
    let log = common.join(karo_text::names::POOL_LOG);
    karo_lane::lane_log::kept::lines_kept(&log, common, marks)
}

// The recorded stop of the last builder of each of `held`, where no brief has followed it. A run-list builder's is here from its stop on;
// `held_idle_in` gives it only once the runner has read it.
fn stops(common: &Path, held: &[Tree]) -> Vec<(PathBuf, f64)> {
    let lines = pool(common, &["\"brief\"", "\"builder-ended\""]);
    held.iter()
        .filter_map(|t| {
            let tree = t.tree.display().to_string();
            let on: Vec<&Value> = lines
                .iter()
                .filter(|l| l["tree"] == tree.as_str())
                .collect();
            let at = hand::ended(&on, t)?;
            Some((t.tree.clone(), karo_os::iso::parse(&at)?))
        })
        .collect()
}

// The stop in `stops` of the builder of `t`.
fn stop_of(stops: &[(PathBuf, f64)], t: &Tree) -> Option<f64> {
    stops.iter().find(|(s, _)| *s == t.tree).map(|(_, at)| *at)
}

// The trees of `idle`, held with no builder at work, that stand empty at `now` by the pool's log's `briefs`: one whose
// builder's end is recorded (`ended`), and any other once its hold, its last brief and its builder's stop (`stops`) are past
// `stopped::GRACE_S`.
// PROCESS: STATUS_SEGMENT_KEPT.empty_says_why
fn empty<'a>(
    briefs: &'a [Value],
    now: SystemTime,
    (ended, stops): (&'a [PathBuf], &'a [(PathBuf, f64)]),
    idle: &'a [Tree],
) -> impl Iterator<Item = &'a Tree> {
    let secs = now.duration_since(SystemTime::UNIX_EPOCH);
    let since = secs.unwrap_or_default().as_secs_f64() - stopped::GRACE_S;
    let recent = move |utc: &str| karo_os::iso::parse(utc).is_some_and(|at| at > since);
    idle.iter().filter(move |t| {
        let tree = t.tree.display().to_string();
        let mut own = briefs.iter().rev().filter(|l| l["tree"] == tree.as_str());
        let started = own.next().and_then(|l| l["utc"].as_str());
        let stopped = stop_of(stops, t).is_some_and(|at| at > since);
        ended.contains(&t.tree) || !(stopped || recent(&t.since) || started.is_some_and(recent))
    })
}
