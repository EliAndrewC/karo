// `make task-add` refuses any task of a Closed feature and says where the task goes instead. An open feature takes any number. A filing by
// hand is given the standalone form of its own command beside that ([`or_standalone`]), since a builder can claim no successor.

use std::path::Path;

use karo_records::features::{closed_by_status, closed_text, successors};

use crate::tick::spec_dir;
use crate::{reply, Reply};

// The refusal of a filing into the feature at `d`; `None` where it may be filed.
pub(super) fn refusal(d: &Path) -> Option<Reply> {
    let text = std::fs::read_to_string(d.join("spec.md")).unwrap_or_default();
    let head = head(d, &text)?;
    let instead = elsewhere(d, &text).unwrap_or_else(|| NONE_NAMED.to_owned());
    Some(reply(String::new(), format!("{head}. {instead}\n"), 2))
}

// `refused`, a feature's refusal, with `line`, the command that files the task as a standalone one, under it.
// PROCESS: FEATURE_TASK_CAP.standalone_named
pub(super) fn or_standalone(mut refused: Reply, line: &str) -> Reply {
    refused.stderr += &format!("Or file it as a standalone task:\n{line}\n");
    refused
}

// The head of the refusal of a filing into a feature whose spec's `**Status**:` closes it; `None` for an open one.
// It refuses and does not only warn, because no live work reads a closed feature's directory and a box there would never be seen: a
// finding in its code goes to its successor.
// PROCESS: FEATURE_TASK_CAP.closed_takes_none
fn head(d: &Path, text: &str) -> Option<String> {
    if !closed_text(text) {
        return None;
    }
    let status = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("**Status**:"))
        .map(str::trim)
        .unwrap_or_default();
    let status: String = status.chars().take(80).collect();
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    Some(format!("task-add: refused, nothing written - {name}'s spec Status closes it ({status}): a Closed feature takes no task (489 FR-010)"))
}

// Where the refused task goes instead: the last successor the spec text `text` names whose own spec is not Closed, with the command that
// files there. A successor with no directory is read as open. Where all are Closed a further one is claimed first; `None` where the
// spec names none.
// PROCESS: FEATURE_TASK_CAP.closed_takes_none
fn elsewhere(d: &Path, text: &str) -> Option<String> {
    let named = successors(text);
    if named.is_empty() {
        return None;
    }
    let (root, _) = karo_records::features::lookup::place_of(d);
    let open = last_open(&root, &named);
    let list = named.join(", ");
    Some(match open {
        Some(n) => format!("File it in a successor its spec's **Successors**: line names - {list} - `make task-add F={n}` (the last one whose spec is not Closed, 489 D1)"),
        None => format!("File it in a successor its spec's **Successors**: line names - {list} - every one of them Closed: claim a further successor (`make claim SLUG=<slug>`) and record it on that line by a spec amendment (489 D3)"),
    })
}

// The last of the successors `named` whose spec in the tree `root` is not Closed.
pub(super) fn last_open<'a>(root: &Path, named: &'a [String]) -> Option<&'a String> {
    named
        .iter()
        .rev()
        .find(|n| spec_dir(root, n).is_none_or(|s| !closed_by_status(&s).unwrap_or(false)))
}

// What is said where the spec names no successor.
const NONE_NAMED: &str = "Its spec names no **Successors**:, so claim one first (`make claim SLUG=<slug>`), record it on that line by a spec amendment and file there";
