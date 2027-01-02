// `make bash-calls`: the distinct Bash commands of a span that match a pattern, each with its newest call's time, transcript, seconds and
// result. It is asked of an index, because one day's transcripts are 2 GB and a search of them all took each builder minutes.
//
// THE INDEX, one directory: `<UTC day>.jsonl` holds a row for each call and a row for each result that came that day, and `places.json`
// how far each transcript is read. A row is `call` or `result`, the call's id and its JSON, tab-separated, so that a search passes over the
// results it did not ask for, most of the bytes, with none parsed. A run reads only what was added since, and only of transcripts written to since the span began. Rows
// go out before the places do, so a run cut short reads the same calls again; a call is known by its id and counted once.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use karo_gate_core::record::args::{parse, Spec};
use karo_os::tool::{flock_within, Held};
use memchr::memmem;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::reads::{every_transcript, text_of};
use super::tool_yield::records::utc;
use crate::Reply;

// A result longer than this keeps its first and last halves: a result can be megabytes, and a verdict stands at either end.
// PROCESS: GUESS
const RESULT_CHARS: usize = 2000;
// Days of rows kept: the transcripts themselves are kept 10.
// PROCESS: GUESS
const DAYS_KEPT: f64 = 14.0;
// Seconds waited for another run: the first run over all ten days reads 17 GB.
// PROCESS: GUESS
const LOCK_S: f64 = 300.0;
// Transcripts read at once: enough for the disk, a third of the machine's cores.
// PROCESS: GUESS
const READERS: usize = 8;

// How far one transcript is read, and its calls whose result has not come.
#[derive(Clone, Default, Serialize, Deserialize)]
struct Place {
    at: u64,
    open: BTreeSet<String>,
}

type Places = HashMap<PathBuf, Place>;

// One distinct command: its calls, and the newest of them.
#[derive(Serialize)]
struct Found {
    calls: usize,
    t: String,
    from: String,
    id: String,
    secs: Option<f64>,
    failed: bool,
    cmd: String,
    result: Option<String>,
}

fn text<'a>(v: &'a Value, at: &str) -> &'a str {
    v.pointer(at).and_then(Value::as_str).unwrap_or("")
}

fn cut(said: &str) -> String {
    let n = said.chars().count();
    if n <= RESULT_CHARS {
        return said.to_owned();
    }
    let half = RESULT_CHARS / 2;
    let head: String = said.chars().take(half).collect();
    let tail: String = said.chars().skip(n - half).collect();
    format!("{head}\n[... {} characters ...]\n{tail}", n - 2 * half)
}

// The rows of one transcript's record: its Bash calls, and the results of those still open.
fn rows_of(record: &Value, from: &str, open: &mut BTreeSet<String>, rows: &mut String) {
    let blocks = record.pointer("/message/content").and_then(Value::as_array);
    let t = text(record, "/timestamp");
    // an `api-request-blob` is Claude Code's own copy of a message, undated: taken, it would use up the result of the call itself
    if t.is_empty() {
        return;
    }
    for b in blocks.into_iter().flatten() {
        if text(b, "/type") == "tool_use" && text(b, "/name") == "Bash" {
            let id = text(b, "/id");
            open.insert(id.to_owned());
            let row = json!({"t": t, "from": from, "cmd": text(b, "/input/command")});
            let _ = writeln!(rows, "call\t{id}\t{row}");
        } else if open.remove(text(b, "/tool_use_id")) {
            let said = cut(&text_of(b.get("content").unwrap_or(&Value::Null)));
            let failed = b.get("is_error") == Some(&Value::Bool(true));
            let row = json!({"t": t, "failed": failed, "result": said});
            let _ = writeln!(rows, "result\t{}\t{row}", text(b, "/tool_use_id"));
        }
    }
}

// What was added to `path` past its place, whole lines alone: a line still being written is left to the next run.
fn read_on(
    path: &Path,
    from: &str,
    place: &mut Place,
) -> std::io::Result<BTreeMap<String, String>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(place.at))?;
    let mut lines = BufReader::with_capacity(1 << 20, file);
    let (mut line, mut days) = (Vec::new(), BTreeMap::new());
    // most lines are neither, and to parse them all would cost more than the search did
    let (bash, answer) = (
        memmem::Finder::new(r#""name":"Bash""#),
        memmem::Finder::new("tool_use_id"),
    );
    while lines.read_until(b'\n', &mut line)? > 0 && line.ends_with(b"\n") {
        place.at += line.len() as u64;
        if bash.find(&line).is_some() || (!place.open.is_empty() && answer.find(&line).is_some()) {
            let record = serde_json::from_slice(&line).unwrap_or(Value::Null);
            let day = text(&record, "/timestamp").chars().take(10).collect();
            rows_of(&record, from, &mut place.open, days.entry(day).or_default());
        }
        line.clear();
    }
    days.retain(|_, rows: &mut String| !rows.is_empty());
    Ok(days)
}

// The index brought up to date for a span that begins at `since`; how many transcripts were read.
fn refresh(
    projects: &Path,
    index: &Path,
    since: f64,
    now: f64,
    lock_s: f64,
) -> std::io::Result<usize> {
    // two runs at once would each write the same rows, and the later one's places would lose the other's
    let _lock = flock_within(&index.join("lock"), lock_s)?
        .map(Held)
        .ok_or_else(|| std::io::Error::other("another run holds it"))?;
    let kept = index.join("places.json");
    let mut places: Places = std::fs::read(&kept)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    places.retain(|p, _| p.exists());
    let mut grown = every_transcript(projects, |p| {
        let Ok(m) = p.metadata() else { return false };
        let at = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        at.is_some_and(|t| t.as_secs_f64() >= since)
    });
    // asked of the one copy chosen above: asked before, a transcript read whole would leave its other copies to be read in its place
    grown.retain(|p| {
        places
            .get(p)
            .is_none_or(|had| p.metadata().is_ok_and(|m| m.len() != had.at))
    });
    let (next, shared) = (AtomicUsize::new(0), Mutex::new(places));
    let work = || -> std::io::Result<()> {
        while let Some(path) = grown.get(next.fetch_add(1, Ordering::Relaxed)) {
            let mut place = shared
                .lock()
                .unwrap()
                .get(path)
                .cloned()
                .unwrap_or_default();
            let from = path
                .strip_prefix(projects)
                .unwrap_or(path)
                .to_string_lossy();
            // one the sweep took since it was listed has nothing to give
            let days = read_on(path, &from, &mut place).unwrap_or_default();
            let mut places = shared.lock().unwrap();
            for (day, rows) in days {
                let at = index.join(format!("{day}.jsonl"));
                File::options()
                    .create(true)
                    .append(true)
                    .open(at)?
                    .write_all(rows.as_bytes())?;
            }
            places.insert(path.clone(), place);
        }
        Ok(())
    };
    std::thread::scope(|s| {
        let all: Vec<_> = (0..READERS).map(|_| s.spawn(work)).collect();
        all.into_iter().try_for_each(|h| h.join().unwrap())
    })?;
    for (day, path) in days_of(index) {
        if utc(&format!("{day}T00:00:00Z")) < now - DAYS_KEPT * 86400.0 {
            std::fs::remove_file(path)?;
        }
    }
    let places = shared.into_inner().unwrap();
    let new = index.join("places.new");
    std::fs::write(&new, json!(places).to_string())?;
    std::fs::rename(new, kept)?;
    Ok(grown.len())
}

// The index's days in order, each with its file.
fn days_of(index: &Path) -> BTreeMap<String, PathBuf> {
    let files = std::fs::read_dir(index).into_iter().flatten().flatten();
    files
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .map(|p| {
            (
                p.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                p,
            )
        })
        .collect()
}

// The distinct commands `pattern` matches that were called from `since` until `until`, the newest first.
fn search(
    index: &Path,
    pattern: &fancy_regex::Regex,
    since: f64,
    until: f64,
) -> std::io::Result<Vec<Found>> {
    let mut calls: HashMap<String, Found> = HashMap::new();
    for (day, path) in days_of(index) {
        // a day is read whose last second the span reaches; the days after the span's end hold results of its last calls
        if utc(&format!("{day}T00:00:00Z")) + 86400.0 <= since {
            continue;
        }
        // a line at a time: a day is tens of megabytes
        for line in BufReader::new(File::open(path)?).lines() {
            let line = line?;
            let mut parts = line.splitn(3, '\t');
            let (kind, id) = (parts.next(), parts.next().unwrap_or(""));
            let known = calls.get_mut(id);
            // a call is asked for once, and a result only of a call that is
            if (kind == Some("call")) == known.is_some() {
                continue;
            }
            let row: Value =
                serde_json::from_str(parts.next().unwrap_or("")).unwrap_or(Value::Null);
            let t = text(&row, "/t");
            if let Some(call) = known {
                call.secs = Some(((utc(t) - utc(&call.t)) * 1000.0).round() / 1000.0);
                call.failed = row["failed"] == true;
                call.result = Some(text(&row, "/result").to_owned());
            } else {
                let cmd = text(&row, "/cmd");
                if pattern.is_match(cmd).unwrap_or(false) && (since..until).contains(&utc(t)) {
                    calls.insert(
                        id.to_owned(),
                        Found {
                            calls: 1,
                            t: t.to_owned(),
                            from: text(&row, "/from").to_owned(),
                            id: id.to_owned(),
                            secs: None,
                            failed: false,
                            cmd: cmd.to_owned(),
                            result: None,
                        },
                    );
                }
            }
        }
    }
    let mut all: Vec<Found> = calls.into_values().collect();
    all.sort_by(|a, b| (&b.t, &b.id).cmp(&(&a.t, &a.id)));
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut distinct: Vec<Found> = Vec::new();
    for call in all {
        if let Some(i) = at.get(&call.cmd) {
            distinct[*i].calls += 1;
        } else {
            at.insert(call.cmd.clone(), distinct.len());
            distinct.push(call);
        }
    }
    Ok(distinct)
}

// `said` on one line, at most `n` characters of it.
fn short(said: &str, n: usize) -> String {
    let line = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = line.chars().take(n).collect();
    if cut.len() < line.len() {
        format!("{cut}...")
    } else {
        cut
    }
}

fn table(found: &[Found], top: usize) -> String {
    let calls: usize = found.iter().map(|f| f.calls).sum();
    let mut out = format!(
        "{} distinct commands in {calls} calls, the newest first\n",
        found.len()
    );
    for f in found.iter().take(top) {
        let secs = f
            .secs
            .map_or("no result".to_owned(), |s| format!("{s:.1} s"));
        let failed = if f.failed { ", failed" } else { "" };
        let last = f
            .result
            .as_deref()
            .unwrap_or("")
            .trim_end()
            .lines()
            .last()
            .unwrap_or("");
        let _ = writeln!(
            out,
            "\n{} x{} {secs}{failed} {}\n  $ {}\n  > {}",
            f.t,
            f.calls,
            f.from,
            short(&f.cmd, 300),
            short(last, 200)
        );
    }
    if found.len() > top {
        let _ = writeln!(
            out,
            "\n{} more: TOP=<n>, or OUT=<file> for every one whole",
            found.len() - top
        );
    }
    out
}

const USAGE: &str = "usage: make bash-calls PATTERN='<regex>' SINCE=<ISO UTC> [UNTIL=<ISO UTC>] [TOP=20] [OUT=<file>]\n";

// `measure bash-calls --index DIR --pattern REGEX --since ISO [--until ISO] [--top N] [--out FILE]`
#[must_use]
pub fn cli(args: &[String], projects: &Path, now: f64) -> Reply {
    asked(args, projects, now)
        .unwrap_or_else(|why| super::reply(String::new(), format!("{USAGE}bash-calls: {why}\n"), 2))
}

fn asked(args: &[String], projects: &Path, now: f64) -> Result<Reply, String> {
    let specs = [
        "--index",
        "--pattern",
        "--since",
        "--until",
        "--top",
        "--out",
    ]
    .map(Spec::value);
    let p = parse(args, &specs)?;
    let pattern = p.text("--pattern", "");
    let since = utc(p.text("--since", ""));
    let until = if p.has("--until") {
        utc(p.text("--until", ""))
    } else {
        now
    };
    if pattern.is_empty() || !p.has("--index") || since <= 0.0 || until <= since {
        return Err("a pattern, and a span that begins before it ends, are needed".to_owned());
    }
    let pattern = karo_text::regex::build(pattern).map_err(|e| format!("not a pattern: {e}"))?;
    let top = p
        .text("--top", "20")
        .parse()
        .map_err(|_| "TOP takes a number".to_owned())?;
    let index = Path::new(p.text("--index", ""));
    let (read, found) = refresh(projects, index, since, now, LOCK_S)
        .and_then(|read| Ok((read, search(index, &pattern, since, until)?)))
        .map_err(|e| format!("the index at {}: {e}", index.display()))?;
    if p.has("--out") {
        let rows: String = found.iter().fold(String::new(), |mut folded, f| {
            let _ = writeln!(folded, "{}", json!(f));
            folded
        });
        std::fs::write(p.text("--out", ""), rows).map_err(|e| format!("OUT: {e}"))?;
    }
    let said = format!("{read} transcripts read on\n");
    Ok(super::reply(table(&found, top), said, 0))
}

#[cfg(test)]
mod tests;
