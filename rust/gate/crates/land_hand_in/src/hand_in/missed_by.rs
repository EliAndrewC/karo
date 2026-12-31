// A bug that got past its builder's checks is a miss of our question lists as a correction of the GM's is, where it is a serious one. The
// builder that mends it knows its cause, so its message says which question should have caught it, or that none should have: no
// agent is started for it, and a lesser bug is asked nothing. A line that names a question opens a row in the record of the misses
// (`karo_lane::missed`) once the work is in, whatever the bug: a second bug of one cause is told so.
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question

use std::path::Path;

use karo_gate_task_brief::builder_done::Found;
use karo_gate_task_tick::tick::spec_dir;
use karo_lane::class_tags::severity::FIELD;
use karo_lane::missed::{add, said, BUG, LINE, LISTS};
use karo_lane::owed_due::stamp;
use karo_records::features::task_view;
use serde_json::{json, Value};

// The severities whose mend is asked.
// PROCESS: GUESS
const SERIOUS: [&str; 3] = ["showstopper", "critical", "major"];

// The field `key` of the head of a task's own file, "" where it has none.
fn field<'a>(text: &'a str, key: &str) -> &'a str {
    let value = |l: &'a str| l.strip_prefix(key)?.strip_prefix(": ");
    text.lines()
        .skip(1)
        .take_while(|l| *l != "---")
        .find_map(value)
        .unwrap_or_default()
}

fn text_of(tree: &Path, feature: &str, task: &str) -> String {
    let (feature, id) = karo_text::names::own(feature, task);
    spec_dir(tree, feature)
        .map(|d| task_view::own_text(&d, id))
        .unwrap_or_default()
}

// The refusal of a hand-in that mends a serious bug and does not say what should have caught it, or whose line names no question.
pub fn refused(f: &Found, tree: &Path) -> Option<String> {
    let serious = |t: &String| {
        let text = text_of(tree, f.feature(), t);
        SERIOUS
            .iter()
            .find(|s| field(&text, FIELD).starts_with(**s))
            .map(|s| (t.clone(), *s))
    };
    let msg = f.message();
    let bug = f.tasks().iter().find_map(serious);
    if bug.is_none() && !msg.lines().any(|l| l.starts_with(LINE)) {
        return None;
    }
    let why = said(tree, &msg).err()?;
    let of = bug.map_or_else(String::new, |(t, s)| {
        format!("{t} mends a {s} bug that got past our checks, and ")
    });
    Some(format!("hand-in: refused - nothing done: {of}{why}. Add one line to MSG, with a blank line before it, then run make builder-done again:\n  {LINE}<list> <number>: <why it did not catch it>, a page and a question of {LISTS}/, as `{LINE}hooks 4: it was not asked of a standing hook`; new-<two or three words> for the number where no list asks it yet; or `{LINE}none: <the test or tool that catches it, or why no question could>`, a sound answer\n"))
}

// The row of the question that the message of `f` names, read while its tree still holds the work.
pub fn row(f: &Found) -> Option<Value> {
    let (list, q, why) = said(f.tree(), &f.message()).ok().flatten()?;
    let task = &f.tasks()[0];
    let title = field(&text_of(f.tree(), f.feature(), task), "title").to_owned();
    let title = if title.is_empty() {
        f.message().lines().next().unwrap_or_default().to_owned()
    } else {
        title
    };
    let now = stamp(
        karo_os::cpu::began()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    );
    Some(
        json!({"utc": now, "state": "named", "from": BUG, "words": title, "work": format!("the bug {} {task} mends", f.feature()), "list": list, "q": q, "why": why, "answered": now}),
    )
}

// Opens the row `row` once the work is in; a warning where it could not be written.
pub fn noted(common: &Path, row: Option<&Value>) -> String {
    if row.is_none_or(|row| add(common, row)) {
        return String::new();
    }
    "hand-in: the question that missed the bug could not be written to the record of the misses\n"
        .to_owned()
}
