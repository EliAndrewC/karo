// WHAT KEEPS AN OVERHAUL IN ITS TRIALS, whatever its answers say. The feature's `shape.md` has one table with a line for each trial; its last
// line is the latest. The gate stays shut while that trial took more than [`TIMES`] its expected minutes, or has no expected minutes, while a
// cause that any line names is a task still open, and while the GM's go is asked for and not written down.
//
// WHY: on 2026-12-31 the rollout of 538 was let go after a trial of 101 minutes, its causes known and open. Question 7 of `overhaul.md` asks
// whether the trials get cheaper, and nothing refused on its answer.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout

use std::path::Path;

use karo_records::features::lookup::{task, word, At, Word};
use karo_records::features::shape::rollout::{go_owed, GO_FORM};
use karo_records::features::shape::{Now, SHAPES};

use super::cells;

// How many times its expected minutes a trial may take, the bar of `slow-run.md`.
// PROCESS: GUESS
const TIMES: f64 = 2.0;
// The columns the gate reads, by their names in the table's first line; the table may have others.
const EXPECTED: &str = "expected minutes";
const MINUTES: &str = "minutes";
const CAUSES: &str = "causes";

// A trial's line as the gate reads it.
struct Trial<'t> {
    name: &'t str,
    expected: Option<f64>,
    minutes: Option<f64>,
    causes: &'t str,
}

// A cell's figure above nothing: `101`, `~101`, `101 (83 of them waiting)`.
fn figure(cell: &str) -> Option<f64> {
    let first = cell.trim_start_matches('~').split_whitespace().next()?;
    first.parse().ok().filter(|n| *n > 0.0)
}

// The lines of the trials' table in `text`; none where it has no table with the three columns.
fn table(text: &str) -> Vec<Trial<'_>> {
    let mut lines = text.lines();
    let place = lines.find_map(|l| {
        let head = l.starts_with('|').then(|| cells(l))?;
        let of = |name: &str| head.iter().position(|c| c.eq_ignore_ascii_case(name));
        Some((of(EXPECTED)?, of(MINUTES)?, of(CAUSES)?))
    });
    let Some((expected, minutes, causes)) = place else {
        return Vec::new();
    };
    let rows = lines.skip(1).take_while(|l| l.starts_with('|')).map(cells);
    rows.map(|row| {
        let at = |i: usize| row.get(i).copied().unwrap_or_default();
        Trial {
            name: at(0),
            expected: figure(at(expected)),
            minutes: figure(at(minutes)),
            causes: at(causes),
        }
    })
    .collect()
}

// What is wrong with the causes `cell` names, a task of the feature numbered `number` by its own id or any whole: those still open, one
// that names no task of the tree at `root`, or words with no task at all; none where each is closed.
fn causes(root: &Path, number: &str, cell: &str) -> Option<String> {
    let ids: Vec<String> = cell
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '.')
        .map(|w| w.trim_matches('.'))
        .filter_map(|w| {
            let own = format!("F{number}.{w}");
            let named = |w: &str| matches!(word(w), Some(Word::Task { .. } | Word::Standalone(_)));
            let whole = [w.to_owned(), own];
            whole.into_iter().find(|w| named(w))
        })
        .collect();
    if ids.is_empty() {
        let none = ["", "-", "none"].contains(&cell.to_ascii_lowercase().as_str());
        return (!none).then(|| {
            format!("its causes, `{cell}`, name no task: file one for each, or say none")
        });
    }
    let open: Vec<String> = ids
        .into_iter()
        .filter_map(|id| match task(At::Tree(root), &id) {
            Ok(t) if !t.open => None,
            Ok(_) => Some(format!("{id} is open")),
            Err(why) => Some(why.to_string()),
        })
        .collect();
    (!open.is_empty()).then(|| format!("a known cause is not mended: {}", open.join(", ")))
}

// Why the trials of the feature numbered `number` do not end yet by its record `text`, "" where nothing keeps them or `now` is no
// overhaul's trials.
pub(super) fn unproven(root: &Path, number: &str, text: &str, now: Now) -> String {
    if now.shape != &SHAPES[0] || now.phase() != Some("trials") {
        return String::new();
    }
    let mut why = Vec::new();
    let trials = table(text);
    match trials.last() {
        None => why.push(format!("no trial is on record: a table with a line for each, the latest last, its columns among them `trial`, `{EXPECTED}`, `{MINUTES}` and `{CAUSES}` (task ids, or none)")),
        Some(t) => match (t.expected, t.minutes) {
            (None, _) => why.push(format!("the last trial, {}, has no {EXPECTED} (docs/process/question-lists/expected-times.md)", t.name)),
            (_, None) => why.push(format!("the last trial, {}, has no {MINUTES}", t.name)),
            (Some(e), Some(m)) if m > e * TIMES => why.push(format!("the last trial, {}, took {m} minutes, more than {TIMES} times the {e} expected: mend what made it slow, then run another", t.name)),
            _ => {}
        },
    }
    let of = |t: &Trial| {
        Some(format!(
            "trial {}: {}",
            t.name,
            causes(root, number, t.causes)?
        ))
    };
    why.extend(trials.iter().filter_map(of));
    if go_owed(text) {
        why.push(format!(
            "the GM's go is owed: show them the last trial, then write `{GO_FORM}`"
        ));
    }
    why.join("; ")
}

#[cfg(test)]
mod tests;
