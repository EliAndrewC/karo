// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// The minutes in which the status line counted as queued a task that could not start (`make queued-unstartable`, S3098): the number of the
// GM's complaint of 2026-12-30, "why do I see `1 designated queued`?", who wants a task behind another to show and one that waits for a
// date or a count not to.
//
// What was shown is what counts ([`kept`]), a line gone out of date too; how each counted task stood is read from the records ([`records`]).
// Beside the number stand the other ways to be wrong: a task missing that waits only on one under way, the count gone from the line, and
// the minutes that no record tells of, which are never read as good.
//
// A COUNT GONE FROM THE LINE, or told in words nobody can read ([`kept::number`]), leaves the counted tasks to judge the minute by: bad where one
// could not start, else not known, and never good (S3782).
//
// BEFORE THE LOG the count is worked out again, up to [`MENDED`] alone: till then it took in each designated task held off by its stopped
// builder, which is the fault the GM met. From then to the log's first row nothing tells what was shown.
//
// The last line is `NUMBER <minutes an hour> WORK <builders started>`, so that a stopped pool is not read as good.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_lane::pool_hold;

use crate::passed_over::past::{Asks, Past, STAGING};
use crate::passed_over::{stretch, utc, Clone, Stretch};
use crate::watchdog::reply;
pub use kept::keep;
use kept::Row;
use records::{Cause, Records, Stood};

mod kept;
mod records;

// When S2719 reached the tools the line is made with: the count leaves out since then what a stopped builder held off.
const MENDED: &str = "2026-12-30T16:35:20Z";

// What one moment of a stretch came to. Two alike are one line of the report.
#[derive(Debug, Clone, PartialEq, Default)]
struct Moment {
    // what the line said; none where no record tells
    said: Option<String>,
    // the counted tasks that could not start, each why
    bad: BTreeMap<String, (Cause, String)>,
    missing: Vec<String>,
    // tasks were counted and the line showed no number
    unsaid: bool,
}

// The sums of a stretch, in seconds.
#[derive(Default)]
struct Sums {
    bad: f64,
    // by a cause other than the pause
    unpaused: f64,
    task: f64,
    causes: BTreeMap<Cause, f64>,
    missing: f64,
    unsaid: f64,
    known: f64,
    worked_out: f64,
}

// The moment `at` by the log's row `row`.
fn logged(r: &Records, row: &Row, at: f64) -> Moment {
    // a row from before S3782 has none where another word than `queued` stood by the number
    let shown = row
        .shown
        .or_else(|| kept::number(&row.said, row.tasks.len()));
    let mut m = Moment {
        said: Some(shown.map_or_else(|| "no count".to_owned(), |n| format!("{n} queued"))),
        unsaid: shown.is_none() && !row.tasks.is_empty(),
        ..Moment::default()
    };
    if m.unsaid {
        m.said = Some(format!("no count, its words `{}`", row.said));
    }
    for t in &row.tasks {
        match r.stood(t, at, &row.held, Some(&row.tasks)) {
            Stood::Cannot(c, why) => {
                m.bad.insert(t.clone(), (c, why));
            }
            Stood::Can { .. } if row.paused => {
                let why = Cause::Pause.said().to_owned();
                m.bad.insert(t.clone(), (Cause::Pause, why));
            }
            Stood::Can { .. } => {}
        }
    }
    if let Some(n) = shown.filter(|n| *n > row.tasks.len()) {
        let name = format!("{} unnamed", n - row.tasks.len());
        let why = "the log does not name them".to_owned();
        m.bad.insert(name, (Cause::Unknown, why));
    }
    for t in r.members() {
        let counted = row.tasks.contains(&t) || r.maybe_held(&t, at);
        if !counted && r.stood(&t, at, &row.held, Some(&row.tasks)) == (Stood::Can { behind: true })
        {
            m.missing.push(t);
        }
    }
    m
}

// The moment `at` worked out again from the records, before there was a log. Only a task held off by its own builder is taken as counted:
// one behind it was counted too where no hold stood on it, and when a hold lifted since began is in no log.
fn worked_out(r: &Records, at: f64) -> Moment {
    let members = r.members().into_iter();
    let bad = members.filter(|t| !r.held(t, at));
    let bad = bad.filter_map(|t| match r.stood(&t, at, &[], None) {
        Stood::Cannot(Cause::HeldOff, why) if !why.starts_with("behind ") => {
            let may = if r.maybe_held(&t, at) {
                "; a hold lifted since may have stood on it and left it out"
            } else {
                ""
            };
            Some((t, (Cause::HeldOff, why + may)))
        }
        _ => None,
    });
    Moment {
        said: Some("worked out again, not read".to_owned()),
        bad: bad.collect(),
        ..Moment::default()
    }
}

// The stretch `s` judged from moment to moment, each with its start and end.
fn judged(s: &Stretch, r: &mut Records, rows: &[Row]) -> (Vec<(f64, f64, Moment)>, Sums) {
    let since: Vec<f64> = rows.iter().map(|w| karo_os::iso::epoch(&w.utc)).collect();
    let mended = karo_os::iso::epoch(MENDED);
    let mut times = r.times();
    times.extend(&since);
    times.extend([s.from, mended]);
    times.retain(|t| (s.from..s.to).contains(t));
    times.sort_by(f64::total_cmp);
    times.dedup();
    let mut out: Vec<(f64, f64, Moment)> = Vec::new();
    let mut sums = Sums::default();
    for (i, at) in times.iter().copied().enumerate() {
        let end = times.get(i + 1).copied().unwrap_or(s.to);
        r.go_to(at);
        let row = since.partition_point(|t| *t <= at);
        let m = if row > 0 {
            logged(r, &rows[row - 1], at)
        } else if at < mended && !r.designated.is_empty() {
            sums.worked_out += end - at;
            worked_out(r, at)
        } else {
            Moment::default()
        };
        sums.add(&m, end - at);
        match out.last_mut() {
            Some((_, to, last)) if *last == m => *to = end,
            _ => out.push((at, end, m)),
        }
    }
    (out, sums)
}

impl Sums {
    fn add(&mut self, m: &Moment, secs: f64) {
        if m.said.is_none() {
            return;
        }
        // where the best that can be said is that a task may have been able to start, or that the line showed no count, the minute is not
        // known, and never good
        let sure = m.bad.values().any(|(c, _)| *c != Cause::Unknown);
        let good = m.bad.is_empty() && !m.unsaid;
        self.known += if sure || good { secs } else { 0.0 };
        self.missing += if m.missing.is_empty() { 0.0 } else { secs };
        self.unsaid += if m.unsaid { secs } else { 0.0 };
        for c in Cause::ALL {
            let n = m.bad.values().filter(|(b, _)| *b == c).count();
            if n > 0 {
                *self.causes.entry(c).or_default() += secs;
            }
            if c != Cause::Unknown {
                #[expect(clippy::cast_precision_loss, reason = "a few hundred tasks")]
                let n = n as f64;
                self.task += secs * n;
            }
        }
        let by = |skip: &[Cause]| m.bad.values().any(|(c, _)| !skip.contains(c));
        self.bad += if by(&[Cause::Unknown]) { secs } else { 0.0 };
        let paused = [Cause::Unknown, Cause::Pause];
        self.unpaused += if by(&paused) { secs } else { 0.0 };
    }
}

// The report: a line a stretch with something wrong, the minutes of each cause, and the number.
fn report(s: &Stretch, all: &[(f64, f64, Moment)], sums: &Sums, started: usize) -> String {
    let mut out = String::new();
    let min = |secs: f64| secs / 60.0;
    for (from, to, m) in all {
        let when = format!("{} to {}", utc(*from), utc(*to));
        let Some(said) = &m.said else {
            let _ = writeln!(out, "{when}: not known, no record of what the line showed");
            continue;
        };
        if m.bad.is_empty() && m.missing.is_empty() && !m.unsaid {
            continue;
        }
        let _ = write!(out, "{when}: {said}");
        for (t, (_, why)) in &m.bad {
            let _ = write!(out, "; {t}: {why}");
        }
        if !m.missing.is_empty() {
            let _ = write!(
                out,
                "; missing, each behind a task under way or able to start: {}",
                m.missing.join(", ")
            );
        }
        out.push('\n');
    }
    for c in Cause::ALL {
        let secs = sums.causes.get(&c).copied().unwrap_or_default();
        let _ = writeln!(out, "{:.1} minutes: {}", min(secs), c.said());
    }
    let whole = s.to - s.from;
    let _ = writeln!(
        out,
        "{:.1} task-minutes in {:.1} minutes, {:.1} of them by more than the pool's pause; the minutes not known whether a task could start are in none of these\n\
         {:.1} minutes: a designated task behind one under way was missing from the count; one that DROP= took off may be among them\n\
         {:.1} minutes: tasks were counted and the line showed no count\n\
         {:.1} of {:.1} minutes not known, by no record, by tasks nobody can tell of or by a count gone from the line, left out of the hours the number is over",
        min(sums.task),
        min(sums.bad),
        min(sums.unpaused),
        min(sums.missing),
        min(sums.unsaid),
        min(whole - sums.known),
        min(whole)
    );
    if sums.worked_out > 0.0 {
        let _ = writeln!(
            out,
            "{:.1} minutes worked out again from the records, by the fault the count had until {MENDED}: a designated task its stopped builder held off was counted. \
             Not known of them: the number shown, the tasks behind such a one, and a count kept up to five minutes after its task started, and a ruling, a question for the GM, a parked stage or an overhaul's trials that held one",
            min(sums.worked_out)
        );
    }
    if sums.known > 0.0 {
        let rate = min(sums.bad) / (sums.known / 3600.0);
        let _ = writeln!(out, "NUMBER {rate:.1} WORK {started}");
    } else {
        out.push_str("no number: no minute of it is known\n");
    }
    out
}

// `make queued-unstartable SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    cli_in(common, asked, now, &Clone(common))
}

fn cli_in(common: &Path, asked: (&str, &str), now: &str, asks: &dyn Asks) -> Reply {
    let refused = |why: String| reply(String::new(), format!("queued-unstartable: {why}\n"), 2);
    let s = match stretch(asked, now) {
        Ok(s) => s,
        Err(why) => return refused(why),
    };
    let lane = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let mut texts = Vec::new();
    for log in [common.join(karo_text::names::POOL_LOG), lane] {
        match std::fs::read(&log) {
            Ok(bytes) => texts.push(String::from_utf8_lossy(&bytes).into_owned()),
            Err(e) => return refused(format!("{} could not be read: {e}", log.display())),
        }
    }
    let Some(past) = Past::read(asks, s.since, s.until) else {
        return refused(format!(
            "{} could not be read from {} on",
            *STAGING, s.since
        ));
    };
    let mut r = Records::new(past, &texts[0], &texts[1], pool_hold::read(common));
    let started = r.started(s.from, s.to);
    let (all, sums) = judged(&s, &mut r, &kept::rows(common));
    reply(report(&s, &all, &sums, started), String::new(), 0)
}

#[cfg(test)]
mod tests;
