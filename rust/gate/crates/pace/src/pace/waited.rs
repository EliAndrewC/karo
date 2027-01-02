// THE LONGEST WAIT FOR `develop` (`make promotion-wait`, S2464): the number of the GM's complaint of 2026-12-28, that promotion had been stuck for
// over an hour. It is the most minutes that any one change had waited on `staging` at any moment of a stretch, those still waiting with them. The
// mean of `make pace` ([`super::promotion`]) holds only what arrived, and small changes let past a stuck one better a mean.
//
// - A change is `promotion.rs`'s, but for the merges that bring what `develop` holds back onto `staging` ([`BACK`]): nothing in them waits.
// - Its wait ends when `develop` holds it, or when the lane took it out. Records and filings are laid onto `develop` past the work that waits, by a
//   commit beside `staging`'s line ([`LAID`]) or as a `laid` line of the log, and a stuck promotion is moved by hand at times ([`BY_HAND`]). One put back with the same lines was not at fault, so its wait runs from
//   its first landing. Only a `revert` line of the log is a taking out: an `eject` line says which change is blamed, and one whose revert could
//   not be made stays on `staging` and waits on; one that came back with other lines counts anew and is named beside, as a taking out must not begin a wait again unseen.
// - Paperwork so laid waits for no promotion, so it is no work done and ends no stop of `develop`: both would look good with promotion stuck.
// - All is read as it was at the end of the stretch: what arrived or was taken out later is not known to it.
//
// The last line is what a complaint's number is read by (the escalation guard's `complaint/number.rs`): `NUMBER <minutes> WORK <changes landed>`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

use super::finished::branch;
use super::promotion::{commits, end, landings, log, Change, Log, BACK};
use super::{git, utc};

// How far before the stretch the moves are read: the reading begins at what `develop` held then, so a change that waited longer is still in it.
// PROCESS: GUESS
const BACK_S: f64 = 86_400.0;
// The waits that have a line of their own.
// PROCESS: NONE - how much a report prints
const LONGEST: usize = 10;
// How long `develop` takes nothing before it is told: as in `stood.rs`.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
const STRETCH_S: f64 = 3_600.0;
// How the lane's subjects open for its reverts, which are no work waiting.
// PROCESS: NONE - the lane's own words
const REVERT: &str = "eject: revert ";

// How the subjects of two of the merges of `develop` into `staging` open, whose merged side was where `develop` had been put.
// PROCESS: NONE - the lane's own words
const BY_HAND: [&str; 2] = [BACK[0], BACK[2]];
// How the lane's subject opens for the records and filings that it lays onto `develop` as a commit of their own, and what follows the commit
// of `staging` whose files they are.
const LAID: (&str, &str) = ("file-staged: staging's ", " laid onto develop ");
// What of a taken-out change's lines another must hold to be it come back: a mend keeps most of them.
// PROCESS: GUESS
const SAME_WORK: f64 = 0.5;

// When a landing reached `develop`, and whether as paperwork laid there past promotion; none for one that has not.
pub(super) type Reached = Option<(f64, bool)>;

#[derive(Clone, Copy, PartialEq)]
enum End {
    Waits,
    // when, and whether as paperwork laid there past promotion
    Arrived(f64, bool),
    Out(f64),
}

struct Wait {
    hash: String,
    subject: String,
    // those it touched outside `specs/`
    files: Vec<String>,
    landed: f64,
    end: End,
    // what the lane's lines of its taking out call it: its repair, and the task it ticked, as a subject opens with it
    called: Vec<String>,
    // landed first at `landed`, was taken out, and came back with the same lines
    put_back: bool,
}

impl Wait {
    // When it ended, `until` for one that had not.
    fn over(&self, until: f64) -> f64 {
        match self.end {
            End::Waits => until,
            End::Arrived(t, _) | End::Out(t) => t,
        }
    }

    fn minutes(&self, until: f64) -> f64 {
        (self.over(until) - self.landed).max(0.0) / 60.0
    }

    fn name(&self) -> String {
        format!(
            "{} {}",
            self.hash.get(..10).unwrap_or_default(),
            self.subject
        )
    }
}

// The newest place on `place`'s line that the move `v` carried. A mended promotion is a commit beside the line, so what it holds of it is asked.
fn carried(
    common: &Path,
    place: &HashMap<&str, usize>,
    v: &Value,
) -> Result<Option<usize>, String> {
    if let Some(n) = place.get(end(v)) {
        return Ok(Some(*n));
    }
    holding(
        common,
        place,
        (v["from"].as_str().unwrap_or_default(), end(v)),
    )
}

// The newest place on the line that `to` holds and `from` does not.
fn holding(
    common: &Path,
    place: &HashMap<&str, usize>,
    (from, to): (&str, &str),
) -> Result<Option<usize>, String> {
    let all = git(common, &["log", &format!("{from}..{to}"), "--format=%H"])?;
    Ok(all.lines().filter_map(|h| place.get(h).copied()).max())
}

// What `develop` held since `since`, the oldest first, each as the time and a commit it stood at or had come from: the lane's moves and laid
// lines, the lane's own commits that laid paperwork there, and where a move by hand had put it.
pub(super) fn stood(common: &Path, log: &Log, since: &str) -> Vec<(f64, String)> {
    let told = log.moves.iter().chain(&log.laid);
    let mut all: Vec<(f64, String)> = told.map(|(t, v)| (*t, end(v).to_owned())).collect();
    let since = format!("--since={since}");
    let grep = BY_HAND.map(|b| format!("--grep=^{b}"));
    let hand = [
        &branch(common),
        "--first-parent",
        &since,
        &grep[0],
        &grep[1],
    ];
    let hand = commits(common, &hand).unwrap_or_default();
    all.extend(hand.iter().map(|c| (c.at, format!("{}^2", c.commit.0))));
    let (on, grep) = (
        karo_project::text("{branches.develop}"),
        format!("--grep=^{}", LAID.0),
    );
    let own = commits(common, &[&on, "--no-merges", &since, &grep]).unwrap_or_default();
    all.extend(own.into_iter().map(|c| (c.at, c.commit.0)));
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all
}

// The records and filings of `range` laid onto `develop` as commits of their own: each landing whose every file is among those laid, as they
// stood at a commit of `staging` that holds it, was on `develop` from then.
fn laid(common: &Path, range: &str, line: &[Change], at: &mut [Reached]) -> Result<(), String> {
    let grep = format!("--grep=^{}", LAID.0);
    for own in commits(common, &[range, "--no-merges", &grep])? {
        let of = own
            .commit
            .1
            .strip_prefix(LAID.0)
            .and_then(|s| s.split_once(LAID.1));
        let held = of.and_then(|(of, _)| line.iter().position(|c| c.commit.0.starts_with(of)));
        let Some(held) = held else { continue };
        let files: BTreeSet<&String> = own.commit.2.iter().collect();
        for (c, at) in line.iter().zip(at.iter_mut()).take(held + 1) {
            let late = at.is_none_or(|(t, _)| t > own.at);
            if late && !c.commit.2.is_empty() && c.commit.2.iter().all(|f| files.contains(f)) {
                *at = Some((own.at, true));
            }
        }
    }
    Ok(())
}

// When each landing of `line`, the oldest first, reached `develop`, which held `from` at `start`; and the moves git cannot read any more.
fn arrivals(
    common: &Path,
    line: &[Change],
    log: &Log,
    (from, start): (&str, f64),
) -> (Vec<Reached>, usize) {
    let hashes = line.iter().enumerate();
    let place: HashMap<&str, usize> = hashes.map(|(n, c)| (c.commit.0.as_str(), n)).collect();
    let told = log.moves.iter().map(|m| (m, false));
    let told = told.chain(log.laid.iter().map(|m| (m, true)));
    let mut reached: Vec<((f64, bool), Result<Option<usize>, String>)> = told
        .map(|((t, v), past)| {
            // of the moves up to `start`, only one whose end is on the line counts: a later one had moved an older snapshot again
            let n = if *t > start {
                carried(common, &place, v)
            } else {
                Ok(place.get(end(v)).copied())
            };
            ((*t, past), n)
        })
        .collect();
    let by_hand = |c: &&Change| BY_HAND.iter().any(|b| c.commit.1.starts_with(b));
    reached.extend(line.iter().filter(by_hand).map(|c| {
        let side = format!("{}^2", c.commit.0);
        ((c.at, false), holding(common, &place, (from, &side)))
    }));
    reached.sort_by(|a, b| a.0 .0.total_cmp(&b.0 .0));
    let (mut at, mut lost) = (Vec::new(), 0);
    for (t, n) in reached {
        match n {
            Ok(Some(n)) if n >= at.len() => at.resize(n + 1, Some(t)),
            Ok(_) => {}
            Err(_) => lost += 1,
        }
    }
    at.resize(line.len(), None);
    for (t, hash) in &log.fixes {
        if let Some(own) = place.get(hash.as_str()).map(|n| &mut at[*n]) {
            if own.is_none_or(|(a, _)| a > *t) {
                *own = Some((*t, false));
            }
        }
    }
    (at, lost)
}

// The landings of `staging` up to `now` that `develop` did not hold at `since`, the oldest first, each with when it got there, and how many moves
// git cannot read any more. Where the last move before `since` is gone, they begin at the first later one that git can read; none where none is.
pub(super) fn held(
    common: &Path,
    log: &Log,
    (since, now): (f64, f64),
) -> Option<(Vec<(Change, Reached)>, usize)> {
    let before = log.moves.iter().rfind(|(t, _)| *t < since);
    let later = log.moves.iter().filter(|(t, _)| *t >= since);
    let later = later.filter_map(|(_, v)| Some((v["from"].as_str()?, since - 1.0)));
    let ends = |m: Option<&'_ (f64, Value)>| m.map(|(t, v)| (end(v).to_owned(), *t));
    let starts = ends(before)
        .into_iter()
        .chain(later.map(|(from, t)| (from.to_owned(), t)))
        .chain(ends(log.moves.last()));
    let tip = branch(common);
    let of = |(from, start): (String, f64)| {
        let range = format!("{from}..{tip}");
        let mut line = landings(common, &range).ok()?;
        line.retain(|c| c.at < now);
        line.reverse();
        let (mut at, lost) = arrivals(common, &line, log, (&from, start));
        laid(common, &range, &line, &mut at).ok()?;
        // one laid after `now` had not got there then
        let at = at.into_iter().map(|a| a.filter(|(t, _)| *t < now));
        Some((line.into_iter().zip(at).collect(), lost))
    };
    starts.into_iter().find_map(of)
}

// The lines that the commit `hash` adds and takes away, with the files they are in, those under `specs/` left out as its tick is made anew: the
// same for one put back unchanged.
fn lines_of(common: &Path, hash: &str) -> Result<Vec<String>, String> {
    let said = git(common, &["show", "--format=", "--first-parent", "-p", hash])?;
    let mut filing = false;
    let mut own = Vec::new();
    for l in said.lines() {
        if let Some(file) = l.strip_prefix("diff --git a/") {
            filing = file.starts_with("specs/");
        } else if !filing && l.starts_with(['+', '-']) {
            own.push(l.to_owned());
        }
    }
    Ok(own)
}

// The waits of `line`, those put back joined with their first landing.
fn waits(
    common: &Path,
    line: Vec<Change>,
    log: &Log,
    arrived: &[Reached],
) -> Result<Vec<Wait>, String> {
    let word = |v: &Value, k: &str| v[k].as_str().filter(|w| !w.is_empty()).map(str::to_owned);
    let (mut out, mut reverts) = (BTreeMap::<String, f64>::new(), BTreeSet::new());
    let mut called = BTreeMap::<String, Vec<String>>::new();
    for (t, v) in &log.taken {
        if v["event"] == "revert" {
            reverts.extend(word(v, "to"));
            let with = v["with"].as_array().into_iter().flatten();
            let with = with.filter_map(Value::as_str).map(str::to_owned);
            for change in word(v, "reverted").into_iter().chain(with) {
                out.entry(change).or_insert(*t);
            }
        } else if let Some(change) = word(v, "change") {
            // a feature's own `T04` names no one task without its feature
            let task = word(v, "ticked").filter(|t| t.starts_with('S'));
            let own = called.entry(change).or_default();
            own.extend(word(v, "repair"));
            own.extend(task.map(|t| format!("{t}:")));
        }
    }
    let mut all: Vec<Wait> = Vec::new();
    for (c, arrived) in line.into_iter().zip(arrived) {
        if !c.real(&reverts) || c.commit.1.starts_with(REVERT) {
            continue;
        }
        let taken = out.get(&c.commit.0).copied();
        let called = called.remove(&c.commit.0).unwrap_or_default();
        let end = match (*arrived, taken) {
            (a, Some(t)) if a.is_none_or(|(a, _)| a >= t) => End::Out(t),
            (Some((a, past)), _) => End::Arrived(a, past),
            (None, _) => End::Waits,
        };
        let (hash, subject, mut files) = c.commit;
        files.retain(|f| !f.starts_with("specs/"));
        files.sort();
        let mut own = Wait {
            hash,
            subject,
            files,
            landed: c.at,
            end,
            called,
            put_back: false,
        };
        let before =
            |w: &Wait| matches!(w.end, End::Out(t) if t <= own.landed) && w.files == own.files;
        let mut first = None;
        for n in (0..all.len()).rev().filter(|n| before(&all[*n])) {
            if lines_of(common, &all[n].hash)? == lines_of(common, &own.hash)? {
                first = Some(n);
                break;
            }
        }
        if let Some(n) = first {
            own.landed = all.remove(n).landed;
            own.put_back = true;
        }
        all.push(own);
    }
    Ok(all)
}

// What held a wait, each of its minutes in one part, in the order they are told.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Red,
    Ran,
    NoRunner,
    Mending,
    NoRun,
}

// A run of promotion's checks.
struct Run<'a> {
    from: f64,
    to: f64,
    red: bool,
    id: &'a str,
}

// The runs and the runner's stops as the log tells them.
struct Lane<'a> {
    runs: Vec<Run<'a>>,
    // when no runner was there, and whether that was a stop by hand
    off: Vec<(f64, f64, bool)>,
}

impl<'a> Lane<'a> {
    fn of(log: &'a Log, until: f64) -> Self {
        let run = |(t, v): &'a (f64, Value)| Run {
            from: t - v["minutes"].as_f64().unwrap_or_default() * 60.0,
            to: *t,
            red: v["code"].as_i64().is_some_and(|c| c != 0),
            id: v["id"].as_str().unwrap_or_default(),
        };
        let (mut off, mut stopped) = (Vec::new(), None);
        for (t, v) in &log.runner {
            if v["event"] == "stop" {
                let by_hand = v["why"]
                    .as_str()
                    .is_some_and(|w| w.starts_with("make lane-stop"));
                stopped = stopped.or(Some((*t, by_hand)));
            } else if let Some((from, by_hand)) = stopped.take() {
                off.push((from, *t, by_hand));
            }
        }
        off.extend(stopped.map(|(from, by_hand)| (from, until, by_hand)));
        Self {
            runs: log.runs.iter().map(run).collect(),
            off,
        }
    }

    // What held it at the moment `t`.
    fn at(&self, t: f64) -> Part {
        let on = self.runs.iter().find(|r| r.from <= t && t < r.to);
        if let Some(r) = on {
            return if r.red { Part::Red } else { Part::Ran };
        }
        if self.off.iter().any(|(a, b, _)| (*a..*b).contains(&t)) {
            return Part::NoRunner;
        }
        match self.runs.iter().rfind(|r| r.to <= t) {
            Some(r) if r.red => Part::Mending,
            _ => Part::NoRun,
        }
    }

    // The minutes of each part from `from` to `to`, in words; one that rounds to none is left out.
    fn held(&self, from: f64, to: f64) -> String {
        let ends = self.runs.iter().flat_map(|r| [r.from, r.to]);
        let ends = ends.chain(self.off.iter().flat_map(|o| [o.0, o.1]));
        let mut cuts: Vec<f64> = ends
            .filter(|t| from < *t && *t < to)
            .chain([from, to])
            .collect();
        cuts.sort_by(f64::total_cmp);
        let red = self
            .runs
            .iter()
            .filter(|r| r.red && r.from < to && r.to > from);
        let red: BTreeSet<&str> = red.map(|r| r.id).collect();
        let red: Vec<&str> = red.into_iter().collect();
        let parts = [
            (Part::Red, format!("red in {}", red.join(", "))),
            (Part::Mending, "after a red run, till the next".to_owned()),
            (Part::Ran, "in other runs".to_owned()),
            (Part::NoRunner, "with no runner".to_owned()),
            (Part::NoRun, "with a runner and no run".to_owned()),
        ];
        let minutes = |p: Part| {
            let own = cuts
                .windows(2)
                .filter(|w| self.at(f64::midpoint(w[0], w[1])) == p);
            own.map(|w| w[1] - w[0]).sum::<f64>() / 60.0
        };
        let said = parts.iter().map(|(p, words)| (minutes(*p), words));
        let said: Vec<String> = said
            .filter(|(m, _)| *m >= 0.05)
            .map(|(m, words)| format!("{m:.1} {words}"))
            .collect();
        if said.is_empty() {
            return "under 0.1 in all".to_owned();
        }
        said.join("; ")
    }
}

// The stretches over [`STRETCH_S`] in which changes of `all` waited and none arrived, that reach into the hours asked for: from, to, and how many
// waited at the end.
fn stuck(all: &[Wait], (since, until): (f64, f64)) -> Vec<(f64, f64, usize)> {
    let arrived = all.iter().filter_map(|w| match w.end {
        End::Arrived(t, false) => Some(t),
        _ => None,
    });
    let mut marks: Vec<f64> = arrived.chain([0.0, until]).collect();
    marks.sort_by(f64::total_cmp);
    marks.dedup();
    let one = |m: &[f64]| {
        let waited = all
            .iter()
            .filter(|w| w.landed < m[1] && w.over(until) >= m[1]);
        let landed: Vec<f64> = waited.map(|w| w.landed).collect();
        let from = landed.iter().copied().reduce(f64::min)?.max(m[0]);
        (m[1] > since && m[1] - from > STRETCH_S).then_some((from, m[1], landed.len()))
    };
    marks.windows(2).filter_map(one).collect()
}

// Whether `own` is `w`, taken out at `t`, landed again with other lines: by its subject, by the repair or the task that the lane named, or by
// holding [`SAME_WORK`] of its lines. `lines` are `w`'s, those of the `refs.json` that every landing makes anew left out.
fn again(
    common: &Path,
    (w, t): (&Wait, f64),
    lines: &BTreeSet<String>,
    own: &Wait,
) -> Result<bool, String> {
    if own.landed < t {
        return Ok(false);
    }
    let named = |c: &String| {
        let words = own.subject.split(|c: char| !c.is_ascii_alphanumeric());
        own.subject.starts_with(c.as_str()) || words.into_iter().any(|x| x == c)
    };
    if own.subject == w.subject || w.called.iter().any(named) {
        return Ok(true);
    }
    let shares = own
        .files
        .iter()
        .any(|f| !f.ends_with("refs.json") && w.files.contains(f));
    if !shares || lines.is_empty() {
        return Ok(false);
    }
    let theirs: BTreeSet<String> = work_of(common, &own.hash)?;
    let held = u32::try_from(lines.intersection(&theirs).count()).unwrap_or(u32::MAX);
    let all = u32::try_from(lines.len()).unwrap_or(u32::MAX);
    Ok(f64::from(held) >= SAME_WORK * f64::from(all))
}

// The lines of the change `hash` that tell one work from another: those of a few letters are in every change.
fn work_of(common: &Path, hash: &str) -> Result<BTreeSet<String>, String> {
    let telling =
        |l: &String| l.trim_start_matches(['+', '-', ' ']).len() > 12 && !l.contains("refs.json");
    Ok(lines_of(common, hash)?
        .into_iter()
        .filter(telling)
        .collect())
}

// One line for each change taken out in the hours asked for, with what came back of it, and their count.
fn taken_out(common: &Path, all: &[Wait], (since, until): (f64, f64)) -> Result<String, String> {
    let (mut out, mut n, mut mended) = (String::new(), 0, 0);
    for w in all {
        let End::Out(t) = w.end else { continue };
        if t < since {
            continue;
        }
        n += 1;
        let lines = work_of(common, &w.hash)?;
        let mut back = None;
        for own in all {
            if again(common, (w, t), &lines, own)? {
                back = Some(own);
                break;
            }
        }
        let again = back;
        mended += usize::from(again.is_some());
        let again = again.map_or_else(
            || "not landed again".to_owned(),
            |a| format!("landed again with other lines {} as {}, {:.1} minutes from the first landing to its end", utc(a.landed), a.name(), (a.over(until) - w.landed) / 60.0),
        );
        let _ = writeln!(
            out,
            "taken out {}: {}, after {:.1} minutes; {again}",
            utc(t),
            w.name(),
            w.minutes(until)
        );
    }
    let _ = writeln!(out, "{n} changes taken out and not put back unchanged, {mended} of them landed again with other lines");
    Ok(out)
}

fn report(
    common: &Path,
    all: &[Wait],
    log: &Log,
    hours: (f64, f64),
    lost: usize,
) -> Result<String, String> {
    let (since, until) = hours;
    let lane = Lane::of(log, until);
    let mut counted: Vec<&Wait> = all.iter().filter(|w| w.over(until) > since).collect();
    counted.sort_by(|a, b| b.minutes(until).total_cmp(&a.minutes(until)));
    let mut out = String::new();
    for w in counted.iter().take(LONGEST) {
        let end = match w.end {
            End::Waits => "still waiting".to_owned(),
            End::Arrived(t, false) => format!("arrived {}", utc(t)),
            End::Arrived(t, true) => format!("laid there past promotion {}", utc(t)),
            End::Out(t) => format!("taken out {}", utc(t)),
        };
        let back = if w.put_back {
            ", taken out since and put back unchanged"
        } else {
            ""
        };
        let held = lane.held(w.landed, w.over(until));
        let _ = writeln!(
            out,
            "{:.1} minutes: {}; landed {}{back}, {end}; {held}",
            w.minutes(until),
            w.name(),
            utc(w.landed)
        );
    }
    for (from, to, n) in stuck(all, hours) {
        let _ = writeln!(
            out,
            "develop took no change for {:.1} minutes, {} to {}, {n} waiting at the end",
            (to - from) / 60.0,
            utc(from),
            utc(to)
        );
    }
    out += &taken_out(common, all, hours)?;
    for (from, to, _) in lane.off.iter().filter(|o| o.2 && o.1 > since) {
        let _ = writeln!(
            out,
            "promotion stopped by hand {} to {}: {:.1} minutes, which excuse nothing here",
            utc(*from),
            utc(*to),
            (to - from) / 60.0
        );
    }
    if lost > 0 {
        let _ = writeln!(out, "{lost} moves of develop that git cannot read any more: what they carried shows as waiting till the next");
    }
    let landed = counted.iter().filter(|w| w.landed >= since);
    let (papers, landed): (Vec<&&Wait>, Vec<&&Wait>) =
        landed.partition(|w| matches!(w.end, End::Arrived(_, true)));
    let (papers, landed) = (papers.len(), landed.len());
    let middle = counted
        .get(counted.len() / 2)
        .map_or(0.0, |w| w.minutes(until));
    let longest = counted.first().map_or(0.0, |w| w.minutes(until));
    let _ = writeln!(
        out,
        "{landed} changes landed on staging from {} to {} and {} waited there from before, {papers} more were paperwork laid onto develop past promotion; the middle wait {middle:.1} minutes, the longest {longest:.1}\nNUMBER {longest:.1} WORK {landed}",
        utc(since),
        utc(until),
        counted.len() - landed - papers
    );
    Ok(out)
}

// `make promotion-wait SINCE=<since> [UNTIL=<until>]`, `now` where the second is left out or still to come.
//
// # Errors
// The two are no stretch of time, the lane's log cannot be read or begins after it, or git's own words.
pub fn cli(common: &Path, (since, until): (&str, &str), now: f64) -> Result<String, String> {
    let end_of = if until.is_empty() {
        Some(now)
    } else {
        karo_os::iso::parse(until).map(|t| t.min(now))
    };
    let hours = karo_os::iso::parse(since)
        .zip(end_of)
        .filter(|(a, b)| a < b);
    let (since, until) = hours.ok_or_else(|| {
        format!(
            "SINCE=\"{since}\" UNTIL=\"{until}\" is no stretch of time, as 2026-12-28T04:58:37Z"
        )
    })?;
    let log = log(common, until).ok_or("karo-lane/lane.jsonl cannot be read")?;
    let first = log
        .moves
        .iter()
        .rfind(|(t, _)| *t < since - BACK_S)
        .or(log.moves.first());
    let Some((start, v)) = first.filter(|(t, _)| *t < since) else {
        return Err(format!(
            "karo-lane/lane.jsonl tells of no move of develop before {}",
            utc(since)
        ));
    };
    // up to where `staging` stood then: the files of what landed since would be read for nothing
    let (tip, to) = (branch(common), format!("--until={}", utc(until)));
    let stood = git(
        common,
        &["log", &tip, "--first-parent", &to, "-1", "--format=%H"],
    )?;
    let range = format!("{}..{}", end(v), stood.trim());
    let mut line = landings(common, &range)?;
    line.retain(|c| c.at < until);
    line.reverse();
    let (mut arrived, lost) = arrivals(common, &line, &log, (end(v), *start));
    laid(common, &range, &line, &mut arrived)?;
    let all = waits(common, line, &log, &arrived)?;
    report(common, &all, &log, (since, until), lost)
}
