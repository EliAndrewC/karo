// WHEN STEPS RAN, by the build lines of the event logs (`karo-events/*.jsonl`): the load is read over these hours alone, since a mean over a
// whole window takes in its idle ones, and told a reader that a slow evening was a quick one (2026-12-30: 18.3% of stall while the builders
// ran, 0.7% for the hours after).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load

use std::borrow::Cow;
use std::fs::File;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::Path;

use karo_os::iso;

// How far before the first span a log is read from: a step that began before it may run into it.
// PROCESS: GUESS
const BACK_S: f64 = 86_400.0;
// How far back from a log's end the start of a reading is sought at a time: some sixty logs are read a look, and up to this much of each is read past need.
// PROCESS: GUESS
const STEP: u64 = 512 << 10;
// How much is read there to tell its age.
// PROCESS: GUESS
const PROBE: u64 = 64 << 10;
// How long after a stretch a line of it may still be written: one is written as its step ends, and no build, check or land ran nine hours in the
// logs of 2026-10-10 to 2026-12-31.
// PROCESS: GUESS
const AFTER_S: f64 = 12.0 * 3600.0;
// Whose timed steps do the work that is timed: compiling, lint, tests, coverage and their places (`rust`), the guards' suites (`hooks`) and
// the checks (`check`, `static`). A command's own run (`gate`) and a hand-in's end are not among them: those hold waits.
const DOING: [&str; 4] = ["rust", "hooks", "check", "static"];

// How much of a line says what it is of: its fields stand first, and its tail may be long.
// PROCESS: GUESS
const HEAD: usize = 400;

// The opening of `line` as text. Good text is passed by many letters at a time; `from_utf8_lossy` walks each byte, and the 1.8 million openings of
// one report were 13% of its instructions (S3575).
#[must_use]
pub fn head(line: &[u8]) -> Cow<'_, str> {
    let head = &line[..line.len().min(HEAD)];
    std::str::from_utf8(head).map_or_else(|_| String::from_utf8_lossy(head), Cow::Borrowed)
}

// Where in `log` to begin, so that no line written at `day` or later is missed: a log is written in order of time, so what stands before a
// stretch of older lines is older still. The whole stretch is asked, since one old line may be put in late.
pub fn start(log: &mut File, day: &str) -> std::io::Result<u64> {
    let mut at = log.metadata()?.len();
    while at > 0 {
        at = at.saturating_sub(STEP);
        log.seek(SeekFrom::Start(at))?;
        let mut bytes = Vec::new();
        log.by_ref().take(PROBE).read_to_end(&mut bytes)?;
        let text = karo_text::lossy::owned(bytes);
        // the first line is cut
        let whole = text.lines().skip(1);
        let mut times = whole.filter_map(|l| Some(l.split_once("\"t\":\"")?.1));
        if times.next().is_some_and(|t| t < day) && times.all(|t| t < day) {
            return Ok(at);
        }
    }
    Ok(0)
}

// Shows `see` each line of the log `at` that may be of the stretch from `since` to `until`, without reading what stands long before or after it:
// some gigabyte of logs stood behind a stretch nine days old, which three readings went through (534 T12). It ends where [`PROBE`] bytes on end
// are all younger, since a few lines are put in late.
//
// # Errors
// The log cannot be opened, or read on.
pub fn stretch(at: &Path, span: (f64, f64), see: &mut dyn FnMut(&[u8])) -> std::io::Result<()> {
    stretches(at, &[span], see)
}

// The same of several `spans`, the earliest first: a line that two of them reach is shown once.
//
// # Errors
// The log cannot be opened, or read on.
pub fn stretches(
    at: &Path,
    spans: &[(f64, f64)],
    see: &mut dyn FnMut(&[u8]),
) -> std::io::Result<()> {
    let mut log = File::open(at)?;
    let mut read = 0;
    for span in spans {
        let from = start(&mut log, utc(span.0).trim_end_matches('Z'))?;
        read = one(&mut log, from.max(read), span.1, see)?;
    }
    Ok(())
}

// The time that `line` was written at, and what follows it. A hook's line opens with it. A step's has it behind the step's start and end,
// whose own names are longer by a letter, so the quote before the name tells it: that is looked for, and not the whole name (S3653).
pub(super) fn written(line: &[u8]) -> Option<&[u8]> {
    const NAME: &[u8] = b"\"t\":\"";
    if let Some(rest) = line.strip_prefix(b"{").and_then(|l| l.strip_prefix(NAME)) {
        return Some(rest);
    }
    let head = &line[..line.len().min(HEAD)];
    let at =
        (0..head.len()).find(|n| head[*n] == b't' && *n > 0 && head[n - 1..].starts_with(NAME))?;
    Some(&head[at - 1 + NAME.len()..])
}

// Shows `see` the lines of `log` from the place `from` on, until those of `until` are over, and says where it ended.
fn one(log: &mut File, from: u64, until: f64, see: &mut dyn FnMut(&[u8])) -> std::io::Result<u64> {
    let last = utc(until + AFTER_S);
    log.seek(SeekFrom::Start(from))?;
    let mut lines = BufReader::with_capacity(1 << 20, log);
    let (mut line, mut younger, mut at) = (Vec::new(), 0, from);
    while younger < PROBE && lines.read_until(b'\n', &mut line)? > 0 {
        at += line.len() as u64;
        see(&line);
        younger = if written(&line).is_some_and(|t| t <= last.as_bytes()) {
            0
        } else {
            younger + line.len() as u64
        };
        line.clear();
    }
    Ok(at)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "seconds since the epoch, after it"
)]
fn utc(at: f64) -> String {
    iso::utc(at.max(0.0) as u64)
}

// Spans in UTC seconds, none meeting another, the oldest first.
#[must_use]
pub fn merged(mut spans: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    spans.retain(|(from, to)| from < to);
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (from, to) in spans {
        match out.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ => out.push((from, to)),
        }
    }
    out
}

// Whether `at` falls in one of `spans`, which are [`merged`].
pub(super) fn within(spans: &[(f64, f64)], at: f64) -> bool {
    let begun = spans.partition_point(|s| s.0 <= at);
    begun > 0 && at < spans[begun - 1].1
}

// The span of a line of a step, told by its text.
fn step(line: &[u8]) -> Option<(f64, f64)> {
    let head = head(line);
    let word = |key: &str| head.split_once(key)?.1.split('"').next();
    if !DOING.contains(&word("\"src\":\"")?) {
        return None;
    }
    let time = |key: &str| word(key).and_then(iso::parse);
    Some((time("\"t0\":\"")?, time("\"t1\":\"")?))
}

// The spans in which steps ran, those that could reach past `since`, [`merged`]; none where no event log of `common` tells of one, so that
// when steps ran cannot be told.
pub(super) fn since(common: &Path, since: f64) -> Option<Vec<(f64, f64)>> {
    let day = since - BACK_S;
    let mut out = Vec::new();
    for file in std::fs::read_dir(common.join("karo-events"))
        .ok()?
        .flatten()
    {
        let at = file.path();
        if at.extension().is_none_or(|e| e != "jsonl") {
            continue;
        }
        let moved = file.metadata().and_then(|m| m.modified()).ok();
        let moved = moved.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        if moved.is_some_and(|t| t.as_secs_f64() >= since) {
            // a log that cannot be opened, or read on, gives what was read of it
            let _ = stretch(&at, (day, iso::now()), &mut |l| out.extend(step(l)));
        }
    }
    (!out.is_empty()).then(|| merged(out))
}
