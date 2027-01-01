// The runs of agents and builders that began in a stretch, and the effort each ran at, from Claude Code's transcripts.
//
// A RUN is one transcript: a helper's (`subagents/agent-<id>.jsonl`, its kind in the `.meta.json` beside it) or a session's, whose kind is
// the agent it was started as. A session started as none has no kind here: what started it is kept, with the words it opens on.
//
// THE EFFORT is the one its answers' own lines tell, the highest of them where it changed, never what its setting would have it be.
//
// COPIES: a folder is named for the project's path, and a path renamed leaves a copy in the old one, so a transcript is one run by its name.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::super::super::events::ts;
use super::super::super::read::{meta, walk, written};
use super::super::super::sources::theirs;
use super::set::{rank, BUILDER, SONNET};

// How many lines from its top a transcript says its agent, its branch and its first time in.
// PROCESS: GUESS (as `at_work.rs` of `lane_facts`, where 5 held them in 3604 transcripts)
const HEAD: usize = 40;

// How many of a session's first words tell its sort of work.
// PROCESS: GUESS (twenty checks of 2026-12-29 with their names taken off came to five sorts so, S3018)
const WORDS: usize = 12;

#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Run {
    // None for a session that was started as no agent.
    pub kind: Option<String>,
    pub from: f64,
    // The highest effort its lines tell, none where they tell none.
    pub effort: Option<String>,
    pub branch: String,
    // The folder of `~/.claude/projects` it stands in.
    pub folder: String,
    // What started it: `cli` at a terminal, `sdk-cli` and the like by a program, none where its lines do not say.
    pub entrypoint: Option<String>,
    // The first words put to it.
    pub words: String,
}

// The run of the transcript at `path`; none where it did not begin from `lo` until `hi`.
fn read(path: &Path, (lo, hi): (f64, f64)) -> Option<Run> {
    let mut run = Run::default();
    let helper = path.iter().any(|d| d == "subagents");
    if helper {
        let kind = Some(meta(path, "agentType")).filter(|k| !k.is_empty());
        run.kind = kind.or_else(|| Some("an agent with no name".to_owned()));
    }
    let (mut from, mut sonnet) = (None, false);
    let lines = BufReader::new(std::fs::File::open(path).ok()?).lines();
    for (n, line) in lines.map_while(Result::ok).enumerate() {
        if n >= HEAD && from.is_some() && !may_raise(&line, run.effort.as_deref()) {
            continue;
        }
        let row: Value = serde_json::from_str(&line).unwrap_or_default();
        if from.is_none() {
            from = row["timestamp"].as_str().and_then(|t| ts(t).ok());
            if from.is_some_and(|at| at < lo || at >= hi) {
                return None;
            }
        }
        if let Some(agent) = row["agentSetting"].as_str().filter(|_| !helper) {
            run.kind = Some(agent.to_owned());
        }
        if run.branch.is_empty() {
            let branch = row["gitBranch"].as_str();
            branch.unwrap_or_default().clone_into(&mut run.branch);
        }
        if run.entrypoint.is_none() {
            run.entrypoint = row["entrypoint"].as_str().map(str::to_owned);
        }
        if run.words.is_empty() && row["type"] == "user" {
            run.words = opening(&row["message"]["content"]);
        }
        if row["type"] == "assistant" {
            let model = row["message"]["model"].as_str();
            sonnet = sonnet || model.is_some_and(|m| m.contains("sonnet"));
            higher(&mut run.effort, row["effort"].as_str());
        }
    }
    if sonnet && run.kind.as_deref() == Some(BUILDER) {
        run.kind = Some(SONNET.to_owned());
    }
    run.from = from?;
    Some(run)
}

// The first words of a message's `content`, on one line. One that holds a digit or a slash is a name, a number or a path that changes from
// one run to the next of the same work, so it reads `*`.
fn opening(content: &Value) -> String {
    let parts = content.as_array().into_iter().flatten();
    let parts = parts.filter_map(|p| p["text"].as_str());
    let words = content.as_str().into_iter().chain(parts);
    let words = words.flat_map(str::split_whitespace).take(WORDS);
    let own = |w: &str| w.contains(|c: char| c.is_ascii_digit() || c == '/');
    let words = words.map(|w| if own(w) { "*" } else { w });
    words.collect::<Vec<_>>().join(" ")
}

// Whether the line `row` may tell a higher effort than `held`: a day's transcripts are gigabytes, and nearly every answer only repeats its
// run's effort. The words may stand in a call's input too, so a line that may is still parsed.
fn may_raise(row: &str, held: Option<&str>) -> bool {
    let Some(held) = held.map(rank) else {
        return row.contains("\"effort\"");
    };
    let words = row.split("\"effort\":\"").skip(1);
    let mut words = words.filter_map(|r| r.split('"').next());
    words.any(|word| rank(word) > held)
}

// Leaves in `held` the higher of it and `effort`.
fn higher(held: &mut Option<String>, effort: Option<&str>) {
    let of = |e: Option<&str>| e.map(rank);
    if of(effort) > of(held.as_deref()) {
        *held = effort.map(str::to_owned);
    }
}

// The runs under each of `projects` that began in `span`, and the time before which some are missing: Claude Code deletes a transcript ten days
// after its last write (`cleanupPeriodDays`), so that of the oldest write still held. Another project's are left out.
pub(super) fn all(projects: &[PathBuf], span: (f64, f64)) -> (Vec<Run>, f64) {
    let mut found = Vec::new();
    for dir in projects {
        walk(dir, 0.0, &mut found);
    }
    found.retain(|p| !theirs(p));
    found.sort();
    let mut kept = f64::INFINITY;
    let mut runs: BTreeMap<String, Run> = BTreeMap::new();
    for path in &found {
        let at = written(path);
        // 0 is one whose time cannot be read, deleted since it was listed
        kept = if at > 0.0 { kept.min(at) } else { kept };
        let Some(mut run) = Some(path)
            .filter(|_| at >= span.0)
            .and_then(|p| read(p, span))
        else {
            continue;
        };
        let folder = projects.iter().find_map(|p| path.strip_prefix(p).ok());
        let folder = folder.and_then(|p| p.iter().next()).unwrap_or_default();
        run.folder = folder.to_string_lossy().into_owned();
        let name = path.file_stem().unwrap_or_default();
        let name = name.to_string_lossy().into_owned();
        // of two copies the later folder's stands, at the higher effort of both
        let copy = runs.get(&name).and_then(|r| r.effort.as_deref());
        higher(&mut run.effort, copy);
        runs.insert(name, run);
    }
    (runs.into_values().collect(), kept)
}
