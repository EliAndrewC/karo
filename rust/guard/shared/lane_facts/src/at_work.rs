// WHEN EACH BUILDER OF THE POOL WAS AT WORK, for any stretch gone by: from its start to its end, never while its tree stood held with
// nobody in it. The one reading for whatever counts builders at work in the past (`make throttle-spend`).
//
// A BUILDER IS ITS TRANSCRIPT: a session that Claude Code started as the agent [`BUILDER`] in a pool tree writes one `<session>.jsonl`
// under the tree's directory of `~/.claude/projects`, by either name the project has had ([`transcripts`]). Its first dated line is the start, its last dated line the end. So a builder counts
// whoever launched it, and one that was killed ends where it stopped. The file's own time is not the end: undated lines are written to it
// later, 47 minutes after two builders killed on 2026-12-27.
//
// NOT THE LANE'S RECORDS (`launched.jsonl`, and the `run-dispatch` and `run-ended` moves of its log), read on 2026-12-29 beside the
// transcripts: they hold no builder that a launcher made by hand started, which were nearly all of them from 12-21 to 12-23; a
// `run-dispatch` bears the time its sweep began, up to 40 minutes early; and a `run-ended` is up to two hours late where the runner was
// down. Every launch they hold since 12-20 has its transcript, whose first line stands within 13 s of it for 99 in 100.
//
// KEPT TEN DAYS (`cleanupPeriodDays`): Claude Code deletes a transcript by its last write, so before the earliest write still held
// ([`Read::since`]) builders are missing, and a reader says so in place of a figure.
//
// IN NO TRANSCRIPT HERE: a builder that a session runs as its own helper, whose lines are under that session's directory.

use std::collections::HashMap;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use karo_os::iso;
use karo_text::builder_pool::is_light;
use karo_text::layout::WORKTREES;
use serde::Deserialize;
use serde_json::Value;

use crate::transcripts;

// The agent a builder is started as (`.claude/agents/builder.md`).
const BUILDER: &str = "builder";
// How many lines from its top a transcript says its agent and its first time in.
// PROCESS: GUESS (both stood in the first 5 lines of 3604 transcripts on 2026-12-29)
const HEAD: usize = 40;
// How many bytes from its end a transcript is first read for its last time, four times as many each time none is in them.
// PROCESS: NONE (how it is read, not what is found)
const TAIL: u64 = 16 * 1024;

// One builder at work in the pool tree named `tree` (`b1`, `light1`), in epoch seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Stay {
    pub tree: String,
    pub from: f64,
    pub to: f64,
}

impl Stay {
    // Whether it is a light builder's.
    #[must_use]
    pub fn light(&self) -> bool {
        is_light(Path::new(&self.tree))
    }
}

// The builders whose transcripts still stand, by their start, and the time from which none is missing.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    pub stays: Vec<Stay>,
    pub since: f64,
}

// What is read of a transcript's line: the rest is passed over unkept (S3668).
#[derive(Default, Deserialize)]
#[serde(default)]
struct Said {
    #[serde(rename = "agentSetting")]
    agent: Value,
    timestamp: Value,
}

// Whether `name` is a pool tree's: `b<N>` or `light<N>`.
fn pooled(name: &str) -> bool {
    let number = name.strip_prefix('b').filter(|n| !n.is_empty());
    is_light(Path::new(name)) || number.is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
}

// When the builder of the transcript at `path` started; none where it is no builder's.
fn started(path: &Path) -> Option<f64> {
    let lines = BufReader::new(std::fs::File::open(path).ok()?).lines();
    let lines = lines.take(HEAD).map_while(Result::ok);
    let (mut builder, mut from) = (false, None);
    for line in lines.filter_map(|l| serde_json::from_str::<Said>(&l).ok()) {
        builder = builder || line.agent == BUILDER;
        from = from.or_else(|| iso::parse(line.timestamp.as_str()?));
        if builder && from.is_some() {
            return from;
        }
    }
    None
}

// The last time in the transcript at `path`; none where it has none.
fn ended(path: &Path) -> Option<f64> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let mut back = TAIL;
    loop {
        let from = len.saturating_sub(back);
        file.seek(SeekFrom::Start(from)).ok()?;
        let mut held = Vec::new();
        file.read_to_end(&mut held).ok()?;
        let held = karo_text::lossy::owned(held);
        // the first line of them may be cut, and then does not parse
        let lines = held.lines().rev().map(serde_json::from_str::<Said>);
        let mut times = lines.filter_map(|l| iso::parse(l.ok()?.timestamp.as_str()?));
        let last = times.next();
        if last.is_some() || from == 0 {
            return last;
        }
        back *= 4;
    }
}

// The builders of the clone whose git common directory is `common` that were at work between `since` and `until`, from the transcripts under
// `projects`. One begun later is not opened, of a stretch nine days old most (534 T13), nor one last written before, of a day just over two in
// three (S3586): its end is no later than that.
#[must_use]
pub fn read(common: &Path, projects: &Path, (from, until): (f64, f64)) -> Read {
    let trees = common.with_file_name(WORKTREES).display().to_string();
    let trees = transcripts::every_name(&format!("{}-", trees.replace(['/', '.'], "-")));
    let under = |dir: &Path| std::fs::read_dir(dir).into_iter().flatten().flatten();
    let tree_of = |dir: &str| {
        let tree = trees.iter().find_map(|t| dir.strip_prefix(t))?;
        pooled(tree).then(|| tree.to_owned())
    };
    let mut found = Vec::new();
    for dir in under(projects) {
        if tree_of(&dir.file_name().to_string_lossy()).is_some() {
            found.extend(under(&dir.path()).map(|file| file.path()));
        }
    }
    found.retain(|path| path.extension().is_some_and(|e| e == "jsonl"));
    let mut since = f64::INFINITY;
    let stay = |path: PathBuf| {
        let tree = tree_of(&path.parent()?.file_name()?.to_string_lossy())?;
        let (begun, written) = transcripts::life(&path)?;
        if begun > until || written < from {
            since = since.min(written);
            return None;
        }
        let from = started(&path)?;
        let to = ended(&path)?;
        since = since.min(written);
        Some(Stay { tree, from, to })
    };
    let mut stays: Vec<Stay> = transcripts::once(found)
        .into_iter()
        .filter_map(stay)
        .collect();
    stays.sort_by(|a, b| a.from.total_cmp(&b.from));
    Read { stays, since }
}

// The seconds that the builders of `stays`, by their start, were at work in the stretch `lo` to `hi`, a tree counted once at a time.
#[must_use]
pub fn seconds(stays: &[Stay], (lo, hi): (f64, f64)) -> f64 {
    let mut till: HashMap<&str, f64> = HashMap::new();
    let mut sum = 0.0;
    for stay in stays {
        let till = till.entry(&stay.tree).or_insert(lo);
        let to = stay.to.min(hi);
        sum += (to - stay.from.max(*till)).max(0.0);
        *till = till.max(to);
    }
    sum
}

#[cfg(test)]
mod tests;
