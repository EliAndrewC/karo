// THE TASKS THE GM'S COMPLAINTS WAIT ON (S3732): a complaint whose number nothing counts yet names the task that builds the counter
// (`make complaint-waits`, the escalation guard's `complaint.rs`), in its row's `waits`. Such a task is handed out ahead: it is in the
// designated work while one stands, and first on the priority. Both are worked out from the record at each ranking, so no later
// `make designate` or `make prioritize` takes it off.

use std::path::Path;

use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;

// The complaints' record, in the git common directory.
pub const FILE: &str = "karo-complaints.jsonl";

// `S12` or `F123.T04` as the lists name it, `standalone S12` or `123 T04`; none for any other word.
#[must_use]
pub fn name(task: &str) -> Option<String> {
    if is_standalone(task) {
        return Some(format!("{STANDALONE} {task}"));
    }
    let (key, id) = task.strip_prefix('F')?.split_once('.')?;
    Some(format!("{key} {id}"))
}

// The tasks the complaints under `common` that are not closed wait on, each once, in the complaints' order.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn tasks(common: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for row in crate::lane_log::lines_of(&common.join(FILE)) {
        if row["state"] == "closed" || row["state"] == "dropped" {
            continue;
        }
        if let Some(n) = row["waits"].as_str().and_then(name) {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
    // Catches a closed complaint's counter, or a word that is no task, being handed out ahead.
    #[test]
    fn the_tasks_standing_complaints_wait_on_are_named_once() {
        let d = karo_os::tempdir::TempDir::new("awaited");
        assert!(tasks(&d).is_empty());
        let rows = [
            r#"{"state":"open","waits":"S7"}"#,
            r#"{"state":"open","waits":"F530.T09"}"#,
            r#"{"state":"open","waits":"S7"}"#,
            r#"{"state":"closed","waits":"S8"}"#,
            r#"{"state":"dropped","waits":"S9"}"#,
            r#"{"state":"open","waits":"soon"}"#,
            r#"{"state":"open"}"#,
        ];
        std::fs::write(d.join(FILE), rows.join("\n")).unwrap();
        assert_eq!(tasks(&d), ["standalone S7", "530 T09"]);
    }
}
