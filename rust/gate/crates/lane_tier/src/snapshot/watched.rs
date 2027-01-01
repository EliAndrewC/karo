// WHAT THE COORDINATOR'S WATCHDOG FOUND THAT ONLY HAS TO BE FILED IS FILED HERE, so that no wake asks the session for it: a slow hook, or a
// tool built though its task had not changed it. Each waits in the lane's directory (`karo_lane_facts::watch_filing`) until the next batch's run,
// and is then put as a note into the open task that holds it, or filed as a standalone task by the program behind `make task-add`. The open
// task is the one whose header this wrote, or for a hook an open speed task whose title names its slow step, as one filed by hand does. A
// filing that fails is said once a day and tried again beside the first batch an hour on; the others go on. One that a task has since been
// filed for by hand, and closed before that try, is filed no more: a closed task of its header, filed since the finding was first kept,
// settles it, with a `watch-settled` line in the lane's log. An older closed task settles nothing: the finding is a new one.
//
// A note that would take its task's file past the bar is filed as a task of its own with the same mark, and later ones go into the newest
// of that mark. A finding that a task of its mark already holds, word for word or by the commit it opens with, is not filed again: a
// filing said to have failed, or one made by hand in other words, leaves the finding waiting here.
//
// A task whose filing says so (`listed`) goes on the GM's list and is named once in the next answer to them; its failed filing writes no `owed` line,
// which would wake the session, and is named in that answer too, once a day. A failed note into a task named by its id writes none either and is told to nobody: it is
// tried again, and its figure stands in the look's own row.
// PROCESS: COORDINATOR_KEPT_AWAKE.filing_wakes_nobody
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked

use karo_gate_land_base::branches::STAGING;
use karo_lane::pool_hold::designated;
use karo_lane_facts::shown;
use karo_lane_facts::watch_filing::{self, Filing as Found};
use karo_records::features::lookup::{home, Kind};
use karo_records::features::task_view::FOLDED;
use karo_text::layout::Layout;
use karo_text::names::STANDALONE;

use serde_json::json;
use std::path::Path;

use super::again::{fits, id_of, open_with, task_on_staging, with_header, Filing};
use super::beside::Files;
use super::look::{put_off, unfiled, unfiled_quietly};
use crate::git::git;
use crate::tier::{at, line};

// The lane log's event for a finding that a task filed by hand, and since closed, has settled.
const SETTLED: &str = "watch-settled";

// Why such a task is on the GM's list.
const LISTED: &str = "the look at finished tasks found its figure past the limit";

// Files each that waits.
//
// # Errors
// A file or a line of the log that could not be written.
pub(super) fn filed(t: &Files) -> Result<(), String> {
    let tree = Layout::from_common(t.common).coordinator();
    for found in watch_filing::waiting(t.common) {
        if put_off(t, &found.key) {
            continue;
        }
        let open = if found.into.is_empty() {
            open_with(&tree, &found.header()).or_else(|| named(&tree, &found.hook))
        } else if is_open(&tree, &found.into) {
            Some(found.into.clone())
        } else {
            found.done(t.common);
            continue;
        };
        if let Some(id) = holder(&tree, &found, open.as_deref()) {
            if found.listed {
                listed(t.common, &id, None)?;
            }
            found.done(t.common);
            continue;
        }
        // one named by its id goes into no other
        let open = open.filter(|id| !found.into.is_empty() || fits(&tree, id, &found.note));
        // a note that finds the task by its mark meets one the GM was told of
        let fresh = open.is_none() || !found.into.is_empty();
        let filing = match open {
            Some(id) => noted(&found, id),
            None => {
                let kept = found.first_kept(t.common);
                if let Some(id) = kept.and_then(|k| closed_since(&tree, &found.header(), k)) {
                    let row = json!({"key": found.key, "task": id, "at": t.now});
                    line(t.common, SETTLED, &row)?;
                    found.done(t.common);
                    continue;
                }
                own(t.common, &found)?
            }
        };
        match filing.filed_once(t.common) {
            Ok(id) => {
                if found.listed {
                    listed(t.common, &id, fresh.then_some(&*found.title))?;
                }
                found.done(t.common);
            }
            Err(why) if found.listed || !found.into.is_empty() => {
                if unfiled_quietly(t, &found.key)? && found.listed {
                    let said = format!("- a task could not be filed ({why}): {}", found.title);
                    shown::to_tell(t.common, &said);
                }
            }
            Err(why) => unfiled(t, &found.key, &found.title, (&why, &filing))?,
        }
    }
    Ok(())
}

// The task `id` on the GM's list, where one stands, and named in the next answer to them where `title` says what it is.
pub(super) fn listed(common: &Path, id: &str, title: Option<&str>) -> Result<(), String> {
    let name = format!("{STANDALONE} {id}");
    designated::filed(common, &name, &[], Some(LISTED))?;
    if let Some(title) = title {
        shown::to_tell(
            common,
            &format!("- {id} goes first and is on their list: {title}"),
        );
    }
    Ok(())
}

// Whether the standalone task `id` stands open on `staging`.
fn is_open(tree: &Path, id: &str) -> bool {
    task_on_staging(tree, id).is_some()
}

// The open task, of `open` and those of `found`'s mark, that holds its finding already: as a note, or as the text of a task of its own.
fn holder(tree: &Path, found: &Found, open: Option<&str>) -> Option<String> {
    if found.note.is_empty() {
        return None;
    }
    let late = format!("{} [late:", found.note);
    let own = format!("{}.", found.note);
    let commit = commit_of(&found.note);
    let holds = |line: &str| {
        // a note's line, past its opening and a mark such as `[kind: ...]`, or a line of a task's own text
        let said = line.strip_prefix(FOLDED).unwrap_or(line);
        let marked = said.strip_prefix('[').and_then(|l| l.split_once("] "));
        let said = marked.map_or(said, |(_, said)| said);
        said == found.note
            || said == own
            || said.starts_with(&late)
            || commit.is_some_and(|c| commit_of(said) == Some(c))
    };
    let dir = home(Kind::Standalone);
    let mut ids = with_header(tree, *STAGING, &dir, &found.header());
    ids.extend(open.map(str::to_owned));
    ids.into_iter()
        .find(|id| task_on_staging(tree, id).is_some_and(|text| text.lines().any(holds)))
}

// A closed standalone task on `staging` whose header holds the line `header`, filed at `since` or later, in seconds since 1970: by the
// commit that first added its file among the open ones.
fn closed_since(tree: &Path, header: &str, since: u64) -> Option<String> {
    let open = home(Kind::Standalone);
    let closed = open.replacen("/open/", "/closed/", 1);
    let filed = |id: &str| {
        let path = format!("{open}/{id}.md");
        let log = [
            "log",
            "--diff-filter=A",
            "--format=%ct",
            *STAGING,
            "--",
            &path,
        ];
        let added = git(tree, &log).unwrap_or_default();
        added.lines().filter_map(|l| l.parse::<u64>().ok()).min()
    };
    let mut all = with_header(tree, *STAGING, &closed, header).into_iter();
    all.find(|id| filed(id).is_some_and(|at| at >= since))
}

// The commit `words` open with, by which the note of a change is told from every other: ten hex digits or more.
fn commit_of(words: &str) -> Option<&str> {
    let first = words.split(' ').next()?;
    (first.len() >= 10 && first.bytes().all(|b| b.is_ascii_hexdigit())).then_some(first)
}

// The filing of `found` as a note in the open task `id`.
fn noted(found: &Found, id: String) -> Filing {
    Filing {
        args: vec!["task-add".to_owned()],
        env: vec![
            ("TASK_PRIORITY", found.place().to_owned()),
            ("TASK_TITLE", found.note.clone()),
            ("TASK_FOLD_INTO", id.clone()),
        ],
        into: Some(id),
    }
}

// The filing of `found` as a task of its own.
fn own(common: &Path, found: &Found) -> Result<Filing, String> {
    let section = found.section(common);
    at(&section, std::fs::write(&section, found.text()))?;
    let section = section.display().to_string();
    Ok(Filing {
        args: ["task-add", "--form", "file", "--section", &section]
            .map(str::to_owned)
            .to_vec(),
        env: found.answers(),
        into: None,
    })
}

// The open standalone task on `staging` of a `speed` kind whose title or description names the hook's step `hook`; none for no hook.
fn named(tree: &Path, hook: &str) -> Option<String> {
    if hook.is_empty() {
        return None;
    }
    let dir = home(Kind::Standalone);
    let found = git(tree, &["grep", "-F", "-e", hook, *STAGING, "--", &dir])?;
    let open = format!("{STAGING}:", STAGING = *STAGING);
    let speed = |path: &str| {
        let text = git(tree, &["show", &format!("{open}{path}")]).unwrap_or_default();
        let mut head = text.lines().skip(1).take_while(|l| *l != "---");
        head.any(|l| l.starts_with("kind: speed/"))
    };
    // `<branch>:<path>:<line>`
    let titles = found.lines().filter_map(|l| {
        let (path, line) = l.strip_prefix(&open)?.split_once(':')?;
        let said = ["title: ", "description: "].iter();
        let said = said.filter_map(|key| line.strip_prefix(key)).next();
        said.map(|words| (path, words))
    });
    let mut paths = titles.filter(|(_, title)| names(title, hook));
    paths
        .find(|(p, _)| speed(p))
        .map(|(p, _)| id_of(p).to_owned())
}

// Whether `title` names `hook` as a whole word: `a-hooks` is no part of `data-hooks`, and a part's own name, `a-hooks/part`, names its hook.
fn names(title: &str, hook: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    title.match_indices(hook).any(|(i, _)| {
        let (before, after) = (&title[..i], &title[i + hook.len()..]);
        !before.ends_with(word) && !after.starts_with(word)
    })
}
