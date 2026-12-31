// WHAT A FILING SAYS THE TASK TOUCHES, beside its `FILES=`: a conversion's own ident (`procedure.rs`), else, where neither `FILES=` nor its
// file's own header says, the paths its title and description name, so that the handout holds it apart from a task at work on them. They are
// a guess, since a line may name a path as evidence alone, so the filer is told of them and how to say otherwise.
// PROCESS: POOL_TREES_KEPT_BUSY.paths_written_at_filing

use std::path::Path;

use karo_queue::builder_queue::policy::held::{written_in, Crates};
use karo_records::features::task_file::{self, TOUCHES};

use crate::tick::Env;

// The `touches` of the filing of `line`, `given` the text of its SECTION= file, "" where another says it or its words name no path; and
// what its filer is told of paths read from its words.
pub(super) fn asked(root: &Path, (line, given): (&str, &str), env: Env) -> (String, String) {
    if let Some(ident) = super::procedure::touched(line) {
        return (ident, String::new());
    }
    let files = env("TASK_FILES").unwrap_or_default();
    // a header that does not read is refused where the file is composed
    let header = task_file::split(given).map_or(Vec::new(), |(fields, _)| fields);
    if !files.trim().is_empty() || header.iter().any(|(k, _)| *k == TOUCHES) {
        return (String::new(), String::new());
    }
    let paths = written_in(line, root, &Crates::read(root)).join(" ");
    if paths.is_empty() {
        return (String::new(), String::new());
    }
    let told = format!("task-add: `{TOUCHES}: {paths}` read from its words, FILES= giving none: it waits while a task at work touches one. Where one is named as evidence alone, mend the field in its file\n");
    (paths, told)
}

#[cfg(test)]
mod tests {
    use super::asked;

    // Catches a task filed with a path in its words and none in its file, which was handed out beside a task at work on that path; and a guess
    // written over what the filer said.
    // Asserts POOL_TREES_KEPT_BUSY.paths_written_at_filing.
    #[test]
    fn the_paths_of_the_words_are_taken_where_nobody_said_any() {
        karo_project::testkit::shop();
        let root = std::path::Path::new("/none");
        let of = |line: &str, given: &str, files: &str| {
            let files = files.to_owned();
            asked(root, (line, given), &move |k: &str| {
                (k == "TASK_FILES").then(|| files.clone())
            })
        };
        let line = "mend scripts/gates/a.sh:4, as docs/b.md says";
        let (paths, told) = of(line, "", "");
        assert_eq!(paths, "scripts/gates/a.sh docs/b.md");
        assert!(told
            .starts_with("task-add: `touches: scripts/gates/a.sh docs/b.md` read from its words"));
        let nothing = (String::new(), String::new());
        assert_eq!(of(line, "", "docs/c.md"), nothing);
        let header = "---\ntouches: docs/d.md\n---\n";
        assert_eq!(of(line, header, ""), nothing);
        assert_eq!(of("mend it", "", ""), nothing);
        let conversion = "[procedure: process-decision-conversion] convert `SOME_RULE`";
        assert_eq!(of(conversion, "", "").0, "docs/process/SOME_RULE");
    }
}
