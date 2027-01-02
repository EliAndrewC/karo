// The turns that the GM did not start and that drew a line on their screen all the same, by the hour (`make screen-turns`): the number of
// their complaint that the session is chatty (S1842). The words shown were counted before it, and fell by nine tenths while the GM
// complained four times more, since each such turn still draws its notice and its tool lines.
//
// From 2026-12-25 to 2026-12-28 a mark told the GM's news from the rest, and a turn that carried it is left out (S1588). Since then all is
// shown with no mark (S2284), so every turn that drew a line counts, one with news too. The screen itself is recorded nowhere, so a line is known by what
// draws one: the notice that opened the turn, a text shown, a call of a tool.
//
// Whether a hook's wake was needed stands at the end of its line (the look at finished tasks counts by it, the `pace` crate): what the session
// said of it, to 2026-12-29, and since then what its turn did, since the line it wrote stood on the GM's screen (S2916).
//
// `BY CAUSE` gives the turns of each cause by the hour, every cause named: a change that takes away the wakes of one kind is judged
// by that kind, since most of all the turns are the ends of the session's own commands, which it cannot move (S2574).
//
// The last line is what a complaint's number is read by (the escalation guard's `complaint.rs`): `NUMBER <a figure> WORK <a count>`. The work
// is the jobs and agents that ended, since a night with none is quiet with nothing mended.
// The line before it gives the same figure with its standard error, for the looks at landed changes, which read the first `NUMBER` (S2714): the last
// keeps the form its other readers take.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use karo_gate_core::scatter;
use karo_gate_core::Reply;
use karo_lane_facts::shown;
use serde_json::Value;

use super::{cause, commands, holds, once, text, theirs, wrote, CAUSES};
use crate::watchdog::reply;

// The causes whose own notice is a line on the screen.
const DRAWN: [&str; 5] = ["command", "agent", "hook", "watchdog", "news"];

// The causes that are a hook's wake.
const HOOKS: [&str; 3] = ["hook", "watchdog", "news"];

// A turn the GM did not start.
#[derive(Debug, Default)]
struct Turn {
    at: String,
    by: &'static str,
    texts: u64,
    calls: u64,
    // the words of its longest text
    words: u64,
    held: bool,
    news: bool,
    // what the session said of the wake: needed, or not
    verdict: Option<String>,
}

impl Turn {
    fn drew(&self) -> bool {
        !self.news && (DRAWN.contains(&self.by) || self.texts + self.calls > 0)
    }

    // What the session said of the wake; where it said nothing, whether a hook's wake had it do or tell anything: a call of a tool, or a text of
    // more than the one word it ends in where nothing is news. A wake answered in words alone was needed, as one that asks for a reason or a fix
    // is; one it looked into and left counts as needed. None where no hook woke it.
    // PROCESS: GM_ESCALATIONS_FILTERED.wake_said
    fn judged(&self) -> Option<String> {
        let did = match (self.calls, self.words) {
            (0, 0 | 1) => "NOT NEEDED: it did and told nothing".to_owned(),
            (0, n) => format!("NEEDED: {n} words told"),
            (n, _) => format!("NEEDED: {n} tool calls"),
        };
        let woken = HOOKS.contains(&self.by).then_some(did);
        self.verdict.clone().or(woken)
    }
}

// The turns of a transcript's window as they are read.
#[derive(Default)]
struct Seen {
    turns: Vec<Turn>,
    // whether the last of `turns` still runs: not where the GM has the turn, nor before the window's first
    open: bool,
}

impl Seen {
    fn add(&mut self, r: &Value) {
        let by = (r["type"] == "user").then(|| cause(r)).flatten();
        match (theirs(r, by), by) {
            (Some(true), _) => {
                // one they write into while it runs is theirs
                if self.open && by.is_none() {
                    self.turns.pop();
                }
                self.open = false;
            }
            (Some(false), Some(by)) => {
                let at = r["timestamp"].as_str().unwrap_or_default().to_owned();
                self.turns.push(Turn {
                    at,
                    by,
                    ..Turn::default()
                });
                self.open = true;
            }
            _ => {}
        }
        let Some(turn) = self.turns.last_mut().filter(|_| self.open) else {
            return;
        };
        turn.held |= holds(r);
        if r["type"] == "assistant" {
            let (words, texts, _) = wrote(r, turn.held);
            turn.texts += texts;
            turn.words = turn.words.max(words);
            turn.calls += commands(r);
            let marked = text(&r["message"]["content"]).is_some_and(|t| shown::marked(&t));
            turn.news |= turn.held && marked;
            let said = text(&r["message"]["content"]).and_then(|t| shown::verdict_within(&t));
            turn.verdict = turn.verdict.take().or(said);
        }
    }
}

// The moment of a transcript's line, read without parsing the line: most lie outside the window. The last on it, since a record's own
// stands after its content.
fn moment(line: &str) -> Option<&str> {
    let key = "\"timestamp\":\"";
    let from = line.rfind(key)? + key.len();
    line.get(from..from + 19)
}

impl Reads for Seen {
    // PROCESS: NONE
    const BACK_S: f64 = 0.0;

    fn line(&mut self, line: &str, _inside: bool) {
        if let Ok(r) = serde_json::from_str(line) {
            self.add(&r);
        }
    }
}

// What reads a transcript line by line: each `inside` the window, and each of the [`Reads::BACK_S`] seconds before it.
pub(super) trait Reads: Default {
    const BACK_S: f64;
    // One that has read nothing, of the clone at `_common`.
    fn of(_common: &Path) -> Self {
        Self::default()
    }
    fn line(&mut self, line: &str, inside: bool);
}

// `transcript` read on into `into` from `back` to `until`, the window opening at `since`, each a time as the transcript writes it; a record
// already `seen` is passed over.
fn window<R: Reads>(
    transcript: &Path,
    [back, since, until]: [&str; 3],
    seen: &mut HashSet<String>,
    into: &mut R,
) -> std::io::Result<()> {
    for line in BufReader::new(std::fs::File::open(transcript)?).split(b'\n') {
        let bytes = line?;
        let line = String::from_utf8_lossy(&bytes);
        let Some(m) = moment(&line).filter(|m| back <= *m && *m < until) else {
            continue;
        };
        if once::uuid(&bytes).is_none_or(|u| seen.insert(u)) {
            into.line(&line, since <= m);
        }
    }
    Ok(())
}

// The hours from `since` to `until`, `now` where that is empty, and every session's transcripts read by an `R` of its own, its copies as one ([`once`]); the refusal
// of the target `name` where they are no stretch of time or a transcript cannot be read.
pub(super) fn read<R: Reads>(
    common: &Path,
    name: &str,
    (since, until): (&str, &str),
    now: &str,
) -> Result<(f64, Vec<R>), Reply> {
    let until = if until.is_empty() { now } else { until };
    let refused = |why: String| reply(String::new(), format!("{name}: {why}\n"), 2);
    let time = karo_os::iso::parse;
    let (opens, hours) = match (time(since), time(until)) {
        (Some(a), Some(b)) if a < b => (a, (b - a) / 3600.0),
        _ => {
            return Err(refused(format!(
                "SINCE=\"{since}\" UNTIL=\"{until}\" is no stretch of time, as 2026-12-25T22:03:00Z"
            )))
        }
    };
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a Unix time in whole seconds, long after 1970; one before it would saturate to 0"
    )]
    let back = karo_os::iso::utc((opens - R::BACK_S) as u64);
    let times = [&back, since, until].map(|t| t.trim_end_matches('Z'));
    // a transcript the harness has deleted holds nothing of the window
    let files = karo_lane_facts::turns::transcripts(common);
    let mut left: Vec<PathBuf> = files.into_iter().filter(|t| t.exists()).collect();
    let (mut read, mut seen) = (Vec::new(), HashSet::new());
    while let Some(first) = left.first().cloned() {
        let (copies, others): (Vec<_>, _) = left
            .into_iter()
            .partition(|t| t.file_name() == first.file_name());
        left = others;
        let mut one = R::of(common);
        for at in copies {
            window(&at, times, &mut seen, &mut one)
                .map_err(|e| refused(format!("{} could not be read: {e}", at.display())))?;
        }
        read.push(one);
    }
    Ok((hours, read))
}

// `make screen-turns SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    let (hours, seen) = match read::<Seen>(common, "screen-turns", asked, now) {
        Ok(read) => read,
        Err(refused) => return refused,
    };
    let turns: Vec<Turn> = seen.into_iter().flat_map(|s| s.turns).collect();
    let drew: Vec<&Turn> = turns.iter().filter(|t| t.drew()).collect();
    let ended = |t: &&Turn| ["command", "agent"].contains(&t.by);
    let mut said = String::new();
    for t in &drew {
        let verdict = t.judged().map(|v| format!(", {v}"));
        let _ = writeln!(
            said,
            "{} {}: {} texts shown, {} tool calls{}",
            t.at,
            t.by,
            t.texts,
            t.calls,
            verdict.unwrap_or_default()
        );
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "a count of a list's entries, far below 2^52"
    )]
    let rate = |n: usize| n as f64 / hours;
    let error = |n: usize| scatter::behind(scatter::rate(n, hours));
    // all but the GM's own, which are none of these
    // PROCESS: GM_ESCALATIONS_FILTERED.gm_news_kept
    let causes: Vec<String> = CAUSES[1..]
        .iter()
        .map(|(by, _)| {
            let of = drew.iter().filter(|t| t.by == *by).count();
            format!("{by} {:.1}{}", rate(of), error(of))
        })
        .collect();
    let _ = writeln!(
        said,
        "{} of the {} turns the GM did not start drew a line on their screen, in {hours:.1} hours\nBY CAUSE, an hour: {}\nNUMBER {:.1}{}, with its standard error\nNUMBER {:.1} WORK {}",
        drew.len(),
        turns.len(),
        causes.join(", "),
        rate(drew.len()),
        error(drew.len()),
        rate(drew.len()),
        turns.iter().filter(ended).count()
    );
    reply(said, String::new(), 0)
}

#[cfg(test)]
pub(super) mod tests;
