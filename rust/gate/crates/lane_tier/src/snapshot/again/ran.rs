// WHICH COMMIT A RERUN'S FAILURE WAS MET AT, AND WHETHER ITS MEND CAME LATER. A batch's attempts are its own run, `develop` asked
// the tests that failed and the batch asked them once more, each at a commit that the lane's row of that attempt names. A test that failed in a run that lacks
// the change that closed its task is mended already, so a task filed for it would send a builder to nothing (S2079).

use std::path::{Path, PathBuf};

use karo_gate_land_base::branches::STAGING;
use karo_records::features::lookup::{home, Folder, Kind};
use karo_records::features::task_file::forms;
use serde_json::Value;

use super::{any_of, id_of, said, whole_header, Batch, Test};
use crate::git::{git, lacks};
use crate::log;

// A rerun's record, and the commit its run ran at where the lane's log says it: a runner stopped in a run leaves no row of it.
pub(super) struct Case {
    pub(super) record: Value,
    pub(super) ran: Option<String>,
}

// Whether `name` is an attempt's file of the batch `id`: its run's, or one asked for it since.
fn is_of(name: &str, id: &str) -> bool {
    name.strip_prefix(id)
        .and_then(|rest| rest.strip_suffix(".log"))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
}

// The attempts' files of the batch `id` and what each holds, in order: its own run's last.
pub(in super::super) fn texts(common: &Path, id: &str) -> Vec<(PathBuf, String)> {
    let dir = common.join(log::DIR).join(crate::ask::ATTEMPTS);
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut files: Vec<PathBuf> = entries
        .filter(|e| is_of(&e.file_name().to_string_lossy(), id))
        .map(|e| e.path())
        .collect();
    files.sort();
    let text = |f: &PathBuf| {
        let held = std::fs::read(f).unwrap_or_default();
        String::from_utf8_lossy(&held).into_owned()
    };
    files.into_iter().map(|f| (f.clone(), text(&f))).collect()
}

// The reruns the attempts of the batch `id` say, in the files' order, each once.
pub(super) fn cases(common: &Path, id: &str) -> Vec<Case> {
    let mut told = Vec::new();
    for (f, text) in texts(common, id) {
        let records = said(&text);
        if !records.is_empty() {
            told.push((f, records));
        }
    }
    if told.is_empty() {
        return Vec::new();
    }
    let log = crate::log::read(common);
    let log = crate::tier::lines(&log);
    let mut all: Vec<Case> = Vec::new();
    for (f, records) in told {
        let ran = at(&log, id, &f);
        for record in records {
            if !all.iter().any(|c| c.record == record) {
                let ran = ran.clone();
                all.push(Case { record, ran });
            }
        }
    }
    all
}

// The commit the attempt `file` of the batch `id` ran at, by its last row in `log`; the batch's own run, by the batch's.
fn at(log: &[&Value], id: &str, file: &Path) -> Option<String> {
    let file = file.to_string_lossy();
    let own = file.ends_with(&format!("/{id}.log"));
    let of = |r: &&&Value| {
        let its = if own {
            r["event"] == "snapshot"
        } else {
            r["attempt"] == *file
        };
        its && r["id"] == id
    };
    log.iter().rev().filter(of).find_map(|r| ran(r))
}

// The commit the row `r` of an attempt says it ran at; none for a row that tells of a run and is not one's.
fn ran(r: &Value) -> Option<String> {
    let key = match r["event"].as_str()? {
        "asked-develop" => karo_project::text("{branches.develop}"),
        "run" | "snapshot" | "asked-again" => "snapshot",
        _ => return None,
    };
    r[key].as_str().map(str::to_owned)
}

// The task of `test` that a change after the batch's `develop` closed on `staging`, and that change, where the run at the commit `ran` did
// not hold it, as far as git can say: where it gives no answer the failure is told, not passed over. A change put out since is no mend:
// its task is open again. Nor is a withdrawal: it changed nothing.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone
pub(super) fn mended(
    tree: &Path,
    batch: &Batch,
    (krate, name): &Test,
    ran: &str,
) -> Option<(String, String)> {
    let [open, closed] = [Folder::Open, Folder::Closed].map(|f| format!("/{}/", f.name()));
    let dir = home(Kind::Standalone).replace(&open, &closed);
    let forms = forms(&format!("again: {krate} {name}"));
    let asked = [&["grep"], &any_of(&forms)[..], &[*STAGING, "--", &dir]].concat();
    let found = git(tree, &asked)?;
    let span = format!("{}..{STAGING}", batch.d, STAGING = *STAGING);
    let mut paths = whole_header(&found, &forms);
    paths.find_map(|path| {
        let text = git(tree, &["show", path])?;
        if text.lines().any(|l| l.starts_with("withdrawn: ")) {
            return None;
        }
        let path = path.split_once(':').map_or(path, |(_, p)| p);
        let log = ["log", "--first-parent", "--no-renames", "--diff-filter=A"];
        let log = [&log[..], &["--format=%H", &span, "--", path]].concat();
        let closing = git(tree, &log).unwrap_or_default();
        let lacked = closing.lines().find(|c| lacks(tree, ran, c))?;
        Some((id_of(path).to_owned(), lacked.to_owned()))
    })
}

#[cfg(test)]
mod tests;
