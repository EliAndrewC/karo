// WHAT KEEPS AN OVERHAUL IN ITS TRIALS, whatever its answers say. The feature's `shape.md` has one table with a line for each trial; its last
// line is the latest. The gate stays shut while that trial has no expected minutes or no minutes, while a cause that any line names is a task
// still open, while the GM's go is asked for and not written down, and while the [`READY`] line does not hold the session's judgment of that
// trial: a day, its name, that no big general fault is left, and its breakdown as a file of the tree. A later trial makes it stale.
//
// WHY: on 2026-12-31 the rollout of 538 was let go after a trial of 101 minutes, its causes known and open. A bar of twice the expected
// minutes stood here until the GM ruled on 2027-01-01 that no count and no time threshold ends the trials: a judgment does (538 T30).
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout

use std::path::Path;

use karo_records::features::lookup::{task, word, At, Word};
use karo_records::features::shape::rollout::{go_owed, GO_FORM};
use karo_records::features::shape::{Now, SHAPES};
use karo_records::features::waits::time;

use super::cells;

// What opens the line that holds the session's judgment, and how that line reads.
const READY: &str = "**Ready to roll out**:";
const READY_FORM: &str = "**Ready to roll out**: <YYYY-MM-DD>, after trial <n>: no big general fault is left that would also slow a validation's fix-up <and why>; evidence: <path of that trial's breakdown>";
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

// Whether the record `text` holds, on its [`READY`] line, a judgment of the trial `last` whose evidence is a file of the tree at `root`.
fn judged(root: &Path, text: &str, last: &str) -> Option<String> {
    let line = text.lines().find_map(|l| l.trim().strip_prefix(READY));
    let said = line.map_or("", str::trim);
    let wrong = |what: String| Some(format!("{what}: write `{READY_FORM}`"));
    if said.is_empty() {
        return wrong(format!(
            "no judgment ends the trials: the `{READY}` line is empty or missing"
        ));
    }
    let (day, rest) = said.split_once(", after trial ").unwrap_or_default();
    if time(&format!("{day}T00:00Z")).is_none() {
        return wrong(format!(
            "the `{READY}` line opens with no day and `after trial <n>`"
        ));
    }
    let (named, words) = rest.split_once(':').unwrap_or_default();
    if named.trim() != last {
        return wrong(format!(
            "the `{READY}` line does not judge the last trial, {last}"
        ));
    }
    let (judgment, evidence) = words.split_once("evidence:").unwrap_or((words, ""));
    let judgment = judgment.to_lowercase();
    if !["no big general fault", "fix-up"]
        .iter()
        .all(|w| judgment.contains(w))
    {
        return wrong(format!("the `{READY}` line does not say that no big general fault is left that would also slow a validation's fix-up"));
    }
    let path = Path::new(evidence.trim().trim_end_matches('.').trim_matches('`'));
    if path.is_absolute() || !root.join(path).is_file() {
        return wrong(format!(
            "the `{READY}` line names no evidence that is a file of the tree"
        ));
    }
    None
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
            _ => {}
        },
    }
    why.extend(trials.last().and_then(|t| judged(root, text, t.name)));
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
