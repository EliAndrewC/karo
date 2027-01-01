// THE CRATE A TASK'S TEXT NAMES, WHERE `staging` HAS CHANGED IT AND `develop` HAS NOT: what the task's builder hands in there meets the work
// that `staging` holds, a conflict that a start at `staging`'s tip spares. A name is read as a word of the text, so that the crate `plan` is
// named by "the plan" too: a folder's path alone would spare a little over half of the conflicts that a word does (S3664,
// docs/process/WORK_COMPARED_WITH_DEVELOP/measurements/2027-01-01/standalone-s3664-named-crate/results.md).
// PROCESS: WORK_COMPARED_WITH_DEVELOP.staging_start

use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::sync::Arc;

use karo_records::features::lookup::{self, At};
use karo_records::features::task_file::TaskFile;
use karo_records::features::task_view;
use karo_text::names::STANDALONE;

use super::super::facts::git_ok;
use super::super::lasting::{self, Lasting};
use super::super::light::Lights;
use super::super::memo;
use super::{DEVELOP, STAGING};

// How the part of a task's file opens that its questions stand in, whose words are the lists' own.
const QUESTIONS: &str = "Approach (checklist part A)";

// The first of `tasks` (feature `key`) whose text names a crate that `staging` is ahead in, and that crate; none for a light builder's
// tasks, whose tree compiles nothing and whose hand-ins seldom meet such work.
pub(super) fn first(clone: &Path, key: &str, tasks: &[String]) -> Option<(String, String)> {
    let ahead = ahead(clone);
    if ahead.is_empty() {
        return None;
    }
    let found = tasks.iter().find_map(|t| {
        let (f, id) = karo_text::names::own(key, t);
        let named = of_task(clone, f, id, |said| named(&ahead, said))??;
        Some((t.clone(), named))
    })?;
    let light = Lights::new(clone, &super::super::common_of(clone)).takes(key, tasks);
    (!light).then_some(found)
}

// The first of the crates `ahead` that the task `t` names as a word of what it says of itself: its title, description, `touches` and text, no
// name of a header's field among them (`questions` is a crate's too), and none of its questions.
fn named(ahead: &BTreeSet<String>, t: &TaskFile) -> Option<String> {
    let own = t.text.split(QUESTIONS).next().unwrap_or_default();
    let said = format!("{} {} {own}", t.words(), t.touches.join(" "));
    let words: HashSet<&str> = said
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .collect();
    ahead.iter().find(|c| words.contains(c.as_str())).cloned()
}

// What `read` gives of the file of task `id` of feature `key`, as `staging` holds it; none where it has no file that can be read.
fn of_task<T>(clone: &Path, key: &str, id: &str, read: impl Fn(&TaskFile) -> T) -> Option<T> {
    if key == STANDALONE {
        let file = task_view::standalone_own(clone, *STAGING, id)?;
        return file.task.as_ref().ok().map(read);
    }
    let files = memo::kept("staging's task files", &clone.join(key), || {
        let home = lookup::feature(At::Rev(clone, *STAGING), key).ok();
        let files = home.map(|h| task_view::of_named(clone, *STAGING, &h.name));
        Arc::new(files.unwrap_or_default())
    });
    let file = task_view::holding(&files, id)?;
    file.task.as_ref().ok().map(read)
}

// The names of the crates `staging` is ahead in, read once a ranking, and in the lane's runner once while neither branch moves.
fn ahead(clone: &Path) -> Arc<BTreeSet<String>> {
    static AHEAD: Lasting<Arc<BTreeSet<String>>> = Lasting::new();
    let id = |r: &str| karo_os::ref_tips::id(clone, r);
    let tips = || Some(format!("{} {}", id(*STAGING)?, id(*DEVELOP)?));
    let read = || {
        // three dots: what `staging` changed, and nothing that `develop` alone did
        let range = format!(
            "{DEVELOP}...{STAGING}",
            STAGING = *STAGING,
            DEVELOP = *DEVELOP
        );
        let files = git_ok(clone, &["diff", "--name-only", &range]).unwrap_or_default();
        Arc::new(
            files
                .lines()
                .filter_map(crate_of)
                .map(str::to_owned)
                .collect(),
        )
    };
    memo::kept("crates staging is ahead in", clone, || {
        AHEAD.get((clone, lasting::held()), tips, read)
    })
}

// The name of the crate that the file `path` is part of: the folder over its `src`, `tests` or manifest. None for any other file, and for a
// workspace's own folder (`rust/guard/src`), whose name stands in the path of every crate under it.
fn crate_of(path: &str) -> Option<&str> {
    let inside = path.strip_prefix("rust/")?;
    let at = ["/src/", "/tests/"].iter().filter_map(|d| inside.find(d));
    let dir = match at.min() {
        Some(n) => &inside[..n],
        None => inside.strip_suffix("/Cargo.toml")?,
    };
    dir.rsplit_once('/').map(|(_, name)| name)
}

#[cfg(test)]
mod tests;
