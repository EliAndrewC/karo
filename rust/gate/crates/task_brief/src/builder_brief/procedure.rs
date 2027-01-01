// THE TASK'S PROCEDURE IN ITS BRIEF: a task line's `[procedure: <name>]` names `docs/process/procedures/<name>.md`, whose three
// parts - its opening check, its working checklist and its close-out - the brief carries. Where the opening check's `replaces: plan
// review` line says so, they stand in place of the default's opening steps (the plan section, `make decide` and the plan review); a
// procedure without that line keeps the plan review. A listed kind with no file yet runs the default.
//
// A brief whose tag or file cannot be read is refused before the tree is taken, so before any edit, with no escape.
//
// The block carries the parts by name, their counts and the file, not their text: the block stays under the 2,000 characters
// `agent-prefix-hooks` refuses a repeat of, and a second brief of one procedure would repeat the whole file.
//
// THE ONE READER: the tag and the file are read by `karo_records::procedure`, as `make task-add` and `make quick` read them, so a
// tag not written as a name, a name with neither a file nor a place among its listed kinds, and a file `make quick` refuses are
// refused here too. The file is read at the tree's base (`staging`'s where the repository has it), so by [`procedure::parse`] over that text rather
// than [`procedure::find`], which reads the clone's own.

use std::fmt::Write as _;
use std::path::Path;

use karo_records::procedure;

use super::STAGING;

// A task's procedure as its brief carries it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Procedure {
    pub(super) name: String,
    // Its opening check names the close-out that replaces the plan review.
    pub(super) replaces: bool,
    // The top-level items of each part, in [`procedure::PARTS`]' order.
    counts: [usize; 3],
}

impl Procedure {
    // The file's path under the tree's base.
    fn path(&self) -> String {
        format!("{}/{}.md", procedure::DIR, self.name)
    }

    // The block's line carrying the procedure.
    #[must_use]
    pub fn line(&self) -> String {
        let [open, work, close] = self.counts;
        if self.replaces {
            format!("PROCEDURE {} ({}, read it whole first; it replaces the plan review): its Opening check ({}) is your first step; its Working checklist ({}, each with its pitfall) is your SHAPE; its Close-out ({}) is the session's, after your hand-in.\n", self.name, self.path(), counted(open, "item"), counted(work, "step"), counted(close, "step"))
        } else {
            format!("PROCEDURE {} ({}, read it whole first): it keeps the plan review as its opening check; its Working checklist ({}) is yours; its Close-out ({}) is the session's.\n", self.name, self.path(), counted(work, "step"), counted(close, "step"))
        }
    }

    // The STOP POINT of a procedure replacing the plan review: no plan section, `make decide` or plan review asked.
    pub(super) fn stop(&self) -> String {
        format!("STOP POINT (fix, procedure {}): its Working checklist, then hand in; the close-out is the session's - no plan section, `make decide`, plan review or claims step.", self.name)
    }
}

// The text of `rel` at the tree's base: `staging`'s where `staged`, else the clone's own file.
fn text_at(clone: &Path, staged: bool, rel: &str) -> Option<String> {
    if !staged {
        return std::fs::read_to_string(clone.join(rel)).ok();
    }
    let out = crate::git_out(
        clone,
        &["show", &format!("{STAGING}:{rel}", STAGING = *STAGING)],
    )
    .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

// Procedure `name`, its file `text` (at `path`) read by [`procedure::parse`], the reader `make quick` checks every file by; the
// refusal where that reader refuses it.
fn parts(name: &str, path: &str, text: &str) -> Result<Procedure, String> {
    let read = procedure::parse(name, text)
        .map_err(|why| format!("builder-brief: refused - {path}: {why}\n"))?;
    Ok(Procedure {
        name: name.to_owned(),
        replaces: read.replaces == procedure::Replaces::PlanReview,
        counts: read
            .parts
            .map(|part| part.lines().filter(|l| l.starts_with("- ")).count()),
    })
}

// What a brief asks of its procedure: the clone, its tree's base, the feature and the tasks with their lines.
pub struct Of<'a> {
    pub(super) clone: &'a Path,
    pub(super) staged: bool,
    pub(super) key: &'a str,
    pub(super) kind: &'a str,
    pub(super) task: &'a str,
}

// The procedure the brief's tasks run, and the notes it says on stderr; none for the default. The refusal,
// before any tree is taken, where the bundle mixes procedures, a replacing one is briefed as another kind than a fix, or its file
// lacks a part.
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
// PROCESS: PROCEDURE_BY_TASK_KIND.one_procedure_a_brief
// PROCESS: PROCEDURE_BY_TASK_KIND.opening_check_first
pub fn of(
    o: &Of,
    lines: &[(&String, String)],
    notes: &mut String,
) -> Result<Option<Procedure>, String> {
    let mut tags: Vec<(&str, Option<String>)> = Vec::new();
    for (t, l) in lines {
        let name = procedure::of(l)
            .transpose()
            .map_err(|why| refiled(o, t, &why))?;
        tags.push((t.as_str(), name));
    }
    let Some(name) = tags.first().and_then(|(_, n)| n.as_deref()) else {
        if tags.iter().any(|(_, n)| n.is_some()) {
            return Err(mixed(o, &tags));
        }
        return Ok(None);
    };
    if tags.iter().any(|(_, n)| n.as_deref() != Some(name)) {
        return Err(mixed(o, &tags));
    }
    let path = format!("{}/{name}.md", procedure::DIR);
    let Some(text) = text_at(o.clone, o.staged, &path) else {
        // `procedure::find`'s rule, read at the tree's base: a listed kind with no file runs the default, any other name is refused
        if !procedure::LISTED.contains(&name) {
            let why = format!("`{name}` has no procedure file ({path}) and is none of the kinds that run the default until theirs is written ({})", procedure::LISTED.join(", "));
            return Err(refiled(o, tags[0].0, &why));
        }
        let _ = writeln!(
            notes,
            "builder-brief: {} {}'s [procedure: {name}] has no {path}: it runs the default",
            o.key, o.task
        );
        return Ok(None);
    };
    let p = parts(name, &path, &text)?;
    if p.replaces && o.kind != "fix" {
        return Err(format!("builder-brief: refused - {} {} runs procedure {name}, which replaces the plan review: brief it KIND=fix\n  make builder-brief T={} F={} KIND=fix\n", o.key, o.task, o.task, o.key));
    }
    Ok(Some(p))
}

// The refusal of a bundle whose tasks run different procedures.
fn mixed(o: &Of, tags: &[(&str, Option<String>)]) -> String {
    let each: Vec<String> = tags
        .iter()
        .map(|(t, n)| format!("{t} {}", n.as_deref().unwrap_or("the default")))
        .collect();
    format!(
        "builder-brief: refused - {} {} mixes procedures ({}): a bundle runs one; brief each alone\n",
        o.key,
        o.task,
        each.join(", ")
    )
}

// The refusal of task `task`'s tag, `why` the shared reader's: the task is re-filed, its tag naming a procedure or gone.
fn refiled(o: &Of, task: &str, why: &str) -> String {
    format!("builder-brief: refused - {} {task}'s procedure tag: {why}: re-file it naming a procedure, or without the tag to run the default\n", o.key)
}

// `count` of `word`, its plural an `s` past one.
fn counted(count: usize, word: &str) -> String {
    if count == 1 {
        format!("1 {word}")
    } else {
        format!("{count} {word}s")
    }
}

// A BATCH'S FIX-UP OF TAGGED TASKS: one line a procedure with a file that any of the batch's `tasks` (`<feature>:<task>` or this
// feature's bare id, their lines read at the tree's base) runs - `PROCEDURE <name>: <tasks>.` - so its builder fixes those tasks'
// reds by the file's checklist; none where no task runs one. What the line asks is said once in `fixup.md`, since
// the fix-up's block is near its 2,000 characters. No opening check runs: a fix-up mends the batch's reds in the files its tasks
// already changed, so it declares no scope of its own, and refusing it would stall the batch the lane owes; the procedures'
// close-outs stay the session's. Its block already asks none of the steps a procedure replaces.
// PROCESS: PROCEDURE_BY_TASK_KIND.opening_check_first
pub(super) fn fixup_line(clone: &Path, staged: bool, key: &str, tasks: &[String]) -> String {
    let mut runs: Vec<(String, Vec<String>)> = Vec::new();
    for t in tasks {
        let (f, id) = karo_text::names::own(key, t.as_str());
        let Ok((_, text)) = super::spec_of(clone, f, false, staged) else {
            continue;
        };
        let line = super::task_line(&text, id).unwrap_or_default();
        let Some(Ok(name)) = procedure::of(&line) else {
            continue;
        };
        if text_at(clone, staged, &format!("{}/{name}.md", procedure::DIR)).is_none() {
            continue;
        }
        match runs.iter_mut().find(|(n, _)| *n == name) {
            Some((_, ts)) => ts.push(t.clone()),
            None => runs.push((name, vec![t.clone()])),
        }
    }
    runs.iter().fold(String::new(), |mut out, (name, ts)| {
        let _ = writeln!(out, "PROCEDURE {name}: {}.", ts.join(","));
        out
    })
}
