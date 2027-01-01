// `layout kept [<task>]`, as `make where` asks it: where the tool that runs stands, where the logs are, and with a task its notes and its
// builder's report. Replayed plan reviewers looked for these over the whole disk, up to 22 minutes a search (S3479).
//
// A copy of the repository keeps no logs of its own. One made with `git clone --shared` names the repository it came of among its objects,
// and is told of that one's logs.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

// What is kept in the git common directory, a line each: its name there and what it holds. One that is not there is not told.
const LOGS: &str = "\
karo-events  what every command and tool call took, a file a feature (.jsonl)
karo-events/usage/usage.jsonl  the turns and tokens of each agent, by its task
builder-pool.log  each builder's tree: taken, briefed, handed in, freed
karo-lane/lane.jsonl  what the landing lane did
karo-lane/jobs  the prompts and logs of the jobs the lane started
karo-ttt-pages  the pages make ttt has made: read one before running it again
karo-handoffs  the notes of every task
karo-reports  the report of every builder";

// The program that answers, and the account's home.
pub struct Us {
    pub program: PathBuf,
    pub home: PathBuf,
}

impl Us {
    pub fn here() -> Self {
        Self {
            program: std::env::current_exe().unwrap_or_default(),
            home: std::env::var_os("HOME").unwrap_or_default().into(),
        }
    }
}

// How the files of `task` name it: `S12` as `S12`, `F534.T13` as `534-T13`. None where it is no task's id.
pub fn key(task: &str) -> Option<String> {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let after = |s: &str, letter: char| s.strip_prefix(letter).is_some_and(number);
    match task.split_once('.') {
        None => after(task, 'S').then(|| task.to_owned()),
        Some((feature, t)) => {
            (after(feature, 'F') && after(t, 'T')).then(|| format!("{}-{t}", &feature[1..]))
        }
    }
}

// The places of the repository whose common directory is `common`, a line each; the last has no newline.
pub fn told(common: &Path, task: Option<&str>, us: &Us) -> String {
    let from = came_of(common);
    let at = from.as_deref().unwrap_or(common);
    let mut out = format!(
        "{}  the tool's program; `scripts/gates/karo-gate.sh <verb>` in a tree runs the right one",
        us.program.display()
    );
    if from.is_some() {
        let _ = write!(out, "\n{}  the repository this copy came of", at.display());
    }
    let there = |l: &&str| at.join(l.split("  ").next().unwrap_or_default()).exists();
    for line in LOGS.lines().filter(there) {
        let _ = write!(out, "\n{}/{line}", at.display());
    }
    let sessions = us.home.join(".claude/projects");
    if sessions.is_dir() {
        let _ = write!(out, "\n{}  the sessions' transcripts", sessions.display());
    }
    if let Some(task) = task {
        let found = of_task(at, task);
        for path in &found {
            let _ = write!(out, "\n{}  of the task", path.display());
        }
        if found.is_empty() {
            out.push_str("\nno notes and no report of the task are kept");
        }
    }
    out
}

// The common directory of the repository that a shared clone takes its objects from.
fn came_of(common: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(common.join("objects/info/alternates")).ok()?;
    Some(Path::new(text.lines().next()?).parent()?.to_path_buf())
}

// The notes and reports whose names hold `task` whole, in order.
fn of_task(at: &Path, task: &str) -> Vec<PathBuf> {
    let dirs = ["karo-handoffs", "karo-reports"];
    let files = dirs
        .iter()
        .filter_map(|d| std::fs::read_dir(at.join(d)).ok());
    let paths = files.flatten().flatten().map(|e| e.path());
    let mut out: Vec<PathBuf> = paths.filter(|p| names(p, task)).collect();
    out.sort();
    out
}

fn names(path: &Path, task: &str) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    format!("-{}-", name.replace('.', "-")).contains(&format!("-{task}-"))
}

#[cfg(test)]
mod tests;
