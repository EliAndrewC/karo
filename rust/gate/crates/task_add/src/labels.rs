// `karo-gate labels` - `make labels`: the labels a task may carry and the weights by which the GM orders the queue
// (`karo_lane::class_tags::labels`). Bare, it lists them.
//
// A WEIGHT: `LABEL=ttt-report WEIGHT=2` (`BUGS=` for its bugs alone) prints the head of the queue as it stands and as the weight would have it, and
// sets nothing. With `WORDS=`, the GM's own, dated, it prints that and then sets it. The next pick goes by it; nothing is committed.
//
// A LABEL: `LABEL=voice NAMES="voice, the read" FILES="docs/a.md"` adds one, or changes how one there is found.
//
// THE TASKS' FIELDS, written in the tree this runs in, for the filing or the hand-in that commits it: `SWEEP=1` lists each open task with no
// `labels` field whose labels are worked out, and each that names a label's thing only in passing, which no program can settle; `SWEEP=write`
// writes the first sort's fields. `T="S12 F498.T06" CARRY="ttt-report"` (or `none`) writes what a person judged.
// PROCESS: BUILDER_SCHEDULING_POLICY.label_weighted

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_queue::builder_queue::policy::{self, labels};
use karo_records::features::lookup::{features, At, Which};
use karo_records::features::task_file::{self, Listed};
use karo_records::features::{line_tags, task_view};
use labels::{Labels, Row, FIELD, NONE};

use crate::builder_tree::{pool, refused, Pool};
use crate::task_add::{lookups::stderr_of, task_move::named};
use crate::tick::Env;
use crate::{read_strict, reply, write_file, Reply};

const USAGE: &str = "usage: make labels | LABEL=<label> WEIGHT=<n>|next [BUGS=<n>|next] [WORDS=\"<the GM's words, dated>\", which sets it] | LABEL=<label> NAMES=\"<words, ...>\" FILES=\"<paths, ...>\" | SWEEP=1|write | T=\"<S12 F498.T06 ...>\" CARRY=\"<labels, or none>\"\n";

// How many of the queue's first tasks a weight's effect is shown by. A GUESS: what some hours of builders take. A labeled task that moves past
// them is said in a line of its own, so none is hidden.
// PROCESS: GUESS
const SHOWN: usize = 15;

// The verb from `cwd`, its words read from `LABELS_LABEL`, `_WEIGHT`, `_BUGS`, `_NAMES`, `_FILES`, `_WORDS`, `_SWEEP`, `_T` and `_CARRY`.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    cli_with(cwd, &karo_text::env::opt)
}

fn cli_with(cwd: &Path, env: Env) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("labels: {no}\n")),
    };
    let var = |k: &str| {
        let said = env(&format!("LABELS_{k}")).unwrap_or_default();
        Some(said.trim().to_owned()).filter(|v| !v.is_empty())
    };
    let done = if let Some(tasks) = var("T") {
        carry(&p.top, &p, (&tasks, var("CARRY").as_deref()), env)
    } else if let Some(how) = var("SWEEP") {
        sweep(&p, how == "write", env)
    } else if let Some(label) = var("LABEL") {
        let list = |v: String| labels::listed(&v);
        let row = Row {
            label,
            names: var("NAMES").map(list),
            files: var("FILES").map(list),
            weight: var("WEIGHT"),
            bugs: var("BUGS"),
            words: var("WORDS").unwrap_or_default(),
            who: p.top.display().to_string(),
            utc: karo_gate_core::record::repo::utc_now(),
        };
        set(&p, &row)
    } else {
        Ok(listing(&p))
    };
    match done {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => refused(format!("labels: refused - {why}\n{USAGE}")),
    }
}

// Each label with its weights, whose words set each and when, and how it is found.
fn listing(p: &Pool) -> String {
    let (all, why) = policy::labels_of(&p.clone);
    let mut out = String::new();
    for l in &all.0 {
        let one = l.weighs(false);
        let _ = writeln!(
            out,
            "labels: {}: weight {one}, its bugs {}",
            l.name,
            l.weighs(true)
        );
        for (of, set) in [("weight", &l.weight), ("bugs", &l.bugs)] {
            if let Some(s) = set {
                let by = if s.utc.is_empty() {
                    "as it starts".to_owned()
                } else {
                    format!("set {} from {}", s.utc, s.who)
                };
                let _ = writeln!(out, "  {of} {}: {} ({by})", s.weight, s.words);
            }
        }
        let _ = writeln!(out, "  named: {}", l.names.join(", "));
        let _ = writeln!(out, "  files: {}", l.files.join(", "));
    }
    if all.0.is_empty() {
        out.push_str("labels: there are none\n");
    }
    out + &why.lines().map(|l| format!("{l}\n")).collect::<String>()
}

// What `row` would move, and then what it set, where the GM's words are given or it sets no weight.
fn set(p: &Pool, row: &Row) -> Result<String, String> {
    let weighs = row.weight.is_some() || row.bugs.is_some();
    if !weighs && row.names.is_none() && row.files.is_none() {
        return Err("LABEL= is given nothing to set: WEIGHT=, BUGS=, NAMES= or FILES=".to_owned());
    }
    let mut new = policy::labels_of(&p.clone).0;
    let given = !row.words.is_empty();
    let mut tried = row.clone();
    if !given {
        tried.words = "tried, not set".to_owned();
    }
    new.take(&tried)?;
    let mut out = String::new();
    if weighs {
        out += &moved(p, &new, &row.label);
        if !given {
            let _ = writeln!(
                out,
                "labels: nothing set: WORDS=\"<the GM's words, dated>\" with the same line sets it"
            );
            return Ok(out);
        }
    }
    labels::add(&p.common, row)?;
    let own = new.named(&row.label).cloned().unwrap_or_default();
    let _ = writeln!(
        out,
        "labels: {} set: weight {}, its bugs {} - it holds at the next pick, nothing to commit",
        own.name,
        own.weighs(false),
        own.weighs(true)
    );
    Ok(out)
}

// The head of the queue as it stands and under the labels `new`, and where each task that carries `label` goes.
fn moved(p: &Pool, new: &Labels, label: &str) -> String {
    let r = policy::ranked(&p.clone, "");
    let names =
        |all: &[policy::Ranked]| -> Vec<String> { all.iter().map(|w| w.work.name()).collect() };
    let after = policy::reweighed(&r, &p.clone, new);
    let own: Vec<String> = names(&after)
        .into_iter()
        .zip(&after)
        .filter(|(_, w)| w.work.labels.iter().any(|c| c.label == label))
        .map(|(n, _)| n)
        .collect();
    let (before, after) = (names(&r.work), names(&after));
    let mut out = format!("labels: the first {SHOWN} of the queue, as it stands and as it would be ({label} marked *):\n");
    let marked = |n: &String| format!("{n}{}", if own.contains(n) { " *" } else { "" });
    for (n, (was, is)) in before.iter().zip(&after).take(SHOWN).enumerate() {
        let arrow = if was == is { "  " } else { "->" };
        let _ = writeln!(
            out,
            "  {:>3}  {:<20} {arrow} {}",
            n + 1,
            marked(was),
            marked(is)
        );
    }
    let place =
        |all: &[String], name: &String| all.iter().position(|n| n == name).unwrap_or_default() + 1;
    for n in &own {
        let _ = writeln!(
            out,
            "labels: {n}: place {} -> {}",
            place(&before, n),
            place(&after, n)
        );
    }
    if own.is_empty() {
        let _ = writeln!(
            out,
            "labels: no task that could start now carries {label}: nothing moves"
        );
    }
    out
}

// Every open task's file of the tree at `root` that reads, each with the folder whose filing lock guards it: its feature's, or the standalone
// tasks'.
fn open(root: &Path) -> Result<Vec<(PathBuf, Listed)>, String> {
    let at = At::Tree(root);
    let mut out = Vec::new();
    for home in features(at, Which::Open)?.iter().map(Some).chain([None]) {
        let files = task_file::listed(at, home)?;
        for f in files.into_iter().filter(|f| f.open && f.task.is_ok()) {
            let path = root.join(&f.path);
            let own = path.parent().unwrap_or(root).to_path_buf();
            out.push((home.map_or(own, |h| root.join(&h.path)), f));
        }
    }
    Ok(out)
}

// The words of `file`'s line after its id.
fn title(file: &Listed) -> String {
    let line = task_view::line(file);
    let first = line.lines().next().unwrap_or_default();
    let after = first.split_once(task_view::own_id(file));
    after.map_or("", |(_, t)| t.trim_start()).to_owned()
}

// The field of the open tasks `files` written, each its own value, under the filing lock of each one's feature.
fn write(root: &Path, files: &[(&PathBuf, &Listed, String)], env: Env) -> Result<(), String> {
    let mut held = BTreeMap::new();
    for (home, file, value) in files {
        if !held.contains_key(home) {
            let lock = crate::task_add::lock(root, home, env);
            held.insert(*home, lock.map_err(stderr_of)?);
        }
        let path = root.join(&file.path);
        let text = read_strict(&path)?;
        let new = task_file::with_field(&text, FIELD, value).map_err(named(&file.path))?;
        write_file(&path, new.as_bytes())?;
    }
    Ok(())
}

fn sweep(p: &Pool, writes: bool, env: Env) -> Result<String, String> {
    // by the labels of the tree whose files are written
    let all = labels::read(&p.top, &p.common).0;
    let files = open(&p.top)?;
    let (mut found, mut out, mut doubted) = (Vec::new(), String::new(), String::new());
    let mut doubts = 0;
    for (home, file) in &files {
        let title = title(file);
        if line_tags::value(&title, FIELD).is_some() {
            continue;
        }
        let own = all.worked_out(&title);
        if !own.labels.is_empty() {
            let value = own.labels.join(", ");
            let _ = writeln!(out, "  {}: {value}", file.id());
            found.push((home, file, value));
        } else if !own.in_doubt.is_empty() {
            doubts += 1;
            let _ = writeln!(doubted, "  {}: {}?", file.id(), own.in_doubt.join(", "));
        }
    }
    if writes {
        write(&p.top, &found, env)?;
    }
    let did = if writes {
        "written"
    } else {
        "to write, SWEEP=write"
    };
    Ok(format!(
        "labels: {} open tasks read; the labels of {} worked out ({did}):\n{out}labels: {doubts} name a label's thing only in passing, for a person to settle, T=\"<task>\" CARRY=\"<label, or {NONE}>\":\n{doubted}",
        files.len(),
        found.len(),
    ))
}

// The labels `carried` written on the tasks `tasks`, by the id each one's file is named for.
fn carry(
    root: &Path,
    p: &Pool,
    (tasks, carried): (&str, Option<&str>),
    env: Env,
) -> Result<String, String> {
    let field = carried.ok_or("T= is given and CARRY= is not")?;
    if let Some(word) = labels::read(root, &p.common).0.unknown(field).first() {
        return Err(format!("there is no label `{word}`"));
    }
    let own = labels::listed(field).join(", ");
    let value = if own.is_empty() { NONE.to_owned() } else { own };
    let files = open(root)?;
    let mut found = Vec::new();
    for t in tasks.split([' ', ',']).filter(|t| !t.is_empty()) {
        let file = files.iter().find(|(_, f)| f.id() == t);
        let (home, file) = file.ok_or_else(|| format!("{t} is no open task (S12, F498.T06)"))?;
        found.push((home, file, value.clone()));
    }
    write(root, &found, env)?;
    Ok(format!(
        "labels: {} of {tasks} carry {value} - to be filed: make file-staged MSG=\"<subject>\"\n",
        found.len()
    ))
}

#[cfg(test)]
mod tests;
