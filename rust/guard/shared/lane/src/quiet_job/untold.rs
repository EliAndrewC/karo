// WHO MENDS A QUIET JOB THAT FAILED, AND WHAT THE SESSION IS TOLD OF IT. The failure is a note, one file a job in `jobs/untold` of the lane's
// directory, which one of the two takes, by a rename that only one can make:
//
// - the coordinating session at its next tool call or prompt ([`taken`]), and the mending is then its own;
// - a helper of its desk where the session is idle ([`given`]). The session is told at its next turn that a helper has it, or, once the helper is
//   done, what came of it ([`say`]).
//
// Before this a helper took every failure, and the session heard of none: on 2026-12-30 it told the GM that a refused filing was made, and
// it refiled three beside the helper.
// PROCESS: `COORDINATOR_KEPT_AWAKE.failed_job_told`
//
// A job that went well is told the session too, at the same call or prompt and by the same notes ([`well`]): the numbers its filings gave and
// what they held back. Till then these stood in its output alone, and on 2026-12-29 the session opened two such outputs before it could go on.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{dir, output, End, WAIT};

// A failure nobody has, one given to a helper whose ask is not laid yet, and a line the session is to be told.
const FAILED: &str = "failed";
const GIVEN: &str = "given";
const SAY: &str = "say";

// How many of a job's refusals are told, and how much of each, in characters: the rest stands in its output.
// PROCESS: GUESS
const REFUSALS: usize = 3;
// PROCESS: GUESS
const SHOWN: usize = 240;

// How the lane's line of a job's end opens.
pub(super) const OPENS: &str = "lane: quiet job ";

fn at(common: &Path, id: &str, kind: &str) -> PathBuf {
    dir(common).join("untold").join(format!("{id}.{kind}"))
}

// The notes that end in `kind`, oldest first, each by its job's id.
fn ids(common: &Path, kind: &str) -> Vec<String> {
    let all = std::fs::read_dir(dir(common).join("untold"));
    let names = all.into_iter().flatten().filter_map(Result::ok);
    let mut ids: Vec<String> = names
        .filter_map(|f| {
            let name = f.file_name().into_string().ok()?;
            Some(name.strip_suffix(&format!(".{kind}"))?.to_owned())
        })
        .collect();
    ids.sort();
    ids
}

// What refused in the job's output `text`: each line that says so or that a make's failure follows; with none, its last line.
fn refusals(text: &str) -> String {
    let made = |l: &str| l.starts_with("make: ***");
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let mut found: Vec<&str> = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let before = lines.get(n + 1).is_some_and(|next| made(next));
        let says = line.contains(": refused") || line.contains("BLOCKED (");
        if (says || before) && !made(line) && !found.contains(line) {
            found.push(line);
        }
    }
    if found.is_empty() {
        found.extend(lines.last());
    }
    let short = |l: &&str| l.trim().chars().take(SHOWN).collect::<String>();
    let said: Vec<String> = found.iter().take(REFUSALS).map(short).collect();
    said.join("; ")
}

// What came of the filings in the job's output `text`: the tasks filed and what the last `file-staged` held back; with neither, its last
// line, since a script that hides its makes' words prints what its writer wants to know. None where it printed nothing.
fn results(text: &str) -> Option<String> {
    let mut filed: Vec<&str> = Vec::new();
    let mut held = None;
    let mut last = None;
    for line in text.lines().map(str::trim) {
        // the words of `task_add` and `file_staged` in the gate; what is held back is said after the line of the filing it is of
        if let Some(said) = line.strip_prefix("task-add: ") {
            let ends = [" FILED", " filed in "];
            let id = ends.iter().find_map(|end| Some(said.split_once(end)?.0));
            let id = id.filter(|id| id.split(' ').count() <= 2 && !filed.contains(id));
            filed.extend(id);
        } else if let Some(said) = line.strip_prefix("file-staged: ") {
            if said.starts_with("held back, not filed") {
                held = Some(said);
            } else if said.contains(" filed onto refs/") {
                held = None;
            }
        }
        if !line.is_empty() && !line.starts_with("lane: ") {
            last = Some(line);
        }
    }
    let short = |l: &str| l.chars().take(SHOWN).collect::<String>();
    let filed = (!filed.is_empty()).then(|| format!("{} filed", filed.join(", ")));
    let said: Vec<String> = filed.into_iter().chain(held.map(short)).collect();
    if said.is_empty() {
        return last.map(|l| format!("its last line: {}", short(l)));
    }
    Some(said.join("; "))
}

// Has the session told that the job `id`, `what` it does, went well, and what came of it. A wait that the hook ran apart is not told: the job
// it waited for is.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
pub(super) fn well(common: &Path, id: &str, what: &str) -> std::io::Result<()> {
    // an id is the time its job began and its script's name
    let name = id.split_once('-').map_or(id, |(_, name)| name);
    if name.starts_with(WAIT) {
        return Ok(());
    }
    let log = output(common, id);
    let out = std::fs::read(&log).unwrap_or_default();
    let came = results(&String::from_utf8_lossy(&out));
    let came = came.unwrap_or_else(|| "it printed nothing".to_owned());
    let text = format!("job done: {came} ({what}; {})", log.display());
    let to = at(common, id, SAY);
    std::fs::create_dir_all(to.with_file_name(""))?;
    karo_os::file_swap::put(&to, text.as_bytes())
}

// Keeps the end `how` of the job `id`, `what` it does, which the lane's log says in `line`. One that made its filings and more has not failed,
// but somebody is to read what came of the rest, so it is kept too, and told as what it is.
pub(super) fn keep(
    common: &Path,
    id: &str,
    what: &str,
    (how, line): (&End, &str),
) -> std::io::Result<()> {
    let out = std::fs::read(output(common, id)).unwrap_or_default();
    let why = if matches!(how, End::Beside(_)) {
        "job done, its filings made; read what came of the rest".to_owned()
    } else {
        format!("job failed: {}", refusals(&String::from_utf8_lossy(&out)))
    };
    let note = json!({"what": what, "why": why, "line": line});
    let to = at(common, id, FAILED);
    std::fs::create_dir_all(to.with_file_name(""))?;
    karo_os::file_swap::put(&to, note.to_string().as_bytes())
}

// Takes the note `id` of `kind` from every other reader, and gives its text; none where another was first.
fn take(common: &Path, id: &str, kind: &str) -> Option<String> {
    let own = at(common, id, &format!("{kind}.{}", std::process::id()));
    std::fs::rename(at(common, id, kind), &own).ok()?;
    let text = std::fs::read_to_string(&own).ok();
    let _ = std::fs::remove_file(own);
    text
}

// Whether the session has anything to be told.
#[must_use]
pub fn waits(common: &Path) -> bool {
    [FAILED, SAY].iter().any(|k| !ids(common, k).is_empty())
}

// What the session is told now, a line a job, each once: a failure it takes on by hearing of it, a helper at work on one, what a
// helper did, and what came of a job that went well.
#[must_use]
pub fn taken(common: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for id in ids(common, FAILED) {
        if let Some(text) = take(common, &id, FAILED) {
            let note: Value = serde_json::from_str(&text).unwrap_or_default();
            let of = |k: &str| note[k].as_str().unwrap_or_default();
            let log = output(common, &id);
            out.push(format!(
                "{} ({}; {}). Yours, no helper has it",
                of("why"),
                of("what"),
                log.display()
            ));
        }
    }
    let said = ids(common, SAY).into_iter();
    out.extend(said.filter_map(|id| take(common, &id, SAY)));
    out
}

// The failures that a helper now has and the session no longer, each as the lane's log says it. One stays here until its ask is laid
// ([`laid`]), so that a watchdog which ends between the two leaves it to the next.
#[must_use]
pub fn given(common: &Path) -> Vec<String> {
    for id in ids(common, FAILED) {
        let _ = std::fs::rename(at(common, &id, FAILED), at(common, &id, GIVEN));
    }
    let line = |id: String| {
        let text = std::fs::read_to_string(at(common, &id, GIVEN)).ok()?;
        let note: Value = serde_json::from_str(&text).ok()?;
        note["line"].as_str().map(str::to_owned)
    };
    ids(common, GIVEN).into_iter().filter_map(line).collect()
}

// The ids of the jobs whose ends the asks `asks` hold.
#[must_use]
pub fn named(asks: &str) -> Vec<String> {
    let lines = asks.lines().filter(|l| l.starts_with(OPENS));
    let id = |l: &str| {
        let (_, tail) = l.rsplit_once("(its output ")?;
        let file = tail.split_once(".log")?.0;
        file.rsplit('/').next().map(str::to_owned)
    };
    lines.filter_map(id).collect()
}

// The asks `asks` are on the desk: the session is to be told that a helper has each failure in them.
pub fn laid(common: &Path, asks: &str) {
    for id in named(asks) {
        if at(common, &id, GIVEN).exists() {
            say(
                common,
                &id,
                "a helper has it: leave it, and do not call it done. What comes of it is told here",
            );
            let _ = std::fs::remove_file(at(common, &id, GIVEN));
        }
    }
}

// Has the session told `words` of the job `id`, in place of what it was still to be told of it.
pub fn say(common: &Path, id: &str, words: &str) {
    tell(common, id, &format!("quiet job {id}: {words}"));
}

// Has the session told `text` at its next call, under the name `id`, in place of what stood there.
pub fn tell(common: &Path, id: &str, text: &str) {
    let to = at(common, id, SAY);
    let _ = std::fs::create_dir_all(to.with_file_name(""));
    let _ = karo_os::file_swap::put(&to, text.as_bytes());
}

// No helper answered `asks`, which wake the session as they stand: it is not told of a helper that has them.
pub fn unsay(common: &Path, asks: &str) {
    for id in named(asks) {
        let _ = std::fs::remove_file(at(common, &id, SAY));
    }
}

#[cfg(test)]
mod tests;
