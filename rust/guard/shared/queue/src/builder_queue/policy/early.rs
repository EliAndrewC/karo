// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
// A TASK WHOSE BUILDER STOPPED BEFORE BUILDING, TOO EARLY: the lane's runner logs an [`EARLY`] move where a run-list builder's
// report says `stopped before building` for any reason but `already built` (the lane crate's `dispatch::run::early`), and the
// ranking passes that task over, said with the report's reason and what lifts it ([`held_back`]), until the reason can have
// changed: the time its STATE names (`not before <utc>`) has passed, the task it names (`until <feature> T<n> lands`) is ticked on
// `develop`, the lane repair it names (`until r<n> lands`) is no longer open and its commit on `develop` ([`Landings`]), or, where it names none of these, [`EARLY_S`] since the move.
// The hold ends before that once the task itself reads differently than it did at the move ([`READS`]: its line, and its own file's
// text, the notes folded into it aside), since whoever changed it may have mended the reason, once a later builder of it is briefed, by hand or by the runner
// ([`briefed_since`]), whose own end says what holds it then, and once `make pool-hold CLEAR=1` lifts it ([`clear`]).
// One whose report asks the session for the estimate of a guard suite, which no builder may start, waits for its lines in its own tree
// ([`estimate`]), whatever its text then reads.
// So is one whose builder built it and waits on others ([`BUILT`]), whose report names what it waits for; its tree still holds it, so once
// its hold ends it is a stopped builder's task ([`waited`], `crate::handout::idle::stopped`).
// A WAIT FOR A WORD OF THE GM'S ([`gm_word`]), as the report's reason or the task's title tells it, ends with none of those the move
// names, with no bound and with no change of the text but the line that lets the task start: a later brief or the lift ends it too.
// The last move of a task stands. A lane repair is held so for an estimate alone ([`repair_estimate`]). Without this the runner briefs the same task again within
// minutes, and each builder stops for the same reason.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::Path;

use karo_lane::lane_log::tail::grown::Grown;
use karo_records::features::gm_word;
use karo_records::features::tasks::{all_ticked, TextsAt};
use serde_json::{json, Value};

use super::passed::Passed;
use super::run::{mark, said_of, titled, Mark};
use crate::builder_queue::branches::DEVELOP;
use crate::builder_queue::lasting::{self, Lasting, Stamped};

pub mod estimate;

// The `move` the lane's runner logs for a run-list builder that stopped before building (the module's doc).
pub const EARLY: &str = "run-early";

// How long a task whose builder stopped before building, naming no time and no task, is held off. A GUESS, a knob: four hours is
// long beside the few minutes between two briefs of such a task, and short beside the day such a task may have to wait.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
pub const EARLY_S: f64 = 4.0 * 3600.0;

// The field of an [`EARLY`] move that keeps how the task read then ([`reads`]).
pub const READS: &str = "reads";

// The field of an [`EARLY`] move whose builder built the task and stopped to wait for others.
pub const BUILT: &str = "built";

// The reason a lift's move gives ([`clear`]).
const LIFTED: &str = "lifted by make pool-hold CLEAR=1";

// What stands between the names of an [`EARLY`] move's `after`, where it waits for several.
pub const AND: &str = ", ";

// How the task `name` reads now, as [`READS`] keeps it: a hash of its line and its own file's text, its folded notes aside. None where it is not read, by a
// failed read too. It is read through the coordinator's tree of `clone`'s repository, whichever checkout asks: another's switch record may
// send the read elsewhere than the move's, and the task would seem changed.
#[must_use]
pub fn reads(clone: &Path, name: &str) -> Option<String> {
    let home = karo_lane_facts::knobs::clone_of(&super::super::common_of(clone));
    said_of(&home, name).map(|t| format!("{:016x}", karo_base::kept_file::fnv(t.as_bytes())))
}

// A task held off ([`standing`]): its name, and why, said as the ranking passes it over.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Early {
    // `499 T63`.
    pub name: String,
    // The reason and what lifts it.
    pub why: String,
    // Whether it names what it waits for, a time, a landing or an estimate, and is not held for the bound alone.
    pub named: bool,
    // Whether it waits for a word of the GM's, which no program's priority lifts.
    #[serde(default)]
    pub gm: bool,
}

// The [`EARLY`] moves among the lane log's `lines`, the last of each task.
fn moves(lines: &[Value]) -> Vec<&Value> {
    let mut last: Vec<&Value> = Vec::new();
    for l in lines
        .iter()
        .filter(|l| l["event"] == "move" && l["move"] == EARLY)
    {
        last.retain(|o| o["task"] != l["task"]);
        last.push(l);
    }
    last
}

// WHAT A HOLD NAMES HAS LANDED once `develop` holds it, where a builder's tree starts and the shared tools are built from. A hand-in
// ticks its task's box, and answers its repair, on `staging` already, so a box or an open repair alone would end the hold before the work
// can be used (S1956, briefed for tools that lacked S1924). Each thing is read once and only where a hold asks it.
struct Landings<'a> {
    clone: &'a Path,
    open: OnceCell<Vec<String>>,
    pool: OnceCell<Vec<Value>>,
    develop: RefCell<TextsAt>,
}

impl<'a> Landings<'a> {
    fn new(clone: &'a Path) -> Self {
        Self {
            clone,
            open: OnceCell::new(),
            pool: OnceCell::new(),
            develop: RefCell::new(TextsAt::new(clone, *DEVELOP)),
        }
    }

    // Whether the task or lane repair `name` has landed.
    fn holds(&self, name: &str) -> bool {
        if is_repair(name) {
            return self.repair(name);
        }
        // an open box here is open on `develop` too, and asks no git
        mark(self.clone, name) == Mark::Ticked
            && name.split_once(' ').is_some_and(|(key, id)| {
                static TICKED: Stamped<bool> = Stamped::new();
                let read = || all_ticked(&mut self.develop.borrow_mut(), &[id.to_owned()], key);
                let tip = || karo_os::ref_tips::id(self.clone, *DEVELOP);
                *TICKED.get(&self.clone.join(name), tip, read)
            })
    }

    // Whether the lane repair `id` is closed, and `develop` holds the last commit handed in for it; one closed with none, as moot, has
    // nothing to land.
    fn repair(&self, id: &str) -> bool {
        let common = super::super::common_of(self.clone);
        let open = self.open.get_or_init(|| {
            let open = super::super::repairs::open(&common).into_iter();
            open.map(|r| r.id).collect()
        });
        if open.iter().any(|o| o == id) {
            return false;
        }
        let read = || karo_lane::lane_log::kept::pool_lines(&common, &["\"repair_of\""]);
        let answers = karo_lane::lane_log::answers(self.pool.get_or_init(read));
        let last = answers.get(id).and_then(|commits| commits.last());
        last.is_none_or(|c| {
            let asked = ["merge-base", "--is-ancestor", c, *DEVELOP];
            crate::builder_queue::facts::git_ok(self.clone, &asked).is_some()
        })
    }
}

// The tasks held off at `now` (epoch seconds) by the lane log's `lines`, `clone` reading what a hold names ([`Landings`]); each with the
// time it lapses by the clock, where a time bounds it. Its reads are one memo's, whoever asks: each hold's task is read at `staging`, and
// asked with no scope standing each read asked git where that stands and made the text anew, 11 s of a runner's pass (S2648).
fn standing_in(lines: &[Value], clone: &Path, now: f64) -> Vec<Lapsing> {
    let _memo = crate::builder_queue::memo::Scope::begin();
    let landings = Landings::new(clone);
    let landed = |t: &str| landings.holds(t);
    let common = super::super::common_of(clone);
    let home = karo_lane_facts::knobs::clone_of(&common);
    let made = |m: &Value| estimate::made(&common, m);
    // the pool's briefs, read once and only where the log holds a move
    let briefs = OnceCell::new();
    let moved = moves(lines);
    let briefed = |m: &Value, name: &str| {
        let read = || {
            let log = common.join(karo_text::names::POOL_LOG);
            let rows = karo_lane::lane_log::kept::rows_kept(&log, &common, &["\"brief\""]);
            static BRIEFED: Grown<Briefed> = Grown::new();
            BRIEFED.of(&rows, add_brief)
        };
        briefed_since(m, briefs.get_or_init(read), name)
    };
    moved
        .iter()
        .copied()
        // asked first: a move of long ago is over so, and `develop` is not asked for what it named
        .filter(|m| !briefed(m, m["task"].as_str().unwrap_or_default()))
        .filter_map(|m| match gm_held(m, &|name| titled(&home, name)) {
            Some(early) => Some((early, None)),
            // a changed text makes no suite's lines
            None => held(m, now, &landed, &made)
                .filter(|(e, _)| !made(m) || !changed(m, clone, &e.name)),
        })
        .collect()
}

// The hold of move `m` where its task waits for a word of the GM's ([`gm_word::awaited`]), `read` giving a task's title and text; a lift's
// move is none.
fn gm_held(m: &Value, read: &dyn Fn(&str) -> Option<(String, String)>) -> Option<Early> {
    let name = m["task"].as_str()?;
    let why = m["why"].as_str().unwrap_or_default();
    // the task is read only where it can tell: a move that kept how it read, or one whose reason says it
    if why == LIFTED || !(m[READS].is_string() || gm_word::said(why)) {
        return None;
    }
    let (title, text) = read(name).unwrap_or_default();
    gm_word::awaited(why, &title, &text).then(|| Early {
        name: name.to_owned(),
        why: format!(
            "its run-list builder stopped {} ({}): held off for the GM's word, until its task's file holds a line that starts `{}` or make pool-hold CLEAR=1 lifts it",
            stopped(m),
            if why.is_empty() { "no reason given" } else { why },
            gm_word::MAY_START
        ),
        named: true,
        gm: true,
    })
}

// How the builder of move `m` ended.
fn stopped(m: &Value) -> &'static str {
    if m[BUILT] == true {
        "with it built"
    } else {
        "before building"
    }
}

// When each task was last briefed (epoch seconds), by its name.
type Briefed = HashMap<String, f64>;

// The pool log's line `l` taken into `last`. A lane repair's brief names the tasks it repairs, and is none of theirs: it is taken by the
// repair's id. Gathered in one pass: asked
// move by move, each looked through every brief again (S2720).
fn add_brief(last: &mut Briefed, _: usize, l: &Value) {
    if l["event"] != "brief" {
        return;
    }
    if !l["repair"].is_null() {
        let id = l["repair"].as_str().zip(at(l));
        last.extend(id.map(|(r, at)| (r.to_owned(), at)));
        return;
    }
    let holder = l["detail"].as_str().and_then(|d| d.split_once(' '));
    if let Some(((key, ids), at)) = holder.zip(at(l)) {
        last.extend(ids.split(',').map(|id| (format!("{key} {id}"), at)));
    }
}

// Whether the task `name` was last briefed after move `m`: its hold was an earlier builder's.
fn briefed_since(m: &Value, last: &HashMap<String, f64>, name: &str) -> bool {
    let brief = last.get(repair_in(name).unwrap_or(name)).copied();
    brief.zip(at(m)).is_some_and(|(brief, hold)| brief > hold)
}

// The time of the log line `l`, in epoch seconds.
fn at(l: &Value) -> Option<f64> {
    l["utc"].as_str().and_then(karo_os::iso::parse)
}

// Whether the task `name` reads differently under `clone` than move `m` kept; not where the move kept nothing or the task cannot be
// read now, so that a failed read lifts no hold.
fn changed(m: &Value, clone: &Path, name: &str) -> bool {
    m[READS]
        .as_str()
        .is_some_and(|was| reads(clone, name).is_some_and(|is| is != was))
}

// Whether `name` is a lane repair's id, `r673`.
fn is_repair(name: &str) -> bool {
    name.strip_prefix('r')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

// The lane repair the name of a move serves: `r3` of `499 T5 (repair r3)`.
fn repair_in(name: &str) -> Option<&str> {
    let (_, id) = name.split_once(" (repair ")?;
    id.strip_suffix(')')
}

// Whether lane repair `repair`, whose builder asked for a suite's estimate at or after `since` (epoch seconds), still waits for it; none
// where it asked for none. Its tree keeps it from the ranking, so this is what the brief of a stopped repair asks.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
#[must_use]
pub fn repair_estimate(common: &Path, repair: &str, since: f64) -> Option<bool> {
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let token = format!("\"{EARLY}\"");
    let lines = karo_lane::lane_log::kept::lines_kept(&lane, common, &[token.as_str()]);
    let ours = |name: &str| repair_in(name) == Some(repair);
    let asked = moves(&lines).into_iter().any(|m| {
        m["task"].as_str().is_some_and(ours)
            && m[estimate::ESTIMATE].is_string()
            && at(m).is_some_and(|t| t >= since)
    });
    asked.then(|| {
        let clone = karo_lane_facts::knobs::clone_of(common);
        let held = standing(common, &clone, karo_os::iso::now());
        held.iter().any(|e| ours(&e.name))
    })
}

// The tasks held off at `now` under the git common directory `common`, its lane's log read afresh (the module's doc). Within a memo's
// scope they are worked out once a minute (a hold is stated to the minute) and length of that log: one status line asked three
// times, seconds apart (S3313).
#[must_use]
pub fn standing(common: &Path, clone: &Path, now: f64) -> Vec<Early> {
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let held = once((&lane, clone, now), || standing_kept(common, clone, now));
    held.into_iter().map(|(e, _)| e).collect()
}

// What `read` gives of the lane's log `lane` at `now`, kept a ranking while that log holds no more and the minute stands: the designated work's
// set and each step that holds work back ask it, and each made it again, 129 million instructions an ask (S3802).
fn once(
    (lane, clone, now): (&Path, &Path, f64),
    read: impl FnOnce() -> Vec<Lapsing>,
) -> Vec<Lapsing> {
    let length = std::fs::metadata(lane).map_or(0, |m| m.len());
    let asked = clone.join(format!("{length}@{}", (now / 60.0).floor()));
    let mut held = crate::builder_queue::memo::kept("held early", &asked, read);
    unlapsed(&mut held, now);
    held
}

// Those of `held` whose time has come by `now` let go.
fn unlapsed(held: &mut Vec<Lapsing>, now: f64) {
    held.retain(|(e, lapses)| e.named || lapses.is_none_or(|t| now < t));
}

// A task held off, with the time its hold lapses by the clock, where a time bounds it.
pub(super) type Lapsing = (Early, Option<f64>);

// [`standing_in`] of the lane's log under `common`: kept in the lane's runner, whose every pick asks it several times, while the two logs,
// the repairs, the two branches and the minute stand.
fn standing_kept(common: &Path, clone: &Path, now: f64) -> Vec<Lapsing> {
    static HELD: Lasting<Vec<Lapsing>> = Lasting::new();
    let dir = karo_text::names::lane_dir(common);
    let lane = dir.join(karo_text::names::LANE_LOG);
    let pool = common.join(karo_text::names::POOL_LOG);
    let repairs = dir.join(karo_lane::repair_type::FILE);
    let print = || {
        let files = lasting::stats(&[&lane, &pool, &repairs]);
        let tips = lasting::tips(clone)?;
        Some(format!("{} {tips} {files}", (now / 60.0).floor()))
    };
    let mut held = HELD.get((clone, lasting::held()), print, || {
        let token = format!("\"{EARLY}\"");
        // the moves among the lane's lines, which grow by two a minute, are sorted out once (S3558)
        // PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
        static MOVES: Grown<Vec<Value>> = Grown::new();
        let rows = karo_lane::lane_log::kept::rows_kept(&lane, common, &[token.as_str()]);
        let lines = MOVES.of(&rows, |to, _, l| {
            to.extend((l["move"] == EARLY).then(|| l.clone()));
        });
        standing_in(&lines, clone, now)
    });
    // the bound of a hold that names nothing ends at a second, not with the minute
    unlapsed(&mut held, now);
    held
}

// Whether the task `name` was held off at or after `since` (epoch seconds) and is no longer, its last move's hold ended.
#[must_use]
pub fn waited(common: &Path, name: &str, since: f64) -> bool {
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let token = format!("\"{EARLY}\"");
    let mut lines = karo_lane::lane_log::kept::lines_kept(&lane, common, &[token.as_str()]).clone();
    lines.retain(|l| l["task"] == name);
    let clone = karo_lane_facts::knobs::clone_of(common);
    let last = moves(&lines).first().and_then(|m| at(m));
    last.is_some_and(|t| t >= since) && {
        let held = standing(common, &clone, karo_os::iso::now());
        !held.iter().any(|e| e.name == name)
    }
}

// The holds of the names `takes` takes lifted at `utc`; the names lifted. Each lift is an [`EARLY`] move of
// its own whose time has come, which stands as the task's last. A lift that cannot be written is not named.
#[must_use]
pub fn clear(common: &Path, clone: &Path, takes: &dyn Fn(&str) -> bool, utc: &str) -> Vec<String> {
    let lift = |name: &String| {
        let mv = json!({"move": EARLY, "task": name, "why": LIFTED, "until": utc});
        karo_lane::lane_log::write::append(common, utc, "move", &mv).is_ok()
    };
    standing(common, clone, karo_os::iso::now())
        .into_iter()
        .map(|e| e.name)
        .filter(|n| takes(n))
        .filter(lift)
        .collect()
}

// The hold move `m` makes at `now`, `landed` saying whether a task or a lane repair it names has landed and `made` whether it waits for
// no estimate; with the time it lapses by the clock (none where only a task or a repair bounds it); none once lifted.
fn held(
    m: &Value,
    now: f64,
    landed: &dyn Fn(&str) -> bool,
    made: &dyn Fn(&Value) -> bool,
) -> Option<(Early, Option<f64>)> {
    let text = |k: &str| m[k].as_str().filter(|s| !s.is_empty());
    let name = text("task")?;
    let until = text("until");
    let after = text("after");
    let mut lifts = Vec::new();
    let mut stands = false;
    let mut lapses = None;
    if let Some(u) = until {
        lapses = karo_os::iso::parse(u);
        stands |= lapses.is_some_and(|t| now < t);
        lifts.push(format!("not before {u}"));
    }
    // before the landings, whose words a reader of them takes to the end
    if let Some(said) = estimate::said(m) {
        stands |= !made(m);
        lifts.push(said);
    }
    if let Some(a) = after {
        stands |= !a.split(AND).all(landed);
        let s = if a.contains(AND) { "" } else { "s" };
        lifts.push(format!("until {a} land{s}"));
    }
    let named = !lifts.is_empty();
    if !named {
        let end = karo_os::iso::parse(text("utc")?)? + EARLY_S;
        stands = now < end;
        lapses = Some(end);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time past the epoch, in whole seconds"
        )]
        lifts.push(format!(
            "not before {} (no time or task named; 499 T73's GUESS bound)",
            karo_os::iso::utc(end as u64)
        ));
    }
    let early = Early {
        name: name.to_owned(),
        why: format!(
            "its run-list builder stopped {} ({}): held off {}",
            stopped(m),
            text("why").unwrap_or("no reason given"),
            lifts.join(" and ")
        ),
        named,
        gm: false,
    };
    stands.then_some((early, lapses))
}

// The tasks held off now, over the ranking's own reading of the lane's log.
pub(super) fn over(g: &super::Ground) -> Vec<Lapsing> {
    let now = karo_os::iso::now();
    let common = super::super::common_of(g.clone);
    if lasting::held() {
        return standing_kept(&common, g.clone, now);
    }
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    once((&lane, g.clone, now), || {
        standing_in(g.reads.lane(), g.clone, now)
    })
}

// Each piece of `out` but a lane repair with a task held off, read from the ranking's one reading of the lane's log, dropped and
// said in `passed`; the earliest time a hold lapses by the clock is told to the kept ranking (`super::kept::lapses_at`).
pub(super) fn held_back(out: &mut Vec<super::Work>, g: &super::Ground, passed: &mut Vec<Passed>) {
    let early = over(g);
    for (_, t) in &early {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a time past the epoch, in whole seconds"
        )]
        t.inspect(|t| super::kept::lapses_at(t.ceil() as u64));
    }
    out.retain(|w| {
        if matches!(w.source, super::Source::Repair(_)) {
            return true;
        }
        let found = w.tasks.iter().find_map(|t| {
            let name = format!("{} {t}", w.key);
            early.iter().find(|(e, _)| e.name == name)
        });
        let Some((e, _)) = found else {
            return true;
        };
        passed.push(Passed {
            name: w.name(),
            why: e.why.clone(),
        });
        false
    });
}

#[cfg(test)]
mod tests;
