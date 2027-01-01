// THE THREE PARTS OF A TASK AS IT IS FILED (`karo_records::features::task_words`): `TITLE=`, what it is; `DESCRIPTION=`, enough to understand it
// and to know a duplicate, the field `description` of its file; and `DETAILS=`, what only its builder needs, the first of the file's text. The
// questions that go by a filing's words read title and description both, and those of what is quoted or named the details too.
//
// A title or a description out of form is refused ([`held`]). A SECTION= file's own header may give the description.
// PROCESS: TASK_IS_ITS_OWN_FILE.three_parts

use std::path::Path;

// What opens the details in a task's file. No heading: the words before the heading of its section are what a plan review is shown as asked.
use karo_gate_plan::plan::template::DETAILS as OPENS;
use karo_records::features::task_file::{self, DESCRIPTION};
use karo_records::features::task_words;
use karo_text::task_parts;

use super::{one_line, own_file::refusal};
use crate::tick::Env;
use crate::Reply;

// `title` with the description of the filing by `words` from `cwd`, as a line has the two.
//
// # Errors
// A description given both ways.
pub(super) fn described(
    words: &[String],
    cwd: &Path,
    title: &str,
    env: Env,
) -> Result<String, Reply> {
    let given = env("TASK_DESCRIPTION").unwrap_or_default();
    let given = one_line(given.trim()).into_owned();
    let (_, _, _, section, _) = super::flags(words, "");
    // a file that does not read is refused where its text is taken
    let draft = std::fs::read_to_string(cwd.join(section)).unwrap_or_default();
    let header = task_file::split(&draft).map_or(Vec::new(), |(fields, _)| fields);
    let drafted = header.iter().find(|(k, _)| *k == DESCRIPTION);
    match drafted.map(|(_, v)| *v) {
        Some(_) if !given.is_empty() => Err(refusal(
            "DESCRIPTION= given, and the SECTION= file's header has its own `description`: give one",
        )),
        // with no title there is nothing to file, which its caller says
        _ if title.trim().is_empty() => Ok(title.to_owned()),
        drafted => Ok(task_words::joined(title, drafted.unwrap_or(&given))),
    }
}

// Refuses the filing whose `title`, without its tags and its wait, or whose `description` is not in form, every fault in one refusal.
// PROCESS: TASK_IS_ITS_OWN_FILE.form_refused
pub(super) fn held(title: &str, description: &str) -> Result<(), Reply> {
    let faults = task_parts::faults(title, description);
    if faults.is_empty() {
        return Ok(());
    }
    super::record("refused", title, "title-form");
    Err(refusal(&faults.join("; ")))
}

// The filing's details and, of a fault filed from another project, where it was found; "" for none.
pub(super) fn details(env: Env) -> String {
    let given = env("TASK_DETAILS").unwrap_or_default();
    super::factory::placed(given.trim(), env)
}

// `details` as the filing's questions read them: on one line and without the mark of a list or a quotation that opens a line, since a quote of the GM's is
// looked for right after their name and to its end on the same line.
pub(super) fn flat(details: &str) -> String {
    let bare = |l: &str| {
        let l = l.trim_start();
        let marked = ["- ", "* ", "> "].iter().find_map(|m| l.strip_prefix(m));
        marked.unwrap_or(l).to_owned()
    };
    let lines: Vec<String> = details.lines().map(bare).collect();
    let words: Vec<&str> = lines.iter().flat_map(|l| l.split_whitespace()).collect();
    words.join(" ")
}

// `details` as they open the text of a task's file. An indented checkbox there would be read as a research box the task owes, so one loses its indent.
pub(super) fn opening(details: &str) -> String {
    if details.is_empty() {
        return String::new();
    }
    let flat = |l: &str| {
        let bare = l.trim_start();
        let kept = if bare.starts_with("- [") { bare } else { l };
        format!("{kept}\n")
    };
    let lines: String = details.lines().map(flat).collect();
    format!("{OPENS}{lines}\n")
}
