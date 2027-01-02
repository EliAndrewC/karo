// The tasks a hand-in completed, read of its commit's message: what the lane lands as done.
//
// It stands here, and not in promotion's `lane_tier`, so that `lane_batch`, which asks it, compiles beside that crate and does
// not wait for it (S3789).

use std::path::Path;

use karo_queue::builder_queue::policy::{completes, on_main};

use crate::git::git;
use crate::log::HandIn;

// `h` with only the tasks its commit's message completes (`completes::ticked`), so that a task a message leaves
// open, as a measurement's `Leaves open:` does, is not ticked from the `done` line. Where `dir` cannot read the message, the
// `done` line's tasks stand.
//
// Two kinds of task count as completed as well. One is a task the message says was built inside it (`Built here: T<n>`, which
// `make builder-done ALSO=` writes), whatever its `Completes:` line names. The other is a task its `Leaves open: X -> Y` lines
// leave open only to rests that `dir`'s HEAD holds closed (`completes::closed_rests`, the reading that `make
// builder-next`'s owed list takes): left out here, it would stay open for good once its last rest was withdrawn.
#[must_use]
pub fn completed(dir: &Path, h: &HandIn) -> HandIn {
    let message = git(dir, &["show", "-s", "--format=%B", &h.commit]);
    told(h, message.as_deref(), &|key| open_ids(dir, key))
}

// [`completed`] of the commit's `message`, none where it cannot be read, and a feature's open tasks as `open_ids` tells them.
fn told(h: &HandIn, message: Option<&str>, open_ids: &dyn Fn(&str) -> Vec<String>) -> HandIn {
    let tasks = if let Some(message) = message {
        let kept = completes::ticked(&h.feature, &h.tasks, message);
        let inside = on_main::inside(&h.feature, message);
        let built = |t: &String| {
            let (f, id) = karo_text::names::own(&h.feature, t);
            inside.iter().any(|(g, u, _)| g == f && u == id)
        };
        // or left open only to rests the tree's HEAD holds closed (ticked, or withdrawn); a feature's open tasks are read only
        // when one is asked for
        let open =
            std::cell::RefCell::new(std::collections::BTreeMap::<String, Vec<String>>::new());
        let is_open = |(k, t): &(String, String)| {
            open.borrow_mut()
                .entry(k.clone())
                .or_insert_with(|| open_ids(k))
                .contains(t)
        };
        let rest_closed = |t: &String| {
            let (f, id) = karo_text::names::own(&h.feature, t);
            let own = (f.to_owned(), id.to_owned());
            completes::closed_rests(&h.feature, &own, message, &is_open).is_some()
        };
        h.tasks
            .iter()
            .filter(|t| kept.contains(t) || built(t) || rest_closed(t))
            .cloned()
            .collect()
    } else {
        h.tasks.clone()
    };
    HandIn { tasks, ..h.clone() }
}

// The open task ids of feature `key` as `dir`'s HEAD holds them: none where its directory is missing.
fn open_ids(dir: &Path, key: &str) -> Vec<String> {
    karo_records::features::tasks::all_text_at(dir, "HEAD", key)
        .lines()
        .filter(|l| l.starts_with("- [ ] "))
        .filter_map(karo_records::features::tasks::line_id)
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
