// THE KIND OF CHANGE A TASK MAKES. How many follow-ups a landed change leaves behind says little until it is read by the kind
// of change it was. So `make task-add KIND=<kind>/<domain>` writes `[kind: <kind>/<domain>]` on the filed line, after its
// leading tags, and `make pre-review-figures` counts the follow-ups of each landed change under the kind of its own tasks,
// beside the overall figure.
//
// THE KINDS are few on purpose, each with the follow-ups a landed change of it is expected to leave ([`KINDS`]): a change to a
// rule many parts rely on is expected to leave work behind, a local fix next to none. THE DOMAINS split the tooling (the lane,
// builders, guards, reviews) from the map engine (the settlements, buildings, research and their pages), whose rates are read
// apart.
//
// A FOLLOW-UP COUNTS UNDER ITS PARENT: a box a change's own diff adds (filed by its builder), and a finding on it
// that was carried as a task, are counted under the kind of the change that caused them, never their own. The follow-up's own
// tag counts its own follow-ups when it lands in turn.
//
// The tag's reading and writing, the kinds and their follow limits live in the shared crate ([`karo_os::change_kind`]), since
// the pool's policy reads them there and the shared crate cannot build on this one. They are re-exported here beside the
// reader of the tasks files ([`lines`]).

use std::collections::BTreeMap;
use std::path::Path;

pub use karo_os::change_kind::{follow, of, parse, tagged, Kind, Tag, DOMAINS, FORM, KINDS, OPEN};
use karo_records::features::tasks::id_key;

// Every task of feature `feature` under `root` as a line - each task's file, and the ones ticked while a task was a line, in its `tasks.md`,
// `tasks-done.md` and the archive's `tasks-done/` parts - by its id's key (`T07` read as `T7`), a task on two lines read by the one
// carrying a tag.
// PROCESS: BUILDER_PRE_REVIEW.follow_ups_by_kind
#[must_use]
pub fn lines(root: &Path, feature: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    // wherever the feature's directory stands
    for d in crate::spec_dir::matching(root, feature) {
        let mut files = vec![d.join("tasks-done.md")];
        files.extend(
            std::fs::read_dir(d.join("archive/tasks-done"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path()),
        );
        // and its tasks' own files
        let own = karo_records::features::task_view::of_dir(&d);
        let own = [true, false].map(|open| karo_records::features::task_view::lines(&own, open));
        let list = std::fs::read_to_string(d.join("tasks.md")).unwrap_or_default();
        let list = karo_records::features::tasks::listed_in(&list);
        let lists = files.iter().filter_map(|f| std::fs::read_to_string(f).ok());
        for text in std::iter::once(list).chain(lists).chain(own) {
            for line in text.lines() {
                let Some(rest) = line.strip_prefix("- [").and_then(|r| r.get(3..)) else {
                    continue;
                };
                if let Some(id) = rest.split(' ').next().filter(|w| w.starts_with(['T', 'S'])) {
                    // a task on two lines (an archive's parts overlapping) read by the one that carries a tag
                    let kept = out.entry(id_key(id)).or_insert_with(|| line.to_owned());
                    if of(kept).is_none() {
                        line.clone_into(kept);
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
