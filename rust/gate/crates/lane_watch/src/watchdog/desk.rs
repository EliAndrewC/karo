// THE DESK: what would have woken the coordinating session goes to a helper of its own, which does what the session would have done and
// reports once. Each turn of the session draws lines on the GM's screen, whatever it says, and most of what woke it needed no judgment of
// that session's: a look, a filing, a word to a builder. The commands it ran for them woke it again at their ends.
//
// - An ask is a file of the desk's directory ([`dir`]): the lane's owed lines and the watchdog's findings ([`step`]), the standing ask
//   ([`STANDING`]) each [`STANDING_S`], and what the session or a builder lays there itself (`make desk ASK=`, [`cli`]).
// - Each step starts a helper ([`AGENT`], `.claude/agents/session-desk.md`) with all that came since the last, up to [`MOST`] at work
//   together, each with a file that names it and its asks ([`RUN`]). Past that many an ask waits for a place, and wakes the session once it
//   has waited [`WAIT_S`].
// - Promotion idle is given to a helper only if it still stands some minutes on, and an owed item only if it is open as
//   the helper starts ([`settle`]).
// - An ask that judges the desk itself ([`judges`]) goes to a reader that did none of its work ([`READER`], `.claude/agents/desk-read.md`).
// - Its final message is its report ([`news`]). A line that opens [`GM_NOW`] or [`SESSION`] wakes the session with its words; a report with
//   neither wakes nobody. What it did with a failed job is told the session at its next call ([`super::jobs`]).
//   News for the GM is on the owed list first (`karo_lane::owed_due::news`), since a session that thinks it can wait
//   would else be the only one to know of it; what opens [`GM`] stops no work and waits there ([`super::kept`]). Either way the watchdog's log keeps it, as an [`EVENT`] line. What is to wake it stands in a file ([`TOLD`]) until
//   the wake's own line is written ([`told`]).
// - A helper writes down each point it finishes ([`NOTES`]). One that passes [`BOUND_S`] or ends with no report hands its asks with those notes
//   to a next helper ([`NEXT`]), [`TURNS`] in all, and wakes nobody but by the news among its notes.
// - An ask no helper answered wakes the session: none could be started, or the last of its helpers left it unfinished.
//
// All of it is on disk, so a watchdog that ends leaves the desk to the next. What cannot wait skips it ([`AT_ONCE`]), and so does the line
// that the work has run out ([`out_of_work_apart`]).
//
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_lane::lane_wake::watchdog as state;
use karo_lane::owed_due;
use karo_lane::quiet_job::untold;
use karo_lane_facts::agent::desk::{DESK as AGENT, DESK_READER as READER, SCRATCH};
use karo_lane_facts::agent::lives;
use karo_os::signal::{send, Target, SIGTERM};
use serde_json::{json, Value};

use super::progress::stuck;
use super::{record, reply, stamp, Finding};
use crate::dispatch;
use crate::dispatch::run::restart::{agent_command, At};
use crate::dispatch::run::spent::OPENS as OUT_OF_WORK;

// The log's line of a helper's end: its asks and its report.
pub const EVENT: &str = "desk";
// What opens a line of a report that the GM is to be told, one they are to be told at once since work stands still, and one that only their
// session can act on.
pub const GM: &str = "GM:";
pub const GM_NOW: &str = "GM NOW:";
pub const SESSION: &str = "SESSION:";
// How long a helper may take before it is ended and a next one started on what it left.
pub use karo_lane::unfiled::HELPER_S as BOUND_S;
// How many helpers, one after another, an ask has before it wakes the session. The four that came back on 2027-01-01 had spent 23 to 29 of
// their minutes waiting for commands, with points finished; a third that does not end it either is a matter for the session.
// PROCESS: GUESS
pub const TURNS: u64 = 3;
// How often the standing ask is laid on the desk.
// PROCESS: GUESS
pub const STANDING_S: f64 = 1800.0;
// The findings that wake the session at once: an agent's start that it alone can make, an urgent question of the GM's not yet put
// to them, a priority of theirs that is lost, a standstill of `develop` its helper did not end, news for them that has
// waited its time, an agent of its own gone silent, which it alone can stop, a queue of page sessions stuck or gone, which it starts again, a power cap that stays low, which they alone can mend, and the watchdog's guard gone an hour ([`super::kept`]), which the end of the session's own turn alone starts again.
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
pub const AT_ONCE: &[&str] = &[
    "dispatch",
    "gm-urgent",
    "priority-gone",
    super::kept::NEWS,
    stuck::STUCK,
    super::guard::KIND,
    super::low_cap::KIND,
    super::silent::KIND,
    super::reading::KIND,
];
// How many helpers may work together: each holds a session's memory, and a day's wakes came three at a time only in its busiest minutes.
// PROCESS: GUESS
pub const MOST: usize = 3;
// How long an ask may wait for a place while that many work. Half of the first 34 helpers were done in 6 minutes (2026-12-26,
// `watchdog.jsonl`), so with three at work a place is free sooner; what cannot wait even this skips the desk ([`AT_ONCE`]).
// PROCESS: GUESS
pub const WAIT_S: f64 = 600.0;
pub mod settle;

// The endings of an ask's file, of one for the reader, a helper's at work, one that a helper left unfinished, what a helper wrote down as
// finished, and what the session is still to be woken with.
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
const ASK: &str = owed_due::DESK_ASKS[0];
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
const JUDGE: &str = owed_due::DESK_ASKS[1];
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
const RUN: &str = owed_due::DESK_ASKS[2];
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
const NEXT: &str = owed_due::DESK_ASKS[3];
const NOTES: &str = "notes";
const TOLD: &str = "told";
// The standing ask, and the time it was last laid.
const STANDING: &str = "standing.md";
const LAID: &str = "standing-laid";

// What a step of the desk reads and calls, handed in so that a test can drive it.
pub struct Desk<'a> {
    pub common: &'a Path,
    pub proc: &'a Path,
    // Starts an agent of this type on a prompt: its process and its output file.
    pub start: &'a dyn Fn(&str, &str) -> Result<dispatch::Sent, String>,
}

// The desk's directory.
#[must_use]
pub fn dir(common: &Path) -> PathBuf {
    karo_text::names::lane_dir(common).join(owed_due::DESK)
}

// Writes `text` at `now` as a file of the desk's that ends in `kind`, under a name no other has: its path.
fn put(common: &Path, now: f64, kind: &str, text: &str) -> Result<PathBuf, String> {
    let at = dir(common);
    let file = |n: usize| at.join(format!("{now:017.3}-{n:03}.{kind}"));
    let free = (0..usize::MAX).map(file).find(|f| !f.exists());
    let free = free.unwrap_or_default();
    std::fs::create_dir_all(&at)
        .and_then(|()| std::fs::write(&free, text))
        .map(|()| free)
        .map_err(|e| format!("desk: {}: {e}", at.display()))
}

// The desk's files that end in `kind`, oldest first, each with its text.
fn files(common: &Path, kind: &str) -> Vec<(PathBuf, String)> {
    let all = std::fs::read_dir(dir(common)).into_iter().flatten();
    let mut paths: Vec<PathBuf> = all
        .filter_map(|f| Some(f.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|x| x == kind))
        .collect();
    paths.sort();
    let read = |p: PathBuf| std::fs::read_to_string(&p).ok().map(|t| (p, t));
    paths.into_iter().filter_map(read).collect()
}

fn remove(files: Vec<(PathBuf, String)>) {
    for (f, _) in files {
        let _ = std::fs::remove_file(f);
    }
}

// Forgets what the session was to be woken with, once the wake's line is written.
pub fn told(common: &Path) {
    remove(files(common, TOLD));
}

fn read(common: &Path, file: &str) -> Option<String> {
    std::fs::read_to_string(dir(common).join(file)).ok()
}

// The words of the report `said` for the GM or the session, each with what opened its line.
#[must_use]
pub fn news(said: &str) -> Vec<(&'static str, String)> {
    let plain = |l: &str| l.trim().trim_start_matches(['-', '*', ' ']).to_owned();
    let opened = |l: String| {
        let head = [GM, GM_NOW, SESSION]
            .into_iter()
            .find(|h| l.starts_with(h))?;
        let words = l[head.len()..].trim().trim_matches(['*', ' ']);
        (!words.is_empty()).then(|| (head, words.to_owned()))
    };
    said.lines().map(plain).filter_map(opened).collect()
}

// How the watchdog opens a line of a report for the session alone; [`state::NEWS`] opens one for the GM.
pub const OWN: &str = "watchdog: its helper leaves to this session:";

// The asks `asks` as the session is told them where no helper answered, `why` none did and what was written down as `done` of them.
fn unanswered(asks: &str, done: &str, why: &str) -> String {
    let done = if done.is_empty() {
        String::new()
    } else {
        format!(", less what its helpers wrote down as finished:\n{done}\nAll that was asked")
    };
    format!(
        "watchdog: no helper answered what follows ({why}) - it is this session's{done}:\n{asks}"
    )
}

// Reads each helper at work: what its end wakes the session with is kept to be told, and its file removed. How many still work.
fn helpers(d: &Desk, now: f64) -> Result<usize, String> {
    let mut busy = 0;
    for (file, text) in files(d.common, RUN) {
        let r: Value = serde_json::from_str(&text).unwrap_or_default();
        let pid = r["pid"].as_u64().unwrap_or(0);
        let over = now - r["t"].as_f64().unwrap_or(0.0) > BOUND_S;
        if lives(d.proc, pid, r["agent"].as_str().unwrap_or(AGENT)) {
            if !over {
                busy += 1;
                continue;
            }
            let _ = u32::try_from(pid).map(|p| send(Target::Group(p), SIGTERM));
        }
        ended(d.common, now, &r, over)?;
        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_file(r[NOTES].as_str().unwrap_or_default());
    }
    Ok(busy)
}

// The end of the helper that the record `r` names, `over` where it passed its bound: its report in the log, and kept what is to be told. One
// with no report leaves its asks to a next helper, or to the session after the last ([`TURNS`]); what it wrote down is then its report.
fn ended(common: &Path, now: f64, r: &Value, over: bool) -> Result<(), String> {
    let of = |k: &str| r[k].as_str().unwrap_or_default();
    let (asks, log) = (of("asks"), of("log"));
    let said = std::fs::read_to_string(log).unwrap_or_default();
    let noted = std::fs::read_to_string(of(NOTES)).unwrap_or_default();
    let done = format!("{}\n{}", of("done"), noted.trim());
    let done = done.trim();
    let turn = r["turn"].as_u64().unwrap_or(1);
    let silent = said.trim().is_empty();
    let handed = silent && turn < TURNS;
    let why = if over {
        "it passed its bound"
    } else {
        "it ended with no report"
    };
    let mut lines = Vec::new();
    if handed {
        let agent = r["agent"].as_str().unwrap_or(AGENT);
        let next = json!({"agent": agent, "asks": asks, "done": done, "turn": turn + 1, "since": r["since"]});
        put(common, now, NEXT, &next.to_string())?;
    } else if silent {
        lines.push(unanswered(asks, done, &format!("{why}; its output {log}")));
        untold::unsay(common, asks);
    } else {
        super::jobs::told(common, asks, &format!("{said}\n{done}"));
    }
    let at = owed_due::news::secs(now);
    let mut waits = Vec::new();
    // on the list before the wake: a runner that ends between the two reads the report again
    // PROCESS: `GM_ESCALATIONS_FILTERED.gm_news_kept`
    for (head, words) in news(if silent { &noted } else { &said }) {
        if head == SESSION {
            lines.push(format!("{OWN} {words}"));
            continue;
        }
        owed_due::news::keep(common, at, &words, head == GM_NOW)?;
        let line = format!("{} {words}", state::NEWS);
        if head == GM_NOW {
            lines.push(line);
        } else {
            waits.push(Finding {
                kind: super::kept::NEWS,
                line,
                evidence: json!({}),
            });
        }
    }
    super::kept::log(common, now, &waits)?;
    if !lines.is_empty() {
        put(common, now, TOLD, &lines.join("\n"))?;
    }
    record(
        common,
        &json!({"utc": stamp(now), "t": now, "event": EVENT, "asks": asks, "report": said.trim(), "noted": done, "handed": handed, "log": log, "woke": lines.len()}),
    )
}

// Lays the standing ask where one is kept and [`STANDING_S`] has gone by since it last was.
fn standing(common: &Path, now: f64) -> Result<(), String> {
    let Some(ask) = read(common, STANDING) else {
        return Ok(());
    };
    let last = read(common, LAID).and_then(|t| t.trim().parse::<f64>().ok());
    if last.is_some_and(|t| now - t < STANDING_S) {
        return Ok(());
    }
    put(common, now, ASK, &ask)?;
    std::fs::write(dir(common).join(LAID), now.to_string()).map_err(|e| format!("desk: {e}"))
}

// The prompt of a helper on `asks`, which writes what it finishes in the file `notes`, `done` being what those before it wrote.
fn prompt(asks: &str, notes: &Path, done: Option<&str>) -> String {
    let before = done.map_or_else(String::new, |done| {
        let done = if done.is_empty() { "nothing" } else { done };
        format!("\n\nA helper before you ended with this unfinished. Look first how far it came, and do only what is left. It wrote down as finished, and what opens GM, GM NOW or SESSION there has been told:\n{done}\n\nAll that was asked:")
    });
    format!(
        "What waits on the coordinating session's desk is below. Answer all of it as your instructions say, then report once. As soon as one point of it is finished, add to {} the lines your reply will have on it: if your time runs out, a next helper does only the rest.{before}\n\n{asks}",
        notes.display()
    )
}

// Whether the line `ask` asks for a judgment of the desk itself: a reminder or a word by hand that, in one sentence, has the desk at most
// [`APART`] words after a word of judging, or names the desk and then says to judge "it" or "its" reports. A helper would judge its own
// kind's work, and the session what it set up. A job that only names the desk, or a path or an agent named for it, is the helper's: of the
// seven items that the two words standing anywhere had sent to the reader by 2027-01-02, six were such jobs, which it left to the session.
// One read wrongly loses nothing: the reader hands back what is no judgment, and a helper hands back a judgment of the desk (each
// agent's file).
fn judges(ask: &str) -> bool {
    let low = ask.to_lowercase();
    let asked = ["owed: #", "watchdog: owed item due", BY_HAND];
    if !asked.iter().any(|a| low.starts_with(a)) {
        return false;
    }
    // how many words ago one of judging stood, and whether the desk was named, both in this sentence
    let (mut since, mut named) = (None, false);
    for word in low.split_whitespace() {
        let bare = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let desk = bare.strip_suffix("'s").unwrap_or(bare) == "desk";
        let back = named && since == Some(0) && ["it", "its"].contains(&bare);
        if back || (desk && since.is_some_and(|n| n <= APART)) {
            return true;
        }
        let ends = word.ends_with(['.', ';']);
        named = !ends && (named || desk);
        since = match since {
            _ if ends => None,
            _ if JUDGING.contains(&bare) => Some(0),
            since => since.map(|n: usize| n + 1),
        };
    }
    false
}

// The words that ask for a judgment, and how many others may stand between one and the desk: "read its first reports (desk lines".
// PROCESS: GUESS
const JUDGING: &[&str] = &[
    "judge", "audit", "review", "read", "count", "measure", "check",
];
// PROCESS: GUESS
const APART: usize = 3;

// How a word laid by hand opens.
pub const BY_HAND: &str = "asked by hand:";

// Lays `lines` at `now`, those that judge the desk apart from the rest, and each owed item in a file of its own, which is dropped by
// itself ([`settle::owed`]).
fn lay(common: &Path, now: f64, lines: &str) -> Result<(), String> {
    let kind = |l: &str| if judges(l) { JUDGE } else { ASK };
    let (owed, rest): (Vec<&str>, Vec<&str>) =
        lines.lines().partition(|l| settle::owed(l).is_some());
    for l in owed {
        put(common, now, kind(l), l)?;
    }
    let (judged, rest): (Vec<&str>, Vec<&str>) = rest.into_iter().partition(|l| judges(l));
    for (kind, lines) in [(ASK, rest), (JUDGE, judged)] {
        if !lines.is_empty() {
            put(common, now, kind, &lines.join("\n"))?;
        }
    }
    Ok(())
}

// Whether the ask of the file `f`, whose name opens with its time ([`put`]), has waited [`WAIT_S`] at `now`.
fn waited(f: &Path, now: f64) -> bool {
    let name = f.file_name().unwrap_or_default().to_string_lossy();
    let laid = name.split('-').next().and_then(|t| t.parse::<f64>().ok());
    now - laid.unwrap_or(0.0) >= WAIT_S
}

// Starts a helper on each ask that one before it left, one on all that was laid since, and the reader on what judges the desk, `busy` at work
// already.
fn start(d: &Desk, now: f64, mut busy: usize) -> Result<(), String> {
    for (file, text) in files(d.common, NEXT) {
        if busy < MOST || waited(&file, now) {
            let r: Value = serde_json::from_str(&text).unwrap_or_default();
            busy += usize::from(hand(d, now, busy >= MOST, r)?);
            let _ = std::fs::remove_file(file);
        }
    }
    let first = usize::from(start_on(d, now, busy, (ASK, AGENT))?);
    start_on(d, now, busy + first, (JUDGE, READER)).map(|_| ())
}

// Starts `agent` on the asks that end in `kind` ([`hand`]). With no place free they wait, but for those that have waited their time. Whether one started.
fn start_on(d: &Desk, now: f64, busy: usize, (kind, agent): (&str, &str)) -> Result<bool, String> {
    let mut asks = files(d.common, kind);
    let full = busy >= MOST;
    asks.retain(|(f, _)| !full || waited(f, now));
    let asks = settle::open(d.common, now, asks)?;
    if asks.is_empty() {
        return Ok(false);
    }
    let text: Vec<&str> = asks.iter().map(|(_, t)| t.trim()).collect();
    let text = text.join("\n\n");
    let started = hand(d, now, full, json!({"agent": agent, "asks": text}))?;
    remove(asks);
    Ok(started)
}

// Starts a helper on what `r` names: its agent, the asks, and, where others had them before, its turn and what those wrote as done. `r` is then its
// record; where none starts, or no place is free (`full`), the asks are kept to be told. Whether one started.
fn hand(d: &Desk, now: f64, full: bool, mut r: Value) -> Result<bool, String> {
    let of = |k: &str| r[k].as_str().unwrap_or_default();
    let (asks, done) = (of("asks"), of("done"));
    let sent = if full {
        let min = WAIT_S / 60.0;
        Err(format!(
            "{MOST} have been at work, the most there may be, for the {min} minutes it waited"
        ))
    } else {
        let notes = put(d.common, now, NOTES, "")?;
        let before = r["turn"].is_u64().then_some(done);
        let sent = (d.start)(of("agent"), &prompt(asks, &notes, before));
        if sent.is_err() {
            let _ = std::fs::remove_file(&notes);
        }
        sent.map(|s| (s, notes))
    };
    match sent {
        Ok((s, notes)) => {
            r["pid"] = json!(s.pid);
            r["t"] = json!(now);
            // when the first helper on these asks began: what it made is theirs still (`karo_lane::unfiled`)
            r["since"] = json!(r["since"].as_f64().unwrap_or(now));
            r["log"] = json!(s.log.to_string_lossy());
            r[NOTES] = json!(notes.to_string_lossy());
            put(d.common, now, RUN, &r.to_string())?;
            Ok(true)
        }
        Err(why) => {
            put(d.common, now, TOLD, &unanswered(asks, done, &why))?;
            untold::unsay(d.common, asks);
            Ok(false)
        }
    }
}

// Whether `f` was laid on the desk in these words in the hour before `now`. A condition that holds is found at every check, and one that
// a helper left standing is worth a second ask, though not each minute. So is one that the wait's step laid in its own words
// ([`super::find::AS_LANE`]). A lane's line is never dropped: the wait says each once, and the same words again are a second event.
// Nor is one laid while the asks that hold it are at work or wait for a next helper (`held`), however long that takes.
fn laid(log: &[Value], held: &[Value], now: f64, f: &Finding) -> bool {
    let recent = |l: &&Value| {
        let t = l["t"].as_f64();
        l[state::DESK] == true && t.is_some_and(|t| now - t < super::stall::AGAIN_S)
    };
    let found = log.iter().filter(recent);
    let mut found = found.flat_map(|l| l["found"].as_array().into_iter().flatten());
    let as_lane = f.evidence[super::find::AS_LANE].as_str();
    let by_lane =
        |line: &Value| as_lane.is_some_and(|l| line.as_str().is_some_and(|x| x.contains(l)));
    let same = |x: &Value| {
        (x["kind"] == f.kind && x["line"] == f.line)
            || (x["kind"] == super::find::LANE && by_lane(&x["line"]))
    };
    let holds = |r: &Value| {
        let asks = r["asks"].as_str().unwrap_or_default();
        asks.contains(&f.line) || as_lane.is_some_and(|l| asks.contains(l))
    };
    f.kind != super::find::LANE && (found.any(same) || held.iter().any(holds))
}

// The finding `f` with the line that the work has run out, if it holds one, in a finding of its own: what is left of each goal is the
// session's to judge, so that line skips the desk.
// PROCESS: `POOL_TREES_KEPT_BUSY.out_of_work_checked`
fn out_of_work_apart(f: Finding) -> Vec<Finding> {
    if f.kind != super::find::LANE {
        return vec![f];
    }
    let (out, rest): (Vec<&str>, Vec<&str>) =
        f.line.lines().partition(|l| l.starts_with(OUT_OF_WORK));
    let of = |lines: Vec<&str>| {
        (!lines.is_empty()).then(|| Finding {
            kind: f.kind,
            line: lines.join("\n"),
            evidence: json!({"lines": lines.len()}),
        })
    };
    [of(out), of(rest)].into_iter().flatten().collect()
}

// One step of the desk at `now`: `found`, what holds now, laid on it but for what cannot wait and a stall too young ([`settle::stood`]), each
// helper's end read and one started on what is new. What wakes the session, which [`told`] forgets once it is said.
//
// # Errors
// The desk or the watchdog's log cannot be written.
pub fn step(d: &Desk, now: f64, found: Vec<Finding>) -> Result<Vec<Finding>, String> {
    let (mut out, mut asks): (Vec<_>, Vec<_>) = found
        .into_iter()
        .flat_map(out_of_work_apart)
        .partition(|f| AT_ONCE.contains(&f.kind) || f.line.starts_with(OUT_OF_WORK));
    // on the list before the wake, which names the news too: one who thinks it can wait would else be the only one to know
    for news in out.iter().filter_map(|f| f.evidence[stuck::GM].as_str()) {
        owed_due::news::keep(d.common, owed_due::news::secs(now), news, true)?;
    }
    let busy = helpers(d, now)?;
    if !asks.is_empty() {
        let log = state::since(d.common, now - super::stall::AGAIN_S);
        let held = [RUN, NEXT].into_iter().flat_map(|k| files(d.common, k));
        let held: Vec<Value> = held
            .filter_map(|(_, t)| serde_json::from_str(&t).ok())
            .collect();
        asks.retain(|f| !laid(&log, &held, now, f));
    }
    // while every place is taken a stall is not laid till the last, so that it is asked again as one comes free
    let wait = if busy >= MOST {
        WAIT_S
    } else {
        settle::SETTLE_S
    };
    let (asks, stalls) = settle::stood(d.common, now, wait, asks)?;
    for (at, f) in &stalls {
        lay(d.common, *at, &f.line)?;
    }
    let lines: Vec<&str> = asks.iter().map(|f| f.line.as_str()).collect();
    lay(d.common, now, &lines.join("\n"))?;
    untold::laid(d.common, &lines.join("\n"));
    let asks: Vec<Finding> = asks
        .into_iter()
        .chain(stalls.into_iter().map(|(_, f)| f))
        .collect();
    if !asks.is_empty() {
        // as a wake's line, marked: what was found is then not found again before its time
        let line = json!({"utc": stamp(now), "t": now, "event": "wake", (state::DESK): true, "found": super::said(&asks)});
        record(d.common, &line)?;
    }
    standing(d.common, now)?;
    start(d, now, busy)?;
    out.extend(files(d.common, TOLD).into_iter().map(|(_, line)| Finding {
        kind: EVENT,
        line,
        evidence: json!({}),
    }));
    Ok(out)
}

// Makes the scratch folder of one helper in `tmp`, `desk-<number>`: the first number from the time `now` that no folder has, so that two
// started in one second have one each, and a folder a helper deleted is not given to a later one.
// PROCESS: `COORDINATOR_KEPT_AWAKE.desk_deletes_nothing`
fn scratch(tmp: &Path, now: f64) -> Result<String, String> {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a clock's seconds, never negative"
    )]
    let mut n = now as u64;
    loop {
        let at = tmp.join(format!("desk-{n}"));
        match std::fs::create_dir(&at) {
            Ok(()) => return Ok(at.to_string_lossy().into_owned()),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(format!("its scratch folder {}: {e}", at.display())),
        }
    }
}

// Starts `agent` for the clone of `common` in the coordinator's tree, whose filings then go the way the session's do: the helper or the
// reader with a scratch folder of its own ([`scratch`]), named in its prompt and to the guard on its deletions, or an agent of [`super::looks`].
//
// # Errors
// Why none starts: the runner starts no agents (`run-dispatch`), the container has no room, its folder cannot be made, or the program did not start.
pub fn live(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    agent: &str,
    prompt: &str,
) -> Result<dispatch::Sent, String> {
    let program = dispatch::program(env, crate::gate::exe().is_none())
        .filter(|_| karo_lane::tiers::run_dispatches(common) && dispatch::run::room(common, env))
        .ok_or("none could start, by make tiers (run-dispatch) or for want of memory")?;
    let tree = karo_text::layout::Layout::from_common(common).coordinator();
    let at = At {
        common,
        env,
        now: "",
    };
    if ![AGENT, READER].contains(&agent) {
        let cmd = agent_command(at, &tree, (&program, agent));
        return dispatch::start_asked(common, &tree, agent, &cmd, (prompt, &[]));
    }
    let tmp = env("SCRATCH_SWEEP_TMP");
    let own = scratch(
        Path::new(tmp.as_deref().unwrap_or("/tmp")),
        karo_os::iso::now(),
    )?;
    let prompt = format!("{prompt}\n\nYour scratch folder, made for you alone: {own}");
    let cmd = agent_command(at, &tree, (&program, agent));
    // fed, not an argument: a helper's `pgrep -f` for words of its ask would else find the helper
    dispatch::start_asked(common, &tree, agent, &cmd, (&prompt, &[(SCRATCH, &own)]))
}

// `karo-gate lane desk` (`make desk ASK="<what>" | EVERY=<file>|none`): an ask laid on the desk at `now` for the next step to hand to a
// helper, or the standing one kept or taken off; a path is read from `cwd`.
#[must_use]
pub fn cli(common: &Path, cwd: &Path, asked: [Option<String>; 2], now: f64) -> Reply {
    let [ask, every] = asked.map(|a| a.map(|a| a.trim().to_owned()).filter(|a| !a.is_empty()));
    let kept = dir(common).join(STANDING);
    let done = match (ask, every.as_deref()) {
        (Some(ask), None) => lay(common, now, &format!("{BY_HAND} {ask}")).map(|()| {
            "desk: laid - a helper takes it within the minute; it wakes the session only with what the session alone can do or news that work stands still\n"
        }),
        (None, Some("none")) => {
            let _ = std::fs::remove_file(kept);
            Ok("desk: the standing ask is off\n")
        }
        (None, Some(file)) => std::fs::read_to_string(cwd.join(file))
            .and_then(|text| {
                std::fs::create_dir_all(dir(common))?;
                std::fs::write(kept, text)
            })
            .map(|()| "desk: the standing ask is kept, and laid each 30 minutes\n")
            .map_err(|e| format!("desk: {file}: {e}")),
        _ => {
            let usage = "desk: give one of ASK=\"<what a helper is to do or find out>\" and EVERY=<a file with the standing ask, or none>\n";
            return reply(String::new(), usage.to_owned(), 2);
        }
    };
    match done {
        Ok(said) => reply(said.to_owned(), String::new(), 0),
        Err(e) => reply(String::new(), format!("{e}\n"), 1),
    }
}

#[cfg(test)]
pub(super) mod tests;
