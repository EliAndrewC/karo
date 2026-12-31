// AN ANALYSIS READ BY ANOTHER: a measurement whose result is a judgment the GM or a setting will rest on has its leading figure made again,
// three of its cases read and its conclusion weighed by one agent that did not write it (`analysis-read`), before its hand-in.
//
// WHICH ONES: the sort a task was filed with does not tell. Of the 12 standalone analyses S2583 counted, none was filed as one (2026-12-28). So every
// measurement owes the reading but a quick count and a tool, and one whose section says, on a line [`PLAIN`], why nothing rests on it.
//
// The reader writes its verdict beside the record, as [`FILE`]. There is one reading: what it blocks on is mended, a line [`MENDED`] in that
// file saying how, and nobody reads it again.
//
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.analysis_read_by_another

use std::path::Path;

use karo_records::features::task_file::TaskFile;
use karo_records::features::task_view;

use super::once;
use super::questions::{measured_sort, MEASUREMENT};

// The verdict's file, in the folder of the record it is of.
pub const FILE: &str = "read-by-another.md";
const PLAIN: &str = "**Plain figure.** ";
const MENDED: &str = "**Mended.** ";

// Does `text` hold a line that opens with `opens` and says something after it, no unfilled `<...>`?
fn says(text: &str, opens: &str) -> bool {
    let said = |l: &str| l.strip_prefix(opens).map(str::trim).map(str::to_owned);
    text.lines()
        .filter_map(said)
        .any(|s| !s.starts_with('<') && karo_base::escape::enough(&s))
}

// Does the measurement whose plan section is `section` owe the reading?
fn owed(section: &str) -> bool {
    let sort = measured_sort(section).unwrap_or_default();
    let light = |s: &str| s.starts_with("quick count") || s == "a tool";
    !sort.split(" and ").any(light) && !says(section, PLAIN)
}

// Is `t` a measurement that lands no code, by the type and the kind its file was filed with?
fn measures(t: &TaskFile) -> bool {
    let types = t.work_type.as_deref().unwrap_or_default();
    let kind = t.other("kind").unwrap_or_default();
    types.split(',').any(|t| t.trim() == MEASUREMENT)
        && ["docs/", "measurement/"]
            .iter()
            .any(|k| kind.starts_with(k))
}

// The first of `tasks`, of the feature at `dir`, that owes the reading: by its own file, or because its builder was `briefed` to measure.
#[must_use]
pub fn owing(dir: &Path, tasks: &[String], briefed: bool) -> Option<String> {
    let sections = once::sections(dir);
    let files = once::files(dir);
    let filed = |t: &str| {
        let file = task_view::holding(&files, t).and_then(|f| f.task.as_ref().ok());
        file.is_some_and(measures)
    };
    let own = |t: &str| sections.get(t).map_or("", String::as_str);
    let mut all = tasks.iter();
    all.find(|t| (briefed || filed(t)) && owed(own(t))).cloned()
}

// The dispatch of the reading of `task`'s record in the tree at `root`, with the way out of it.
fn dispatch(root: &Path, task: &str) -> String {
    format!("dispatch the prompt below to the agent its AGENT line names, in the background, once the record is written; wait by make wait-reply FORM=plan-review. BLOCKED: mend the record, and say how in its {FILE} on a line `{MENDED}<how>`; no second reading. Where nobody will judge or set anything by the figure, the section says so in its place, on a line `{PLAIN}<why nothing rests on it>`\nAGENT: analysis-read\nTREE={} TASK={task}: read the record this task adds there, and write {FILE} beside its results.md", root.display())
}

// What `make decide` adds for `task` of the feature at `dir`, which owes no plan review; "" where no reading is owed.
pub(super) fn told(root: &Path, dir: &Path, task: &str) -> String {
    let owes = owing(dir, &[task.to_owned()], false);
    owes.map_or_else(String::new, |t| format!("\ndecide: {}", dispatch(root, &t)))
}

// Why the hand-in of `task`, which owes the reading, is held in the tree at `root`, or None. `records` are the paths of the saved
// measurements it changes; with none there is nothing to read.
#[must_use]
pub fn refusal(root: &Path, task: &str, records: &[&str]) -> Option<String> {
    if records.is_empty() {
        return None;
    }
    let verdicts: Vec<String> = records
        .iter()
        .filter(|p| p.ends_with(&format!("/{FILE}")))
        .filter_map(|p| std::fs::read_to_string(root.join(p)).ok())
        .collect();
    let stands = |v: &String| v.starts_with("CLEAR") || v.starts_with("BLOCKED") && says(v, MENDED);
    if !verdicts.is_empty() && verdicts.iter().all(stands) {
        return None;
    }
    let why = if verdicts.is_empty() {
        format!("no {FILE} stands beside its record")
    } else {
        format!("its {FILE} opens with no CLEAR, nor with BLOCKED and a line `{MENDED}<how>`")
    };
    Some(format!("{task} is a measurement, whose conclusion is read by an agent that did not write it before it is handed in, and {why} - {}", dispatch(root, task)))
}

#[cfg(test)]
mod tests;
