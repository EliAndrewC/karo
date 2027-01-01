// `make words-said`: what was said of a pattern in a span, in the transcripts of this project's sessions and agents, the newest first: each text
// under its time, who wrote it, its transcript and line, cut to the words about the match. Commands and results are not searched: a command is
// `make bash-calls`'s.
//
// A LINE IS READ AT A TIME and only the cut words are kept, since a session's transcript passes 500 MB: an agent's own script that read
// them whole ended at 4.0 GB, every container at a standstill (S3504).
// PROCESS: MEMORY_BOUGHT_WITH_TIME.own_script_bounded

use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use fancy_regex::Regex;
use karo_gate_core::record::args::{parse, Spec};
use memchr::memmem;
use serde_json::Value;

use super::reads::{every_transcript, text_of};
use super::tool_yield::records::utc;
use crate::Reply;

// How many characters are shown on each side of where the pattern is met.
// PROCESS: GUESS
const AROUND: usize = 300;

const GM: &str = "the GM";
const USAGE: &str =
    "usage: make words-said PATTERN='<regex>' SINCE=<ISO UTC> [UNTIL=<ISO UTC>] [GM=1] [TOP=20]\n";

// Who wrote the record and its words; None for one that says nothing. What a session was given is its prompt or an agent's message.
fn words(rec: &Value) -> Option<(&'static str, String)> {
    let human = |v: &Value| v.pointer("/origin/kind").and_then(Value::as_str) == Some("human");
    let content = rec.pointer("/message/content").map(text_of);
    match rec["type"].as_str()? {
        "user" if human(rec) => Some((GM, content?)),
        "user" => Some(("given to it", content?)),
        "assistant" => Some(("the session", content?)),
        // a message the GM sent while a turn ran
        _ => human(&rec["attachment"]).then(|| (GM, text_of(&rec["attachment"]["prompt"]))),
    }
}

// The words of `said` about the pattern's first match, on one line; None where it has none.
fn about(said: &str, pattern: &Regex) -> Option<String> {
    let at = pattern.find(said).ok()??;
    let from = said[..at.start()].char_indices().rev().nth(AROUND - 1);
    let to = said[at.end()..].char_indices().nth(AROUND);
    let (from, to) = (
        from.map_or(0, |c| c.0),
        to.map_or(said.len(), |c| at.end() + c.0),
    );
    let line: Vec<&str> = said[from..to].split_whitespace().collect();
    Some(line.join(" "))
}

// `measure words-said --pattern REGEX --since ISO [--until ISO] [--gm] [--top N]`
#[must_use]
pub fn cli(args: &[String], projects: &Path, now: f64) -> Reply {
    asked(args, projects, now)
        .unwrap_or_else(|why| super::reply(String::new(), format!("{USAGE}words-said: {why}\n"), 2))
}

fn asked(args: &[String], projects: &Path, now: f64) -> Result<Reply, String> {
    let mut specs = ["--pattern", "--since", "--until", "--top"]
        .map(Spec::value)
        .to_vec();
    specs.push(Spec::flag("--gm"));
    let p = parse(args, &specs)?;
    let (pattern, since) = (p.text("--pattern", ""), utc(p.text("--since", "")));
    let until = if p.has("--until") {
        utc(p.text("--until", ""))
    } else {
        now
    };
    if pattern.is_empty() || since <= 0.0 || until <= since {
        return Err("a pattern, and a span that begins before it ends, are needed".to_owned());
    }
    let pattern = karo_text::regex::build(pattern).map_err(|e| format!("not a pattern: {e}"))?;
    let top = p.text("--top", "20").parse::<usize>();
    let top = top.map_err(|_| "TOP takes a number".to_owned())?;
    // one not written to since the span began holds nothing of it
    let begun = UNIX_EPOCH + Duration::from_secs_f64(since);
    let grown = |p: &Path| {
        p.metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t >= begun)
    };
    let (gm, human) = (p.on("--gm"), memmem::Finder::new(r#""human""#));
    let result = memmem::Finder::new(r#""type":"tool_result""#);
    let mut found = Vec::new();
    for path in every_transcript(projects, grown) {
        let Ok(file) = std::fs::File::open(&path) else {
            continue;
        };
        let from = path.strip_prefix(projects).unwrap_or(&path).display();
        let lines = BufReader::new(file).split(b'\n').map_while(Result::ok);
        for (n, line) in lines.enumerate() {
            // a tool's result, most of a transcript's bytes, is nobody's words
            if result.find(&line).is_some() || (gm && human.find(&line).is_none()) {
                continue;
            }
            let Ok(rec) = serde_json::from_slice::<Value>(&line) else {
                continue;
            };
            let t = rec["timestamp"].as_str().unwrap_or_default();
            if !(since..=until).contains(&utc(t)) {
                continue;
            }
            let Some((by, said)) = words(&rec).filter(|(by, _)| !gm || *by == GM) else {
                continue;
            };
            if let Some(cut) = about(&said, &pattern) {
                found.push((t.to_owned(), by, cut, format!("{from}:{}", n + 1)));
            }
        }
    }
    found.sort();
    // a message may stand twice in a transcript, queued and read
    found.dedup_by(|b, a| (a.1, &a.2) == (b.1, &b.2));
    let mut out = format!("{} texts hold it, the newest first\n", found.len());
    for (t, by, cut, at) in found.iter().rev().take(top) {
        let _ = writeln!(out, "\n{t} {by} {at}\n  {cut}");
    }
    if found.len() > top {
        let _ = writeln!(out, "\n{} more: TOP=<n>", found.len() - top);
    }
    Ok(super::reply(out, String::new(), 0))
}

#[cfg(test)]
mod tests;
