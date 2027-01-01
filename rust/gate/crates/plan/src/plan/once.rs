// ONE READ OF EACH FILE A CALL: inside [`held`], a file read through this module is read from disk once and served from memory after, the
// review record parsed once; outside it every read goes to disk. A plan call's helpers each read the records afresh, and a long
// feature's archived plan is megabytes that every changed block's earlier-text check would read again.
//
// `plan delta`, `plan decide`, `plan section-sha` and a tick up to its first write (`tick::tick`, S2083) hold their reads: they write none of
// the files they read (the bundle goes under the bundles root, an escape to the guard log), so nothing served is stale. A caller that
// writes a record between its reads (record) holds nothing, and its reads through here are plain reads.
//
// The texts are `karo_base::held`'s: the gate's `make decide` and `make plan-delta` hold the spec lint and the plan's call together, so
// that the checks crate's lint and this crate read each file once between them.
//
// WHAT IS MADE OF THE FILES IS MADE ONCE TOO ([`made`]): a feature's task files listed and parsed, its joined texts, its review record, its
// task boxes. A standalone task is a file of its own, so with the files alone held each asker parsed over a thousand of them again.

use std::path::Path;
use std::rc::Rc;

pub use karo_base::held::held;
pub(super) use karo_base::held::made;
#[cfg(test)]
pub(super) use karo_base::held::{makes, reads};
use karo_records::features::task_file::Listed;
use serde_json::{json, Value};

type Sections = std::collections::BTreeMap<String, String>;

// [`held`] for a caller outside this crate that asks many questions of one tree before it writes to it, as a tick does: git's list of the
// tree's untracked and edited files is asked once too.
pub fn held_reads<T>(f: impl FnOnce() -> T) -> T {
    karo_base::untracked::held(|| held(f))
}

// The task files of `dir` (`task_view::of_dir`).
pub(super) fn files(dir: &Path) -> Rc<Vec<Listed>> {
    karo_records::features::task_view::once_of(dir)
}

// The text of `path`, or None where it cannot be read as text. A feature's `plan.md` is read WHOLE: where it is rolled over into `plan/`
// parts, its head, every part's sections and its tail, as it stood unsplit (`archive::plan_parts::full_with`), each file read through the
// hold - so every reader of the plan here reads a section wherever it stands. A writer of plan.md never writes back what it read here:
// it edits the file holding a section (`plan_parts::files`), as the archive does. A feature's `tasks.md` is read with a
// line for each open task's file (`task_view::added`).
pub(super) fn read(path: &Path) -> Option<String> {
    use karo_records::features::archive::plan_parts;
    use karo_records::features::{task_view, tasks};
    let own = match path.file_name().and_then(|n| n.to_str()) {
        Some(plan_parts::PLAN) => return whole_plan(path.parent()?).map(|p| p.as_ref().clone()),
        Some(tasks::OPEN) => path.parent(),
        _ => None,
    };
    match own {
        Some(dir) => made(tasks::OPEN, dir, || {
            let head = head_of(dir, tasks::OPEN)?;
            // a task that is a file of its own is read with them
            Some(task_view::added(tasks::OPEN, head, &files(dir)))
        })
        .as_ref()
        .clone(),
        _ => karo_base::held::read(path),
    }
}

// The text of `dir`'s own `name`, its plan or its list; None where it has neither that nor a task that is a file. The standalone tasks' home has
// no plan and no list, an open feature has no list and may have no plan: each of its tasks is a file, its line and its section read there.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read
fn head_of(dir: &Path, name: &str) -> Option<String> {
    let filed = || karo_records::features::lookup::is_home_dir(dir) || !files(dir).is_empty();
    karo_base::held::read(&dir.join(name)).or_else(|| filed().then(String::new))
}

// [`read`] of `dir`'s plan, shared and not copied: the one text that the crates beside this one read too (`plan_parts::full_shared`), and that
// its cuts are found by.
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
fn whole_plan(dir: &Path) -> Option<Rc<String>> {
    use karo_records::features::archive::plan_parts;
    head_of(dir, plan_parts::PLAN)?;
    let whole = plan_parts::full_shared(dir);
    super::sections::share(&whole);
    Some(whole)
}

// [`whole_plan`], or "".
pub(super) fn plan(dir: &Path) -> Rc<String> {
    whole_plan(dir).unwrap_or_default()
}

// The plan of the feature directory `dir` as its own files hold it, `head` the text of its plan.md: every part in its place, and nothing of a
// task that is a file of its own.
pub(super) fn own_plan(dir: &Path, head: &str) -> String {
    use karo_records::features::archive::plan_parts;
    plan_parts::SERIES.full_with(&|rel| {
        if rel == plan_parts::PLAN {
            Some(head.to_owned())
        } else {
            karo_base::held::read(&dir.join(rel))
        }
    })
}

// [`text`] of feature directory `dir`'s open tasks, read whole ([`read`]).
pub(super) fn tasks(dir: &Path) -> String {
    text(&dir.join(karo_records::features::tasks::OPEN))
}

// A feature directory's whole plan ([`plan`]), or None where it has no plan.md: its judges hold a feature for the plan stage it
// owes (`status::base`), which its tasks' own sections do not answer. The standalone tasks' home owes none.
pub(super) fn staged_plan(dir: &Path) -> Option<Rc<String>> {
    let path = dir.join(karo_records::features::archive::plan_parts::PLAN);
    if !karo_records::features::lookup::is_home_dir(dir) {
        karo_base::held::read(&path)?;
    }
    whole_plan(dir)
}

// The text of `path`, or "".
pub(super) fn text(path: &Path) -> String {
    read(path).unwrap_or_default()
}

// The sections of `dir`'s open plan by their tasks ([`task_sections`]), parsed once in a held call: the standalone tasks' plan is megabytes, and a
// `make decide` asked for one section of it at a dozen places (S2304).
pub(super) fn sections(dir: &Path) -> Rc<Sections> {
    let cut = made("plan sections", dir, || {
        super::sections::sections_once(&plan(dir))
    });
    Rc::clone(&cut)
}

// Every archived plan section of `dir` (`archive::plan_done`, its parts and flat file read through here). Shared and not copied: the standalone
// tasks' is some 12 MB, and an ask before a hand-in took five copies of it (S3604).
// PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question
pub(super) fn plan_done(dir: &Path) -> Rc<String> {
    use karo_records::features::{archive, task_view};
    let whole = made(archive::PLAN_DONE, dir, || {
        let done = archive::text(&|rel| read(&dir.join(rel)), archive::PLAN_DONE);
        task_view::with_sections(done, &files(dir), false)
    });
    super::sections::share(&whole);
    whole
}

// The archived tasks of `dir`, or "" (`tasks::done_text`, its parts and flat file read through here).
pub(super) fn tasks_done(dir: &Path) -> Rc<String> {
    use karo_records::features::{archive, task_view, tasks};
    made(tasks::DONE, dir, || {
        let done = if dir.join(archive::DIR).is_dir() {
            archive::text(&|rel| read(&dir.join(rel)), tasks::DONE)
        } else {
            text(&dir.join(tasks::DONE))
        };
        tasks::joined(&done, &task_view::lines(&files(dir), false))
    })
}

// `dir`'s review record as it is written, parsed; null where it is missing or no JSON. Another task's entry, or one on another text, stands in
// it as it is, where [`record`] gives the entries at this plan's digests.
pub(super) fn written_record(dir: &Path) -> Rc<Value> {
    match super::status::written(dir).as_ref() {
        Some(Ok(record)) => Rc::clone(record),
        _ => Rc::default(),
    }
}

// [`written_record`] with the fields `asked` alone, each whole or with the entry of one key (`status::written_of`): a caller names every field
// that what it hands the record to reads.
pub(super) fn written_of(dir: &Path, asked: &[(&str, Option<&str>)]) -> Rc<Value> {
    match super::status::written_of(dir, asked) {
        Some(Ok(record)) => record,
        _ => Rc::default(),
    }
}

// `dir`'s review record, written by this call, read again by the next that asks for it.
pub(super) fn record_moved(dir: &Path) {
    let path = karo_records::features::review_record::path(dir);
    karo_base::held::forget(&path, dir, &super::status::RECORD_MADE);
}

// `dir`'s review record, parsed (an empty object where it is missing or no JSON).
pub(super) fn record(dir: &Path) -> Rc<Value> {
    match super::status::reviewed(dir).as_ref() {
        Some(Ok(record)) => Rc::clone(record),
        _ => Rc::new(json!({})),
    }
}

#[cfg(test)]
mod tests;
