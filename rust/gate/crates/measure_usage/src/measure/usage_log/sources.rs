// AN HOUR'S TOKENS BY SOURCE: the usage log's line for each finished hour, which holds what no task's line does - the coordinating
// session's turns, and when a token was spent. `make task-time-turns-and-tokens` prints its last table from these, so it opens no
// transcript.
//
// A LINE: `utc`, the hour's end; `hour`, its start; `sources`, each source's models with `turns`, `fresh`, `write_5m`, `write_1h`,
// `cache_read` and `output`. The counts are raw and no price is stored, so a price that changes is applied to old hours too. No
// `account`: the lines that say the percentage are the others. `on_a_key`: what of them API keys paid for, where a builder on one may have
// run in it ([`super::keyed`]). An hour nobody worked has its line, with no source in it.
//
// THE SOURCES: `builders`, a transcript whose prompt holds a brief; `close-outs`, a close-out's agent, one of its workflow or one
// started under it; `subagents`, any other agent a session or a builder started (a plan review among them), and a session a program
// started with no brief (the lane's restart review); `coordinator`, a session at the project's own directory or the coordinator's
// tree; `short-reads`, the small questions a hook or a report puts to `claude -p`, which leave no transcript and keep their tokens in
// a record of their own ([`short_reads`]); `other`, what is none of these, a trial's session in a scratch
// directory among them; `other-projects`, every session run in a folder of another project ([`THEIRS`]), which no figure of this
// project's holds. One message is counted once, at its first row's hour, whatever transcripts hold it.
//
// EVERY TRANSCRIPT IS IN ITS HOUR, whatever its folder is called: one that no rule here places counts as this project's, so work begun
// in a new place is seen the first time.
//
// AN HOUR WHOSE TRANSCRIPTS WERE NOT FOUND says `unknown` beside its sources: a task was finished in it or the week rose, and no answer of
// the coordinating session or of a builder stands in it (`true`); or a session ran in it with another configuration folder and its use is
// not all seen (the reason in words, [`folders::unseen`]). The reports give no number over it. A later line for an hour replaces the
// earlier, so it is read again with the next hour written, by `make usage-fill`, and by [`again`].

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use karo_lane_facts::short_reads;
use serde_json::{json, Map, Value};

use super::super::events::ts;
use super::after::QUIET_S;
use super::read::{meta, Head, Index};
use super::report::rate::stirred;
use super::{append, folders, keyed, secs, utc_of, FILE};

pub const COORDINATOR: &str = "coordinator";
pub const BUILDERS: &str = "builders";
pub const SUBAGENTS: &str = "subagents";
pub const CLOSE_OUTS: &str = "close-outs";
pub const SHORT_READS: &str = "short-reads";
pub const OTHER: &str = "other";
pub const OTHER_PROJECTS: &str = "other-projects";
// What an hour's line says where its transcripts were not found.
pub const HOUR_UNKNOWN: &str = "unknown";

// An hour's seconds.
// PROCESS: NONE (a unit, no process decision)
pub const HOUR: f64 = 3600.0;
// The directories Claude Code keeps the coordinating session's transcripts in: the main checkout's and the coordinator's tree's, and
// both by the name the project's folder had until 2026-12-29 (F532.T40).
const AT: [&str; 4] = [
    "-karo",
    "-karo--worktrees-coordinator",
    "-diagram",
    "-diagram--worktrees-coordinator",
];
// How the folders of other projects' transcripts open, those there were on 2026-12-29: the GM's own directories, the medical notes and
// the GM's assistant.
// PROCESS: NONE (what stands on this machine, no process decision)
const THEIRS: [&str; 3] = ["-home-eli-", "-julie-", "-gm-assistant"];

// One message's usage, or a sum: turns, fresh, 5-minute and 1-hour cache writes, cache reads, output.
pub type Counts = [i64; 6];
// What each place of a [`Counts`] is called in a line.
pub const NAMES: [&str; 6] = [
    "turns",
    "fresh",
    "write_5m",
    "write_1h",
    "cache_read",
    "output",
];

pub struct Message {
    pub at: f64,
    pub source: &'static str,
    pub model: String,
    pub counts: Counts,
    // The place in the index of the transcript that it was first met in; none of a short read, which leaves none.
    pub run: Option<usize>,
}

// The start of the hour that holds `t`.
pub fn hour_of(t: f64) -> f64 {
    (t / HOUR).floor() * HOUR
}

// Whether the hour that began at `hour` is over at `now` and its messages whole.
fn over(hour: f64, now: f64) -> bool {
    hour + HOUR + QUIET_S <= now
}

// The finished hours from `from` that `rows` hold no line for, and those whose last line says that they are unknown.
fn owed(rows: &[Map<String, Value>], from: f64, now: f64) -> (Vec<f64>, Vec<f64>) {
    let said = rows
        .iter()
        .filter_map(|r| Some((r.get("hour")?.as_str()?, r.contains_key(HOUR_UNKNOWN))));
    let said: HashMap<&str, bool> = said.collect();
    let (mut lacking, mut unknown) = (Vec::new(), Vec::new());
    let mut hour = (from / HOUR).ceil() * HOUR;
    while over(hour, now) {
        match said.get(utc_of(hour).as_str()) {
            None => lacking.push(hour),
            Some(true) => unknown.push(hour),
            Some(false) => {}
        }
        hour += HOUR;
    }
    (lacking, unknown)
}

// The line of the hour that began at `hour`, of the messages `spent`; `rows` tell whether work was done in it, `unseen` the hours whose use
// is not all seen, `paid` what API keys paid for.
fn line_of(
    (rows, unseen, paid): (
        &[Map<String, Value>],
        &BTreeMap<String, String>,
        &keyed::Paid,
    ),
    spent: &[Message],
    hour: f64,
) -> Map<String, Value> {
    let mut sources = BTreeMap::<&str, BTreeMap<&str, Counts>>::new();
    let own = |m: &&Message| hour_of(m.at).total_cmp(&hour).is_eq();
    for m in spent.iter().filter(own) {
        let sum = sources.entry(m.source).or_default();
        let sum = sum.entry(&m.model).or_default();
        for (s, n) in sum.iter_mut().zip(m.counts) {
            *s += n;
        }
    }
    let found = [COORDINATOR, BUILDERS]
        .iter()
        .any(|s| sources.contains_key(s));
    let named = |c: &Counts| -> Map<String, Value> {
        let each = NAMES.iter().zip(c);
        each.map(|(k, n)| ((*k).to_owned(), json!(n))).collect()
    };
    let sources: Map<String, Value> = sources
        .iter()
        .map(|(s, models)| {
            let models = models
                .iter()
                .map(|(m, c)| ((*m).to_owned(), named(c).into()));
            ((*s).to_owned(), Value::Object(models.collect()))
        })
        .collect();
    let mut row = Map::new();
    row.insert("utc".to_owned(), utc_of(hour + HOUR).into());
    row.insert("hour".to_owned(), utc_of(hour).into());
    row.insert("sources".to_owned(), sources.into());
    if let Some(on_a_key) = paid.of_hour(hour) {
        row.insert(keyed::FIELD.to_owned(), on_a_key);
    }
    if let Some(why) = unseen.get(&utc_of(hour)) {
        row.insert(HOUR_UNKNOWN.to_owned(), why.as_str().into());
    } else if !found && stirred(rows, hour) {
        row.insert(HOUR_UNKNOWN.to_owned(), true.into());
    }
    row
}

// Writes the lines of the finished hours from `from` that `rows` lack, and returns how many. `filled` where they are written late: the
// hours then begin at the first message found, since what was spent before it is not known, however old a transcript's file is.
// PROCESS: TASK_USAGE_LOGGED.week_and_hours_logged
pub fn write(
    (common, projects): (&Path, &[PathBuf]),
    rows: &[Map<String, Value>],
    (from, now): (f64, u64),
    filled: bool,
) -> usize {
    let (mut owed, unknown) = owed(rows, from, secs(now));
    // the unknown alone are read again by `make usage-fill`, and by a sweep only beside another hour: each reading opens every transcript since
    let first = if filled {
        owed.iter().chain(&unknown).copied().reduce(f64::min)
    } else {
        let lacking = owed.first();
        lacking.map(|h| unknown.first().map_or(*h, |u| u.min(*h)))
    };
    let Some(first) = first else {
        return 0;
    };
    let mut spent = spent(&Index::every(projects, first));
    if filled {
        let ours = spent.iter().filter(|m| m.source != OTHER_PROJECTS);
        let first = ours.map(|m| m.at).fold(f64::INFINITY, f64::min);
        owed.retain(|h| *h >= hour_of(first));
    }
    // after the first hour is known: the transcripts alone say from when an hour is whole
    spent.extend(asked(common));
    let unseen = folders::unseen(common);
    let paid = keyed::read((common, projects), (first, secs(now)));
    let line = |h: &f64| line_of((rows, &unseen, &paid), &spent, *h);
    let lacking = owed.iter().map(line);
    let found = unknown.iter().map(line);
    let found = found.filter(|row| !row.contains_key(HOUR_UNKNOWN));
    let mut lines = 0;
    for mut row in lacking.chain(found) {
        if filled {
            row.insert("filled".to_owned(), true.into());
        }
        append(&common.join(FILE), row);
        lines += 1;
    }
    lines
}

// The turns an hour's line holds, of every source.
fn turns(row: &Map<String, Value>) -> i64 {
    let sources = row.get("sources").and_then(Value::as_object);
    let models = sources
        .into_iter()
        .flatten()
        .filter_map(|(_, m)| m.as_object());
    let each = models.flatten().filter_map(|(_, n)| n["turns"].as_i64());
    each.sum()
}

// The lines of `hours`, each the start of a finished hour, written again from the transcripts that still stand, and what is said of each.
// An hour that now shows fewer turns than its line keeps that line: transcripts of it are deleted.
//
// # Errors
//
// One of `hours` starts no clock hour or is not over.
// PROCESS: TASK_USAGE_LOGGED.filled_and_marked
pub fn again(
    (common, projects): (&Path, &[PathBuf]),
    rows: &[Map<String, Value>],
    hours: &[f64],
    now: u64,
) -> Result<Vec<String>, String> {
    let whole = |h: &&f64| hour_of(**h).total_cmp(h).is_eq() && over(**h, secs(now));
    if let Some(bad) = hours.iter().find(|h| !whole(h)) {
        let at = utc_of(*bad);
        return Err(format!(
            "{at} is not the start of a clock hour that is over"
        ));
    }
    let first = hours.iter().copied().fold(f64::INFINITY, f64::min);
    let mut spent = spent(&Index::every(projects, first));
    spent.extend(asked(common));
    let unseen = folders::unseen(common);
    let paid = keyed::read((common, projects), (first, secs(now)));
    let mut said = Vec::new();
    for hour in hours {
        let at = utc_of(*hour);
        let mut row = line_of((rows, &unseen, &paid), &spent, *hour);
        let last = rows.iter().rfind(|r| r.get("hour") == row.get("hour"));
        let (old, new) = (last.map_or(0, turns), turns(&row));
        if new < old {
            said.push(format!("{at}: {old} turns kept, since {new} are found now"));
            continue;
        }
        row.insert("filled".to_owned(), true.into());
        append(&common.join(FILE), row);
        said.push(format!("{at}: {old} turns before, {new} now"));
    }
    Ok(said)
}

// The short reads kept under `common`, each model of one a message.
fn asked(common: &Path) -> Vec<Message> {
    let of = |(at, models): (f64, Map<String, Value>)| {
        models.into_iter().map(move |(model, n)| Message {
            at,
            source: SHORT_READS,
            model,
            counts: NAMES.map(|k| n[k].as_i64().unwrap_or(0)),
            run: None,
        })
    };
    short_reads::kept(common).into_iter().flat_map(of).collect()
}

// Each model call that the transcripts under the project directory `dir` made from `from` to `to`: its model and its counts.
pub fn within(dir: &Path, (from, to): (f64, f64)) -> Vec<(String, Counts)> {
    let all = spent(&Index::of_project(dir, from)).into_iter();
    let mine = all.filter(|m| (from..=to).contains(&m.at));
    mine.map(|m| (m.model, m.counts)).collect()
}

// Every message that the transcripts under `projects` written since `from` and the short reads kept under `common` hold, once, and those transcripts.
pub fn every((common, projects): (&Path, &[PathBuf]), from: f64) -> (Index, Vec<Message>) {
    let index = Index::every(projects, from);
    let mut all = spent(&index);
    all.extend(asked(common));
    (index, all)
}

// Every message of `index`'s transcripts, once.
pub(super) fn spent(index: &Index) -> Vec<Message> {
    let heads: HashMap<&Path, &Head> = index.all.iter().map(|(p, h)| (p.as_path(), h)).collect();
    let mut seen = HashMap::<String, Message>::new();
    for (run, (path, head)) in index.all.iter().enumerate() {
        let theirs = theirs(path).then_some(OTHER_PROJECTS);
        let mut source = theirs.or_else(|| of_agent(index, &heads, path, head));
        let lines = std::fs::File::open(path).map(|f| BufReader::new(f).lines());
        for line in lines.into_iter().flatten().map_while(Result::ok) {
            if !line.contains("\"usage\"") {
                continue;
            }
            let row: Value = serde_json::from_str(&line).unwrap_or_default();
            let message = &row["message"];
            let at = row["timestamp"].as_str().and_then(|t| ts(t).ok());
            let (Some(at), Some(id)) = (at, message["id"].as_str()) else {
                continue;
            };
            // `<synthetic>` is Claude Code's own line, no model's turn
            let model = message["model"].as_str().unwrap_or("unknown");
            if row["type"] != "assistant" || model == "<synthetic>" {
                continue;
            }
            let source = *source.get_or_insert_with(|| of_session(path, &row["entrypoint"]));
            let usage = &message["usage"];
            // an advisor's call inside the message is of a model of its own, and the message's own figures leave it out
            let inner = usage["iterations"].as_array().into_iter().flatten();
            let advisor = inner
                .enumerate()
                .filter(|(_, i)| i["type"] == "advisor_message");
            let advisor = advisor.map(|(n, i)| {
                let model = i["model"].as_str().unwrap_or("unknown");
                (format!("{id} advisor {n}"), model, i)
            });
            for (id, model, usage) in advisor.chain([(id.to_owned(), model, usage)]) {
                let one = seen.entry(id).or_insert_with(|| Message {
                    at,
                    source,
                    model: model.to_owned(),
                    counts: Counts::default(),
                    run: Some(run),
                });
                one.at = one.at.min(at);
                for (most, n) in one.counts.iter_mut().zip(counts(usage)) {
                    *most = n.max(*most);
                }
            }
        }
    }
    seen.into_values().collect()
}

// One row's usage. A write its `cache_creation` does not call an hour's is a 5-minute one.
fn counts(usage: &Value) -> Counts {
    let n = |v: &Value| v.as_i64().unwrap_or(0);
    let long = n(&usage["cache_creation"]["ephemeral_1h_input_tokens"]);
    [
        1,
        n(&usage["input_tokens"]),
        (n(&usage["cache_creation_input_tokens"]) - long).max(0),
        long,
        n(&usage["cache_read_input_tokens"]),
        n(&usage["output_tokens"]),
    ]
}

// Whether the transcript at `path` is another project's, by its folder.
pub(super) fn theirs(path: &Path) -> bool {
    let opens = |folder: &std::ffi::OsStr| {
        let folder = folder.to_string_lossy();
        THEIRS.iter().any(|t| folder.starts_with(t))
    };
    path.iter().any(opens)
}

// The source of a transcript with a head of its own, or of an agent; none for a session, whose rows tell ([`of_session`]).
fn of_agent(
    index: &Index,
    heads: &HashMap<&Path, &Head>,
    path: &Path,
    head: &Head,
) -> Option<&'static str> {
    match head {
        Head::Builder(_) => return Some(BUILDERS),
        Head::CloseOut(..) => return Some(CLOSE_OUTS),
        Head::Other => {}
    }
    if !path.iter().any(|d| d == "subagents") {
        return None;
    }
    let of_close_out = |p: &Path| {
        matches!(heads.get(p), Some(Head::CloseOut(..))) || index.fix_round_of(p).is_some()
    };
    // itself, then each agent above it, by the parent its `.meta.json` names
    let mut at: PathBuf = path.to_path_buf();
    loop {
        if of_close_out(&at) {
            return Some(CLOSE_OUTS);
        }
        let parent = meta(&at, "parentAgentId");
        let up = at.with_file_name(format!("agent-{parent}.jsonl"));
        if parent.is_empty()
            || up == at
            || matches!(heads.get(up.as_path()), Some(Head::Builder(_)))
        {
            return Some(SUBAGENTS);
        }
        at = up;
    }
}

// The source of a session with no brief, by where it ran and what its rows say started it.
fn of_session(path: &Path, entrypoint: &Value) -> &'static str {
    let project = path.parent().and_then(Path::file_name);
    if !AT.iter().any(|d| project.is_some_and(|p| p == *d)) {
        OTHER
    } else if entrypoint.as_str().is_some_and(|e| e.starts_with("sdk")) {
        SUBAGENTS
    } else {
        COORDINATOR
    }
}

#[cfg(test)]
mod tests;
