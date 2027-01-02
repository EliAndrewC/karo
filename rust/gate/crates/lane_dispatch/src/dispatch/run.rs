// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// The pool's builders started by the lane's runner. Where the clone's `run-dispatch` knob is `runner`
// (`karo_lane::tiers::run_dispatches`), the runner itself hands a freed tree the next task, as it starts its fix-up builders
// ([`super::builder`]). Otherwise every builder's end, even one that owes nothing, would wake the coordinating session just to hand
// its tree the next task, and each wake re-reads the whole session.
//
// WHICH TASKS: the run list's where one stands (`make pool-run`). With none, every pick of the policy's
// ranking, under a stand-in for a list (`karo_lane::pool_hold::run::dispatching`), save a research task, whose session is started in a
// pages tree by the project's own program ([`crate::project_work`]). "The run list" below is either.
//
// WHICH RUNNER: promotion's ([`with_beside_as`]). Where two projects are worked it is the factory's, for both ([`other`]).
// Validation can be held or switched off for days, and starting builders is no part of putting work on main.
//
// NONE WITHOUT ROOM IN MEMORY ([`room`]): asked before each start, for it and every start under way beside it, whose builders the
// figures do not show yet ([`several`]). An end whose task would be briefed again is left unread until
// there is room, since an end is read once, and refused for want of memory its task would then be no one's to brief.
//
// - The pick is `make builder-next`'s as a free tree would be offered it ([`pick`]). It is the walk the pool-idle Stop and the
//   watchdog ask (`crate::offer::free_verdict`), so the memory line, the count and the overlaps refuse a task there first.
// - Its `make builder-brief` is run as an ordinary brief, with no `KARO_LANE_AGENT`, so it is held to the same tree, memory and
//   count checks as the session's ([`super::builder::brief_as`]).
// - A headless builder is started in the tree the block names, on the block and the task ([`prompt`]), its marker
//   `run-<feature>-<task>` ([`marker`]). One `run-dispatch` `move` line records it.
//
// The coordinator is woken only for what it owes ([`ended`], [`landed`], a sweep that panics, [`beside`]):
//
// - A run builder's end is read from its report file ([`report_of`]). One that handed in, or stopped before building, and asks
//   the session nothing ([`owes`]) writes an `owed` line marked [`INFO`], which wakes no one and stands in the log alone.
//   Its notes (`NOTE:`, [`notes`]) go on that line. Anything else - a FOR THE SESSION item that asks, no hand-in, no report -
//   writes one that wakes, naming the report or the output.
// - A brief refused, or a builder that did not start, is written [`INFO`]: the runner tries it again itself ([`next`]).
// - Every listed task, and every follow-up joined, being ticked is said once for `develop` and once for `origin/main`
//   ([`landed`]); only the standing list's landing on `develop` wakes. A withdrawn task counts as settled, since `make
//   task-withdraw` ticks its box.
//
// The session may still run `make builder-brief` by hand: that takes the tree first, and the runner's pick passes the task over
// as in flight. While this runner lives the session is not offered the runner's picks: `make builder-next`, the pool-idle Stop,
// `make lane-wait`'s offer and the watchdog pass over each listed task it would brief
// (`karo_queue::builder_queue::policy::run::runners`), where [`pick`] walks as the runner (`free_verdict`, `runner_walk_in`).
//
// A refused task is held back ([`held_back`]), the walk going on to the next listed one, for [`RETRY_S`], or until `staging` or
// the coordinator's `HEAD` moves ([`heads`]), which may have cleared the cause. Without the hold one refused brief would stay the
// walk's pick and leave every free tree idle. Its refusals write their move alone until it has been refused past
// [`refused::FREE_S`]. Each sweep briefs listed tasks, several at once ([`several`]), until a brief is refused or no free tree, count or
// pick is left.
//
// The sweeps run beside the batch step, every poll, its ends and its handouts each on a thread of their own ([`with_beside`]).
// Run after the step, they would wait out a gate's minutes, for which the step holds the runner's loop.
//
// A run builder that ends owing the session, its task still holding its tree with the work uncommitted (a BLOCKED review, its
// context cap), is briefed again there on a RESUME line ([`resume`]), its end then waking no one unless it left neither a report nor a
// handoff ([`handed_off`]), up to [`RESUMES`] times. Past
// them a fresh reviewer decides each restart ([`restart`]). The walk never offers a held tree's task, so without this it would
// wait for a brief by hand.
//
// DECISION: the knob's default is `session`, set before any live run had measured this kind of dispatch, and the heads that move
// release a back-off at once (unmeasured); a refusal for memory clears with no commit, so it waits the minute.

use std::path::{Path, PathBuf};
use std::time::Instant;

use karo_lane::lane_wake::heartbeat::SHOWN;
use karo_lane::lane_wake::silent::repair_of;
use karo_lane::lane_wake::INFO;
use karo_lane::pool_hold::run::Run;
use karo_lane_facts::agent;
use karo_queue::builder_queue::{policy, Idle, Verdict};
use karo_queue::handout::idle::stopped::{Stopped, PUT_OFF, UNSTARTED};
use serde_json::{json, Value};

use super::builder::{brief_as, command, FIELD};
use super::reap::not_before;
use super::{effort, model, outputs};
use crate::{log, moves};

// The move a run-list dispatch logs; `make builder-brief` refuses a hand brief of its task while its builder lives.
pub const DISPATCHED: &str = karo_gate_task_base::run_held::DISPATCHED;
// The move a run-list builder's end logs, once.
pub const ENDED: &str = karo_gate_task_base::run_held::ENDED;
// The move a refused brief or a failed start logs: that task is held back for a while under that run list ([`held_back`]).
pub const REFUSED: &str = karo_queue::builder_queue::policy::run::RUNNER_REFUSED;
// The move the run list's landing logs, once a branch.
pub const LANDED: &str = "run-landed";
// The move recording a run list's names as a sweep saw them.
pub const LISTED: &str = "run-listed";
// The `why` of the `owed` lines this module writes.
pub const WHY: &str = "run";
// The branches the run list's landing is said on, in order.
// NAMES MAIN: reads main beside staging or develop
pub static BRANCHES: karo_project::Kept<[&str; 2]> = karo_project::Kept::new(|| {
    [
        karo_project::text("{branches.develop}"),
        karo_project::text("origin/{branches.main}"),
    ]
});
// GUESS knob (`LANE_RUN_RETRY_S`): how long a refused run-list task is held back before its brief is tried again, where [`heads`]
// have not moved. A minute runs a refused `make builder-brief` once in twelve polls and not at every one, and still asks a
// refusal for memory again well inside a builder's minutes.
// PROCESS: GUESS
pub const RETRY_S: f64 = 60.0;

// GUESS knob ([`resume`]): how many times the runner briefs a run-list task again in the tree it still holds after its builder
// stopped there with the work uncommitted, unreviewed; past it each restart is a reviewer's to decide ([`restart`]). The two
// stopped tasks it was set from each needed one fresh builder.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub const RESUMES: usize = karo_queue::handout::idle::stopped::RESUMES;

// The marker a run-list builder carries (`KARO_LANE_AGENT`), from its task's name: `477 T416` -> `run-477-T416`, a repair's by its
// repair alone, `477 T455 (repair r492)` -> `run-477-r492`. The marker names the builder's output file, and a repair of many
// tasks that named them all would pass the file system's 255 bytes for a name, so its builder could not start.
#[must_use]
pub fn marker(name: &str) -> String {
    let mut words = name.split_whitespace();
    let feature = words.next().unwrap_or_default();
    let rest: Vec<&str> = words.collect();
    match rest.iter().position(|w| *w == "(repair") {
        Some(i) => {
            let repair = rest.get(i + 1).map_or("", |r| r.trim_end_matches(')'));
            format!("run-{feature}-{repair}")
        }
        None => format!("run-{feature}-{}", rest.join("-")),
    }
}

// The run-list builder's prompt: the block, then its task.
#[must_use]
pub fn prompt(block: &str, name: &str) -> String {
    format!(
        "{}\nTHE TASK: {name}, the run list's next task, started headless by the lane's runner (477 T416): no session reads your final message - your report file is the record. Its FOR THE SESSION field wakes the coordinator unless it is `nothing owed`, `none`, or `NOTE:` and `RUNNER:` items alone, as does an end with nothing handed in or no report.\n",
        block.trim_end()
    )
}

// The report file the block's REPORT line names (`<git common dir>/karo-reports/<file>.md`), under `common`.
#[must_use]
pub fn report_of(common: &Path, block: &str) -> Option<PathBuf> {
    let line = block.lines().find(|l| l.starts_with("REPORT"))?;
    let at = line.find("karo-reports/")? + "karo-reports/".len();
    let file = line[at..].split_whitespace().next()?;
    let file = file.trim_end_matches(|c: char| !c.is_alphanumeric());
    let file = if Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    {
        file.to_owned()
    } else {
        format!("{file}.md")
    };
    Some(common.join("karo-reports").join(file))
}

// The `owed` line of the module, waking (`info` false) or not, and its `move` line, at `now`; the lines written.
fn said(common: &Path, now: &str, owed: &Value, mv: &Value) -> Vec<Value> {
    let first = log::written(common, now, "owed", owed);
    let then = first
        .is_some()
        .then(|| log::written(common, now, moves::MOVE, mv));
    first.into_iter().chain(then.flatten()).collect()
}

// The [`DISPATCHED`] moves of `lines` no [`ENDED`] move answers (by its output file).
fn open(lines: &[Value]) -> Vec<&Value> {
    unanswered(lines, DISPATCHED, ENDED)
}

// The `asked` moves of `lines` that no `answer` move answers, by the output file both name. The answers are gathered in one pass: the
// runner asks this several times a poll, and a search of the whole log for each move asked cost it seconds a time, more as the log grew.
fn unanswered<'a>(lines: &'a [Value], asked: &str, answer: &str) -> Vec<&'a Value> {
    let is = |l: &&Value, m: &str| l["event"] == moves::MOVE && l["move"] == m;
    let answered: std::collections::HashSet<Option<&str>> = lines
        .iter()
        .filter(|l| is(l, answer))
        .map(|l| l["agent_log"].as_str())
        .collect();
    lines
        .iter()
        .filter(|l| is(l, asked) && !answered.contains(&l["agent_log"].as_str()))
        .collect()
}

// Whether a run-list builder the runner started, or a reviewer of a restart, still lives (`proc`, the `/proc` read): the runner's
// idle clock holds while one does, so its end is read (`runner::work`).
#[must_use]
pub fn in_flight(common: &Path, proc: &Path) -> bool {
    let lines = log::read(common);
    open(&lines).iter().any(|d| lives(proc, d))
        || restart::in_flight(&lines, proc)
        || misses::in_flight(&lines, proc)
        || complaints::in_flight(&lines, proc)
        || pace::in_flight(&lines, proc)
        || review::in_flight(&lines, proc)
        || step_readers::in_flight(&lines, proc)
        || crate::spec_cycle::sweep::in_flight(common, proc)
}

// Whether the builder of dispatch line `d` lives.
fn lives(proc: &Path, d: &Value) -> bool {
    let marker = d["marker"].as_str().unwrap_or_default();
    agent::lives(proc, d["pid"].as_u64().unwrap_or(0), marker)
}

// The end (see the module's comment): each run-list builder the runner started whose process no longer lives (`proc`) is read
// from its report at `now`, with one `owed` line, waking only where [`owes`] says so or where an earlier builder of the same
// repair also ended with it still open, and one [`ENDED`] move. One that owes and stopped in the tree its task still holds is
// briefed again there ([`resume::again`]; `env` names the program), its line then waking no one; its end is read only once there is
// [`room`]. Returns the lines written.
#[must_use]
pub fn ended(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    ended_until((common, env), now, proc, &|| false)
}

// [`ended`] until `stopping`, asked before each builder read: one left unread is read by the next runner's first sweep.
fn ended_until(
    (common, env): (&Path, &dyn Fn(&str) -> Option<String>),
    now: &str,
    proc: &Path,
    stopping: &dyn Fn() -> bool,
) -> Vec<Value> {
    let lines = log::read(common);
    let at = restart::At { common, env, now };
    let mut made = Vec::new();
    let mut entries: Option<Vec<String>> = None;
    for d in open(&lines).into_iter().filter(|d| !lives(proc, d)) {
        // reading one may brief it again, a minute the runner's restart would wait
        if stopping() {
            break;
        }
        // one the session stopped owes nothing, and is neither briefed again nor reviewed
        if let Some(s) = stop::of(&lines, d) {
            let (fields, mv) = stop::end(d, s);
            made.extend(said(common, now, &fields, &mv));
        } else if let Some(went) = switched::resumed(at, d) {
            made.extend(went);
        } else if let Some(end) = End::read(at, (&lines, d), &mut entries) {
            made.extend(end.told(at, &lines));
        }
    }
    made
}

// What an end owes whose builder was cut short ([`early::cut_short`]) and asked the session nothing.
const CUT_SHORT: &str = "it was stopped with its work unfinished and nothing awaited";

// A run-list builder's end as its report is read, before its task is briefed again.
struct End<'a> {
    d: &'a Value,
    name: &'a str,
    // the builder's output
    out: &'a str,
    report: String,
    text: Option<String>,
    owed: Option<String>,
    // its project has no agent file for it
    agentless: bool,
    // the repair it was for, still open, with nothing handed in; and that repair's ends of this kind before it
    empty: Option<&'a str>,
    before: usize,
    // given to a Rust builder
    turned: bool,
    // held off, and what came of its tree
    early: bool,
    freed: String,
}

impl<'a> End<'a> {
    // The end of the builder `d`, what the runner can do itself done; None where it is left unread for the next sweep. `entries` are the
    // repairs still open, read at the first need.
    fn read(
        at: restart::At<'_>,
        (lines, d): (&[Value], &'a Value),
        entries: &mut Option<Vec<String>>,
    ) -> Option<Self> {
        let restart::At { common, env, now } = at;
        let name = d["task"].as_str().unwrap_or_default();
        let report = d["report"].as_str().unwrap_or_default().to_owned();
        // a report written before this builder started is another's of the same name, never its own
        let stale = super::reap::written(&report).is_some_and(|t| !not_before(t, started_at(d)));
        let text = (!report.is_empty() && !stale)
            .then(|| std::fs::read_to_string(&report).ok())
            .flatten();
        let mut owed = if stale {
            Some(STALE.to_owned())
        } else {
            owes(text.as_deref())
        };
        // a builder its project has no agent file for never began, and none started again would: told as that, its tree kept, so that the
        // task is not picked again either (S3351)
        let agentless = owed.as_ref().and_then(|_| agentless::of(common, d));
        if agentless.is_some() {
            owed.clone_from(&agentless);
        }
        // what it owes may start a builder again, or its reviewer: left unread, so that the next sweep asks again
        if owed.is_some() && !room(common, env) {
            return None;
        }
        let (empty, before) = emptied(common, lines, name, entries);
        // what the runner can do itself it does, once, now that the end is to be read; a repair with nothing handed in is not done,
        // so of its steps only the one that gives it to a Rust builder is taken, and it is then no empty end
        let mut turned = false;
        if owed.is_some() && text.is_some() {
            let read = (text.as_deref(), empty.is_some());
            (owed, turned) = steps::taken(common, env, now, d, read);
        }
        // held off, not briefed again at once; one now a Rust builder's is offered at once, and one cut short is owed another
        let cut = !turned && early::cut_short(at, d, text.as_deref());
        if cut && owed.is_none() {
            owed = Some(CUT_SHORT.to_owned());
        }
        let early = !turned && !cut && early::held(common, d, text.as_deref());
        // one held off that asks nothing is left to its hold: its end wakes no one; an estimate is asked wherever the report says it
        let estimate = text.as_deref().filter(|_| early).and_then(asks::estimate);
        let quiet = early && estimate.is_none();
        owed = owed.filter(|_| !(quiet && text.as_deref().is_some_and(asks::nothing_asked)));
        // the tree is asked, not the report: one with nothing changed goes back though its end still asks the session something (S3194)
        // PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
        // a repair that waits for an estimate is briefed again in its tree by `stopped`, so it keeps it
        let waits_there = estimate.is_some() && repair_of(name).is_some();
        let freed = if early && !waits_there {
            early::freed(common, now, d)
        } else {
            String::new()
        };
        if let Some(suites) = estimate.filter(|_| freed.is_empty()) {
            owed = owed.map(|o| format!("{o}; held off till make expected-suites SUITE=\"{suites}\" is run in its tree, then the runner briefs it again there"));
        }
        Some(Self {
            d,
            name,
            out: d["agent_log"].as_str().unwrap_or_default(),
            report,
            text,
            owed,
            agentless: agentless.is_some(),
            empty: empty.filter(|_| !turned),
            before,
            turned,
            early,
            freed,
        })
    }

    // The task briefed again where its end owes that, and the end written to the log: the lines made.
    fn told(mut self, at: restart::At<'_>, lines: &[Value]) -> Vec<Value> {
        let restart::At { common, env, now } = at;
        let again = match self.owed {
            Some(_) if !self.early && !self.agentless => {
                resume::again(common, env, now, (lines, self.d), self.text.as_deref())
            }
            _ => resume::Again::No,
        };
        let (rebriefed, note) = again.said();
        if let resume::Again::Started(_, kept) = &again {
            self.report.clone_from(kept);
        }
        // the handoff of one a builder or a reviewer took on
        let left = rebriefed.then(|| handed_off::left(at, self.d)).flatten();
        let lost = rebriefed && left.is_none() && self.text.is_none();
        self.owed = self.owed.map(|o| {
            let o = if rebriefed {
                handed_off::words(o, left.as_deref(), lost)
            } else {
                o
            };
            format!("{o}{note}")
        });
        let line = self.line(lines);
        let mut fields = json!({"why": WHY, "task": self.name, "line": line});
        if !self.stalled() && (self.owed.is_none() || rebriefed) {
            fields[INFO] = json!(true);
            // its successor reads the handoff, so the end is marked as shown too
            if left.is_some() {
                fields[SHOWN] = json!(true);
            }
        }
        let mut mv = json!({"move": ENDED, "task": self.name, "agent_log": self.out, "owes": self.owed.is_some()});
        if let Some(r) = self.empty {
            mv["empty"] = json!(r);
        }
        // outside the designated work it wakes no one, and is briefed again once that is over
        if matches!(again, resume::Again::PutOff) {
            fields[INFO] = json!(true);
            mv[PUT_OFF] = json!(true);
        }
        // its brief was refused: `stopped` tries it again at each look (S2747)
        if matches!(again, resume::Again::Unstarted(_)) {
            mv[UNSTARTED] = json!(true);
        }
        said(common, now, &fields, &mv)
    }

    // Whether it is a further empty end of one repair.
    const fn stalled(&self) -> bool {
        self.empty.is_some() && self.before > 0
    }

    // The line that tells of the end.
    fn line(&self, lines: &[Value]) -> String {
        let Self {
            name,
            report,
            out,
            freed,
            ..
        } = self;
        let reaped = report::reaped(lines, out);
        let tree = self.d[FIELD].as_str().unwrap_or_default();
        let noted =
            notes(self.text.as_deref()).map_or_else(String::new, |n| format!(", noted: {n}"));
        match (&self.owed, self.empty) {
            // the second empty end of one repair is a stall, said whatever this end's report says
            (_, Some(r)) if self.stalled() => format!(
                "lane: STALLED - the runner's builders of {name} ended {} times with repair {r} still open - nothing handed in (this end: {}; its report {report}; {}; its tree {tree}{reaped}); the runner briefs it again each time: read the reports, then mend it, brief it by hand or close it (make repair-moot R={r} REASON=)",
                self.before + 1,
                self.owed.as_deref().unwrap_or("it said it handed in, nothing owed"),
                outputs(out)
            ),
            (None, Some(r)) => format!("lane: the runner's run-list builder for {name} said it handed in, nothing owed, but its repair {r} is still open - nothing handed in (its report {report}{reaped})"),
            (None, None) if self.turned => format!("lane: the runner's run-list builder for {name} gave it to a Rust builder, nothing owed{noted} (its report {report}{reaped})"),
            (None, None) if self.early => format!("lane: the runner's run-list builder for {name} stopped and its task is held off (make pool-hold lists it){freed}, nothing owed{noted} (its report {report}{reaped})"),
            (None, None) => format!("lane: the runner's run-list builder for {name} handed in, nothing owed{noted} (its report {report}{reaped})"),
            (Some(o), _) => format!(
                "lane: the runner's run-list builder for {name} ended - {o} (its report {report}; {}; its tree {tree}{freed}{reaped})",
                outputs(out)
            ),
        }
    }
}

// The repair the task `name` is for where it is still open, its builder then having handed nothing in whatever its report says, and how
// many of that repair's builders ended so before it.
fn emptied<'a>(
    common: &Path,
    lines: &[Value],
    name: &'a str,
    entries: &mut Option<Vec<String>>,
) -> (Option<&'a str>, usize) {
    let empty = repair_of(name).filter(|r| {
        entries
            .get_or_insert_with(|| {
                karo_queue::builder_queue::repairs::open(common)
                    .into_iter()
                    .map(|e| e.id)
                    .collect()
            })
            .iter()
            .any(|e| e == r)
    });
    let before = empty.map_or(0, |r| {
        lines
            .iter()
            .filter(|l| l["event"] == moves::MOVE && l["move"] == ENDED && l["empty"] == r)
            .count()
    });
    (empty, before)
}

// What a run builder's end owes where its report file was written before it started.
pub const STALE: &str = "its report predates its start, another builder's of the same name, so it wrote none of its own";

// When the builder of dispatch line `d` started, in epoch seconds: its line's `utc`, or where it was
// resumed on another account when it first began, so that the report it wrote before is its own; 0 where unread.
fn started_at(d: &Value) -> f64 {
    d[switched::BEGAN]
        .as_str()
        .or_else(|| d["utc"].as_str())
        .and_then(karo_os::iso::parse)
        .unwrap_or(0.0)
}

// Why a run-list builder whose report is written is reaped, its `reap` move's `why`.
pub const REPORTED: &str = "its report is written";
// Why a run-list builder whose task was withdrawn in its tree is reaped with no grace, its `reap` move's `why`.
pub const WITHDRAWN: &str = "its task is withdrawn";

// The words a run-list builder's end line adds where the runner ended it ([`outlived`]).
pub const ENDED_BY_RUNNER: &str = "its process outlived its report and the runner ended it";

// The reap of a run-list builder that outlives its report, as `super::reap` reaps the lane's own agents. A Stop hook on the host
// can hold such a builder open for hours, its tree held and its end never read. Each builder the runner started ([`open`]) that
// still lives (`proc`) and whose report file is written, or whose output holds its final message (`super::reap::ran_out`), is
// ended by `super::reap::Sweep::end` past `grace` after the later of that write and its output's, its `reap` moves keyed by its
// output file. Its end is then read by [`ended`], whose line says so ([`ENDED_BY_RUNNER`]).
//
// A report counts only where its builder is finished ([`report`]: handed in, or it says it stops); any other is a draft. A live
// `make` of the builder's own holds the end up to a bound, past which the two are ended. One whose task was withdrawn in its tree
// since its start (a `withdrawn` line of the pool's log) and whose report is written is ended with no grace ([`WITHDRAWN`]), so
// that the handout does not take its tree while it lives. Returns the move lines written.
// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it
#[must_use]
pub fn outlived(common: &Path, now: &str, proc: &Path, grace: f64) -> Vec<Value> {
    let Some(clock) = karo_os::iso::parse(now) else {
        return Vec::new();
    };
    let lines = log::read(common);
    let reaped: Vec<&Value> = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == super::reap::REAP)
        .collect();
    let sweep = super::reap::Sweep {
        common,
        now,
        clock,
        proc,
        grace,
        reaped: &reaped,
    };
    // a builder whose task is withdrawn in its tree and whose report is written is ended with no grace
    let at_once = super::reap::Sweep {
        grace: 0.0,
        ..sweep
    };
    let pool = withdrawals(common);
    let mut made = Vec::new();
    let live = open(&lines)
        .into_iter()
        .filter(|d| lives(proc, d))
        .filter_map(|d| Some((u32::try_from(d["pid"].as_u64()?).ok()?, d)));
    for (pid, d) in live {
        let out = d["agent_log"].as_str().unwrap_or_default();
        let path = d["report"].as_str().unwrap_or_default();
        // a report older than its builder's start is another's, and would have a builder at work ended by it
        let reported = super::reap::written(path).filter(|t| not_before(*t, started_at(d)));
        if let (Some(r), Some(w)) = (reported, withdrawn_at(&pool, d)) {
            made.extend(at_once.end(pid, (r.max(w), WITHDRAWN), out, ("agent_log", out)));
            continue;
        }
        let checks = reported.map(|_| report::checking(proc, d, clock));
        let written = reported.and_then(|t| {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            match checks? {
                report::Checking::Waits => None,
                _ if report::finished(&log::pool(common), d, &text) => Some((t, REPORTED)),
                report::Checking::Overdue => Some((t, report::OVERDUE)),
                report::Checking::No => None,
            }
        });
        let Some(done) =
            written.or_else(|| super::reap::ran_out(d).map(|t| (t, super::reap::RAN_OUT)))
        else {
            continue;
        };
        let end = sweep.end(pid, done, out, ("agent_log", out));
        if end.is_some() && checks == Some(report::Checking::Overdue) {
            report::end_checks(proc, d);
        }
        made.extend(end);
    }
    made
}

// The `withdrawn` lines of the pool's log under `common` (`make builder-done ALREADY_BUILT=`'s, the task crate's
// `builder_done/withdrawn.rs`).
fn withdrawals(common: &Path) -> Vec<Value> {
    let mut lines = karo_lane::lane_log::kept::pool_lines(common, &["\"withdrawn\""]);
    lines.retain(|l| l["event"] == "withdrawn");
    lines
}

// When the task of dispatch line `d` was withdrawn in its tree, in epoch seconds: the last of `pool`'s withdrawals there since
// the builder started, of its own task ([`report::of_task`]); none where none was.
fn withdrawn_at(pool: &[Value], d: &Value) -> Option<f64> {
    let start = started_at(d);
    pool.iter()
        .filter(|l| l["tree"] == d[FIELD] && report::of_task(l, d))
        .filter_map(|l| l["utc"].as_str().and_then(karo_os::iso::parse))
        .filter(|t| *t >= start)
        .reduce(f64::max)
}

// The run list's sweep at `now`: its [`ends`], then its [`handouts`], as a test asks them one after the other; the lines written.
#[must_use]
pub fn sweep(common: &Path, env: Env<'_>, now: &str, proc: &Path) -> Vec<Value> {
    let mut made = ends(common, env, now, proc);
    made.extend(handouts(common, env, now));
    made
}

// The ends ([`with_beside`]'s first thread) at `now`. First, whatever the knobs say, each of the runner's builders whose final message
// stands is ended (`super::finished`), and each whose key ran out of credit, what follows a repair builder's end is done (`moves::ended`)
// and the GM's corrections are answered or filed ([`misses`]) and his complaints carried on ([`complaints`]), and the look at finished
// tasks taken and read ([`pace`]). Then, where the `run-dispatch` knob is `runner`, each builder that outlives its report is ended
// ([`outlived`]) and each ended builder read, one that owes briefed again. `proc` is `/proc`; `env` names the programs, the home of the
// transcripts and the graces.
#[must_use]
pub fn ends(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    ends_until((common, env), now, proc, &|| false)
}

// [`ends`] until `stopping`, asked between its steps, as [`handouts_until`]'s are: a runner that a landing moved waits for no whole sweep.
// Every step reads the logs anew, so the next runner's first sweep takes up what was left.
#[must_use]
pub fn ends_until(
    (common, env): (&Path, &dyn Fn(&str) -> Option<String>),
    now: &str,
    proc: &Path,
    stopping: &dyn Fn() -> bool,
) -> Vec<Value> {
    use super::finished;
    let home = PathBuf::from(env("HOME").unwrap_or_default());
    let stood = crate::locks::knob(env, finished::KNOB, finished::FINAL_S);
    let stood = stood.unwrap_or(finished::FINAL_S);
    let at = || restart::At { common, env, now };
    let run = || karo_lane::tiers::run_dispatches(common);
    let steps: [&dyn Fn() -> Vec<Value>; 14] = [
        &|| finished::reap(common, now, proc, &home, stood),
        // one whose key ran out, held open by a run of its own, is ended, so that the steps below resume it
        &|| finished::refused::end(at(), proc),
        &|| moves::ended(common, env, now, proc),
        // the GM's corrections, whose two days run whatever the knob says
        &|| misses::sweep(at(), proc),
        // and what they complained of, whose number is taken again whatever the knob says
        &|| complaints::sweep(at(), proc),
        // and the look at finished tasks, which shows what slows the builders
        &|| pace::sweep(at(), proc),
        // and the daily review of where the time went
        &|| review::sweep(at(), proc),
        // and the features held to the price the GM was told
        &|| priced::sweep(at()),
        // and the readers of the builders' steps that landed on staging, whose verdicts promotion would else wait for
        &|| step_readers::sweep(at(), proc),
        // and the spec cycles asked for, which run whatever the knob says
        &|| crate::spec_cycle::sweep::sweep(at(), proc),
        // and the settings' trials whose hours have passed
        &|| trials::sweep(at()).into_iter().collect(),
        &|| {
            run()
                .then(|| outlived(common, now, proc, super::reap::grace(env)))
                .unwrap_or_default()
        },
        // the restart reviews asked before this sweep are read first, then the ends that ask new ones
        &|| {
            (run() && room(common, env))
                .then(|| restart::sweep(at(), proc))
                .unwrap_or_default()
        },
        &|| {
            run()
                .then(|| ended_until((common, env), now, proc, stopping))
                .unwrap_or_default()
        },
    ];
    let mut made = Vec::new();
    for step in steps {
        if stopping() {
            break;
        }
        made.extend(step());
    }
    made
}

// The handouts ([`with_beside`]'s second thread) at `now`. First, whatever `run-dispatch` says, the correctness tier's repairs that
// memory held back are briefed (`super::builder::tier::unheld`), ahead of any pick. At `session` the work run out is then said
// ([`spent::by_session`]), and no more. Where that knob is `runner`,
// the listed tasks are dispatched ([`dispatch_all`]). One whose builder's end is not read yet ([`open`]) is left to the [`ends`], which
// may brief it again. The [`tells`] are made first, as a test asks them one after the other.
#[must_use]
pub fn handouts(common: &Path, env: Env<'_>, now: &str) -> Vec<Value> {
    let mut made = tells(common, env, now, &|| false);
    made.extend(handouts_until(common, env, now, &|| false));
    made
}

// What no builder's start waits for, on a thread of its own ([`with_beside`]): the landing said, and what the project runs
// beside the builders swept. Ahead of the picks these two held every free builder's place for 21 s a pass, research switched off (S2641, 2026-12-28).
#[must_use]
pub fn tells(common: &Path, env: Env<'_>, now: &str, stopping: &dyn Fn() -> bool) -> Vec<Value> {
    if !karo_lane::tiers::run_dispatches(common) {
        return Vec::new();
    }
    let mut made = landed(common, now);
    made.extend(crate::project_work::sweep(common, env, now, stopping));
    made
}

// [`handouts`] until `stopping`, asked before each brief: the runner goes on as a moved tool only once its sweeps end ([`beside`]).
#[must_use]
pub fn handouts_until(
    common: &Path,
    env: Env<'_>,
    now: &str,
    stopping: &dyn Fn() -> bool,
) -> Vec<Value> {
    handed(common, env, now, stopping, None).0
}

// The sweep's starts beyond its own places: one for each of the other project's `builders`, where there is one (`paired`).
fn theirs(paired: bool, builders: usize) -> usize {
    if paired {
        builders
    } else {
        0
    }
}

// [`handouts_until`] with at most `bound` starts, and why it began no more: a sweep of one start is another project's scheduler's
// ([`other::one`]), which sees to the next itself.
fn handed(
    common: &Path,
    env: Env<'_>,
    now: &str,
    stopping: &dyn Fn() -> bool,
    bound: Option<usize>,
) -> (Vec<Value>, String) {
    // develop's shared tools that do not build open one repair, ahead of the picks below; a look that fails is made again next time
    let _ = tools_red::look(common, env, now);
    landing::designation_kept(common, env, now);
    let mut made = super::builder::tier::unheld(common, env);
    if !karo_lane::tiers::run_dispatches(common) {
        // the work runs out whoever starts the builders, and the session is asked of the GM's goals then
        made.extend(spent::by_session(
            common,
            now,
            soft_cap::passes(common, env),
        ));
        return (
            made,
            "its runner starts no builders (run-dispatch)".to_owned(),
        );
    }
    // the picks and the notices after them read one ranking: each notice that made its own held the next pass back by seconds
    let _one = policy::sweep::Sweep::begin();
    let retry_s = crate::locks::knob(env, "LANE_RUN_RETRY_S", RETRY_S).unwrap_or(RETRY_S);
    made.extend(soft_cap::at_cap(common, env, now));
    // a soft cap's pause holds none of the runner's builders on an API key with budget left
    let keyed = soft_cap::passes(common, env);
    if let Some(why) = karo_lane::lane_hold::winding(common) {
        // a wait that can never end is a fault under a pause or a wind-down too
        made.extend(never::said(common, now));
        made.extend(empty::said(common, now, (&why, 0, &[]), keyed));
        return (made, why);
    }
    made.extend(room_said(common, env, now));
    let (began, swept) = (karo_os::iso::parse(now).unwrap_or(0.0), Instant::now());
    // the places whose trees are made as they are first taken too, the light builders' and those a raised count gives
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    let most = karo_text::builder_pool::read(common).len().max(builders)
        + karo_lane::tiers::lights(common);
    let pair = karo_lane::pair::of(common);
    let theirs = theirs(pair.is_some(), builders);
    let other = other::Other::of(common, pair, env, (now, retry_s), stopping);
    let filled = several::fill(
        common,
        env,
        (now, retry_s),
        &|back, under| {
            if stopping() {
                return None;
            }
            // a stopped builder's task is briefed again before any new pick, looked for at each: a pass runs for minutes
            let secs = began + swept.elapsed().as_secs_f64();
            // the stopped builders and the logs are asked by several of the pick's steps, and read once for them all
            let _memo = karo_queue::builder_queue::memo::Scope::begin();
            stopped::pick(common, (back, under), (secs, retry_s), keyed)
                .or_else(|| {
                    picked::pick_beside(common, &[back, &unread(common)].concat(), under, keyed)
                })
                // a pick takes up to half a minute, and its brief as long again
                .filter(|_| !stopping())
        },
        (bound.unwrap_or(most + theirs), other),
    );
    made.extend(filled.made);
    if stopping() {
        return (made, filled.why);
    }
    let lights = karo_lane::tiers::lights(common);
    let left = (filled.why.as_str(), filled.open);
    // what no start waits for, each given whether the sweep wrote a line so far
    let notices: [&dyn Fn(bool) -> Vec<Value>; 8] = [
        &|_| never::said(common, now),
        // a listed or designated task the brief refuses as built, passed over by the walk, is said once
        &|moved| built::said(common, now, moved),
        // before the notices for the GM, which wait for the check it asks; a sweep of one start too, the only one the other project worked has
        &|_| spent::said(common, now, left, keyed),
        // what is left to start is read once the free trees are filled
        &|_| dry::said(common, now, lights, keyed),
        &|moved| short::said(common, now, (lights, keyed), moved),
        &|_| wishes::said(common, now, keyed),
        // a listed or designated task the ranking sets aside for its size, which no brief of the runner's reaches
        &|moved| sized::said(common, now, moved),
        // and the places still empty, with why the sweep began no more
        &|_| {
            let all = bound
                .is_none()
                .then(|| empty::said(common, now, (left.0, left.1, &filled.back), keyed));
            all.unwrap_or_default()
        },
    ];
    for notice in notices {
        // a place that came free since the last pick is filled first, by the next pass, which says what is left here
        if several::freed(common, &filled.seen) {
            break;
        }
        made.extend(notice(!made.is_empty()));
    }
    (made, filled.why)
}

// The cgroup [`room`] reads in place of the container's own, named by a test alone.
pub const CGROUP: &str = "LANE_RUN_CGROUP";

// Whether the container has room in memory for one more builder (`karo_gate_memory::mem_limit::start_room`), by the figures the clone of
// `common` records (`karo_lane::tiers::start_room`), read at each ask. Its cgroup is read in the gate's own program alone, or a test
// would pass or fail by what else the machine does.
#[must_use]
pub fn room(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    room_for(common, env, 1)
}

// [`room`] for `builders` more: the one about to start and those under way beside it, whose memory the figures do not show yet.
fn room_for(common: &Path, env: &dyn Fn(&str) -> Option<String>, builders: usize) -> bool {
    // PROCESS: `COVERAGE_FLOOR_FULL.own_lines_own_tests`: chosen on values, since a closure only the gate's own program runs is reached by no test
    let gates = crate::gate::exe().is_some();
    let cgroup = crate::dispatch::in_program(env(CGROUP), gates, "/sys/fs/cgroup");
    cgroup.is_none_or(|c| {
        let (mib, stall_pct) = karo_lane::tiers::start_room(common);
        let asks = mib.saturating_mul(builders as u64);
        karo_gate_memory::mem_limit::start_room(Path::new(&c), (asks, stall_pct))
    })
}

// The moves the lane's log takes as memory begins to refuse the starts and as it ends, to be set beside the tasks handed in.
pub const NO_ROOM: &str = "run-no-room";
pub const ROOM: &str = "run-room";

// One of those moves at `now` where [`room`] is no longer what the last of them said; the line written.
fn room_said(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Vec<Value> {
    let lines = log::read(common);
    let said = |l: &&Value| l["move"] == NO_ROOM || l["move"] == ROOM;
    let refusing = lines
        .iter()
        .rev()
        .find(said)
        .is_some_and(|l| l["move"] == NO_ROOM);
    let mv = match (refusing, room(common, env)) {
        (false, false) => json!({"move": NO_ROOM}),
        (true, true) => json!({"move": ROOM}),
        _ => return Vec::new(),
    };
    Vec::from_iter(log::written(common, now, moves::MOVE, &mv))
}

// The names of the run-list builders whose end no [`ENDED`] move has said ([`open`]), at work or just gone.
#[must_use]
pub fn unread(common: &Path) -> Vec<String> {
    open(&log::read(common))
        .iter()
        .filter_map(|d| d["task"].as_str().map(str::to_owned))
        .collect()
}

mod briefed;
pub use briefed::next;
use briefed::{dispatched, started};
mod picked;
#[cfg(test)]
pub(crate) use picked::pick_kept;
pub use picked::{heads, held_back, holds, listed, of_verdict, pick};

// several starts of one sweep under way at once
pub mod several;

// what the task is, in the prompt itself
pub mod handed;

// `make builders-start`: the tasks the session names, started together.
pub mod named;
pub use several::{dispatch_all, Picker};
// the sweeps' threads beside a runner's loop
pub mod beside;
#[cfg(test)]
use beside::beside;
pub use beside::{with_beside, with_beside_as, Env};
// a listed or designated task passed over as built already, said once
pub mod built;
// the list running dry, said once
pub mod dry;
mod never;
// the designated work running short, and a later task that serves its goal
pub mod short;
// the GM's wishes that nobody designated, each said once
pub mod wishes;
// out of work, said to the session once with the check of the goals it owes
pub mod spent;
// a builder that stopped before building, its task held off
pub mod early;
// the builders' places a sweep left empty, and why
pub mod empty;
// an end whose builder left its handoff to the next
pub mod handed_off;
// a launch that started no builder: its step, its one retry, its tree released
pub mod launch;
// the builders' places as the runner counts them
pub mod places;
// one repair dispatched by one path, its turn
pub mod one_path;
// a brief refused, and for how long
pub mod refused;
// a builder its project has no agent file for
mod agentless;
// whether a builder is finished, or its report a draft
mod asks;
pub use asks::{asks, notes, owes};
pub mod report;
// the GM's corrections, answered once a day by one helper
pub mod misses;
// what the GM complained of, carried on until a test of what they see closes it
pub mod complaints;
// one reader started and followed to its end, for the two below
mod one_reader;
// the look at finished tasks every four hours, and its reader
pub mod pace;
// the daily review of where the time went, and its agents
pub mod review;
// each feature's spend beside its price
pub mod priced;
pub mod trials;
// the restarts past the runner's own, each a fresh reviewer's to decide
pub mod restart;
// what a task passed over is said under, once
mod said_once;
// a listed or designated task its brief's size sets aside, said once
pub mod sized;
// the readers of the builders' steps that landed on staging
pub mod step_readers;
// the steps of a builder's report that the runner takes itself
pub mod steps;
// `make run-stop`, the session's stop of a run-list builder
pub mod stop;
// a run-list task briefed again in the tree its stopped builder left it
pub mod resume;
// a task whose hand or repair builder stopped in its held tree, briefed again first
pub mod stopped;
// a builder whose API key ran out of credit, resumed on the next account
pub mod switched;
// the pool paused by the runner at the weekly soft cap
pub mod soft_cap;
// the other project worked, its builders started by the factory's runner
pub mod other;
// develop's shared tools that do not build, one repair opened
pub mod tools_red;
// the run list's landing said
pub mod landing;
pub use landing::{landed, lists, ticked_on};

#[cfg(test)]
mod tests;
