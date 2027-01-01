// A task's file written in a form that the tools at work do not read, asked where a commit reaches `staging`: by the hand-in before it
// commits and by `make file-staged` before it moves the branch. Both run on the build of `develop`'s tools, as the lane's runner does,
// so what this build reads wrongly the runner reads wrongly too, from the minute `staging` moves: S3730 put quotes round the header
// values before its reader was on `develop`, and the runner started S3452 30 days before the time its `(waits: ...)` clause names,
// and S3591 in spite of its hold, which ends once the task reads otherwise. The code that reads a form therefore lands before any file
// is written in it.

use std::path::Path;

use karo_records::features::lookup::{is_task_id, waited_on};
use karo_records::features::task_file::{self, split, KNOWN};
use karo_records::features::waits;

use super::branches::short;
use super::unfinished::git;

// The files a refusal names; a change of form rewrites hundreds.
// PROCESS: NONE
const NAMED: usize = 3;

// What to do about a file named by [`introduced`].
const FIX: &str = "where your work changes how task files are written, hand in the code that reads the new form first, with no task file rewritten, and file the rewrite as a task of its own that waits on yours (make task-add WAITS=) and is handed in once develop holds yours; else mend the file as its line says";

// Each open task file that `to` adds or changes against `from` and this build reads wrongly, with why; none where there is none.
//
// # Errors
//
// A diff git cannot make (a commit missing).
// PROCESS: `POOL_TREES_KEPT_BUSY.unread_wait_refused`
pub fn introduced(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let (rc, out) = git(
        tree,
        &["diff", "--name-only", from, to, "--", "specs/open/"],
    )?;
    if rc != 0 {
        let (from, to) = (short(from), short(to));
        return Err(format!("git diff {from} {to} failed: {}", out.trim()));
    }
    // a file one of the two lacks reads as empty
    let text = |rev: &str, path: &str| -> Result<String, String> {
        let (rc, text) = git(tree, &["show", &format!("{rev}:{path}")])?;
        Ok(if rc == 0 { text } else { String::new() })
    };
    let mut found = Vec::new();
    for path in out.lines().filter(|p| !p.contains("/closed/")) {
        let name = path.rsplit('/').next().unwrap_or_default();
        if !name.strip_suffix(".md").is_some_and(is_task_id) {
            continue;
        }
        let new = text(to, path)?;
        if !new.is_empty() {
            let why = misread(name, &text(from, path)?, &new);
            found.extend(why.map(|w| format!("{name}: {w}")));
        }
    }
    Ok(found)
}

// The refusal of the files `found` ([`introduced`]), none of none: the first [`NAMED`], how many more, and what to do.
#[must_use]
pub fn refusal(found: &[String]) -> Option<String> {
    let first = found.first()?;
    let named = found.iter().take(NAMED).skip(1);
    let named = named.fold(first.clone(), |said, f| format!("{said}; {f}"));
    let more = match found.len().saturating_sub(NAMED) {
        0 => String::new(),
        n => format!("; and {n} more"),
    };
    Some(format!(
        "the tools at work, the lane's runner among them, would read a task's file wrongly - {named}{more}: {FIX}"
    ))
}

// Why this build reads the task file `name` wrongly as `new`, where it did not as `old`, "" for a file that is new; none where it reads.
fn misread(name: &str, old: &str, new: &str) -> Option<String> {
    if let Err(faults) = task_file::read(name, new) {
        // a new file that is malformed is spec-lint's to tell
        return task_file::read(name, old)
            .is_ok()
            .then(|| faults.join("; "));
    }
    let (fields, _) = split(new).ok()?;
    let before = split(old).map(|(f, _)| f).unwrap_or_default();
    let lost = lost(&before, old, new, &fields);
    fields.iter().find_map(|(key, value)| {
        let was = before.iter().find(|(k, _)| k == key).map(|(_, v)| *v);
        let fault = match was {
            Some(was) => wrapped(was, value).then_some("its old value in marks it did not have"),
            None if hides_a_wait(value) => Some("a (waits: ...) clause inside marks, so no wait"),
            None => {
                let moved = !KNOWN.contains(key) && lost.iter().any(|w| names(value, w));
                moved.then_some("a field of no wait, and the wait it names was read before")
            }
        };
        fault.map(|f| format!("its `{key}` reads as {f}"))
    })
}

// Whether `value` holds `word` whole: S2 is not in S23.
fn names(value: &str, word: &str) -> bool {
    value.match_indices(word).any(|(at, _)| {
        let beside = [
            value[..at].chars().next_back(),
            value[at + word.len()..].chars().next(),
        ];
        !beside.into_iter().flatten().any(char::is_alphanumeric)
    })
}

// What the task waited for as `old`, its header `before`, and does not as `new`, its header `fields`: each task its `waits-on` named, and the
// words of a title's or description's clause.
fn lost(before: &[(&str, &str)], old: &str, new: &str, fields: &[(&str, &str)]) -> Vec<String> {
    let all = |header: &[(&str, &str)], text: &str| {
        let clauses = header.iter().filter_map(|(_, v)| waits::when(v));
        clauses.chain(waited_on(text)).collect::<Vec<_>>()
    };
    let now = all(fields, new);
    let mut was = all(before, old);
    was.retain(|w| !now.contains(w));
    was
}

// Whether `value` is `was` with marks put round it: the same letters and digits, opening and ending on other marks.
fn wrapped(was: &str, value: &str) -> bool {
    let letters = |v: &str| {
        v.chars()
            .filter(|c| c.is_alphanumeric())
            .collect::<String>()
    };
    let mark = |new: Option<char>, old: Option<char>| {
        new != old && new.is_some_and(|c| !c.is_alphanumeric())
    };
    mark(value.chars().next(), was.chars().next())
        && mark(value.chars().last(), was.chars().last())
        && letters(was) == letters(value)
}

// Whether `value` holds a wait that reads once the mark at each of its ends is off, and does not as it stands.
fn hides_a_wait(value: &str) -> bool {
    let reads = |v: &str| waits::until(v).is_some() || waits::landing(v).is_some();
    let mut inside = value.chars();
    let ends = (inside.next(), inside.next_back());
    let marked = ends.0.is_some_and(|c| !c.is_alphanumeric()) && ends.0 == ends.1;
    marked && reads(inside.as_str()) && !reads(value)
}

#[cfg(test)]
mod tests;
