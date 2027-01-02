// A LANDED SPEED-UP WHOSE COUNT ON DEVELOP'S TWO KEPT BUILDS SHOWS NO GAIN FILES A TASK THAT TAKES IT OUT, AND ONE THAT COULD NOT BE COUNTED A TASK
// THAT COUNTS IT BY HAND, so that nobody has to ask `make kept-counts`. The results stand in the tools' folder (`counts/<task>/result`, written by
// `scripts/hooks/lib/tool-counts.sh`); the id of the task filed stands beside each in [`FILED`]. The folder is every project's, so a result
// is filed by the runner of the repository it was counted for alone. One is filed a batch, the rest beside the batches after it, and one whose
// filing fails holds up no other.
// PROCESS: HOOK_AND_GUARD_BRANCH.kept_builds_counted

use std::path::{Path, PathBuf};

use karo_lane_facts::program_filing::{kept_count, Counted};
use karo_os::kept_build;
use karo_text::layout::{common_dir, Layout};

use super::again::{open_with, Filing};
use super::beside::Files;
use super::look::{put_off, unfiled};
use crate::log;
use crate::tier::at;

const FILED: &str = "filed";

// Files the first result that owes a task and has none.
//
// # Errors
// A file or a line of the log that could not be written.
pub(super) fn filed(t: &Files) -> Result<(), String> {
    for (folder, line) in owed(t.common) {
        let Some((task, what)) = read(&line) else {
            continue;
        };
        let header = format!("kept-count: {task}");
        let tree = Layout::from_common(t.common).coordinator();
        let mark = folder.join(FILED);
        // filed by a run that was cut short before it said so
        if let Some(id) = open_with(&tree, &header) {
            at(&mark, std::fs::write(&mark, id))?;
            continue;
        }
        let event = format!("kept-count {task}");
        if put_off(t, &event) {
            continue;
        }
        let section = t.common.join(log::DIR).join("kept-count.md");
        at(
            &section,
            std::fs::write(&section, text(&header, &line, what)),
        )?;
        let section = section.display().to_string();
        let filing = Filing {
            args: ["task-add", "--form", "file", "--section", &section]
                .map(str::to_owned)
                .to_vec(),
            env: kept_count(task, what),
            into: None,
        };
        return match filing.filed_once(t.common) {
            Ok(id) => at(&mark, std::fs::write(&mark, id)),
            Err(why) => unfiled(
                t,
                &event,
                &format!("the task for the count of {task}'s speed-up"),
                (&why, &filing),
            ),
        };
    }
    Ok(())
}

// Each result counted for the repository of `common` with no task filed: its folder and its line, in the order of the folders' names.
fn owed(common: &Path) -> Vec<(PathBuf, String)> {
    let kept = kept_build::tools().and_then(|t| std::fs::read_dir(t.join("counts")).ok());
    let folders = kept.into_iter().flatten().flatten().map(|e| e.path());
    let own = common.canonicalize().ok();
    let mut all: Vec<(PathBuf, String)> = folders
        .filter(|f| !f.join(FILED).exists())
        .filter_map(|f| {
            let line = std::fs::read_to_string(f.join("result")).ok()?;
            let clone = std::fs::read_to_string(f.join("clone")).ok()?;
            (common_dir(Path::new(clone.trim())) == own).then(|| (f, line.trim().to_owned()))
        })
        .collect();
    all.sort();
    all
}

// The task a result's line is of, and what it owes; none for a gain.
fn read(line: &str) -> Option<(&str, Counted)> {
    let (task, said) = line.split_once(' ')?;
    if said.starts_with("NO GAIN") {
        return Some((task, Counted::NoGain));
    }
    said.starts_with("UNREAD")
        .then_some((task, Counted::Unread))
}

fn text(header: &str, line: &str, what: Counted) -> String {
    let (why, steps) = match what {
        Counted::NoGain => (
            "a landed speed-up that saved less than it was to",
            "1. Find the change: `git log --grep` with the task's id, and its `kept-count` file, which says what was counted and the least it was to save.\n\
2. Was the right thing counted? Instructions alone are: a change that saves waits, disk, locks or work side by side should have landed no such file. \
Where its own count, on its task's page, shows such a gain, say so, keep the change and close this task.\n\
3. Else take its code out again, with the tests of that code alone, and keep what it mended beside the speed-up. Its decision's history says that it was taken out, and why.\n",
        ),
        Counted::Unread => (
            "a landed speed-up that could not be counted",
            "1. Mend what left it unread, as the line says: a function's name that is not whole, a command that fails or takes over half an hour, a program the change is not in.\n\
2. Count it by hand, compiling no copy of the tools: `make callgrind` with REF= the build before the change, then the one that holds it, while `develop`'s \
refresh still keeps both. It runs `karo-gate` alone: for `karo-guard`, `karo-rust` or a build kept no more, count the changed part, old beside new, in its \
crate's tests (a debug build: say so).\n\
3. Where it saved less than its `kept-count` file's `least`, take its code out again. Say the figure in its decision's history.\n",
        ),
    };
    format!("---\n{header}\n---\n\n### {{T}} ({why})\n\nThe count, as `make kept-counts` prints it:\n\n    {line}\n\n{steps}")
}
