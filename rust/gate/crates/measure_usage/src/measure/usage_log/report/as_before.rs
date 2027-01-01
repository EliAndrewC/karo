// THE TOKENS OF THE STRETCH'S FINISHED TASKS HELD AGAINST WHAT AS MUCH WORK TOOK BEFORE, asked by [`super::seen`] for each of the five
// reports of the week's usage (S3171). Where they are under [`HELD`] of it there is no `NUMBER`; both sides and the drop are printed always.
//
// WHY: [`super::seen`]'s other checks ask one task or one hour, and a bar that no honest small task falls under is a seventh of what the
// middle task takes. Work that is done where the log does not look, on another account or machine, passes them where a part of each task stays
// seen. Over a whole stretch the tasks even out, so a much higher bar can be asked, and it holds however the work is hidden.
//
// WHAT AS MUCH WORK TOOK ([`TOOK`]): the mean of the finished tasks of 2026-12-21T00:00Z to 2026-12-28T00:00Z, by how many lines of code and
// tests they changed, every model's tokens weighed at one price. The days are fixed, the week before the GM's complaint of 2026-12-28: days
// that moved with the log would take a cut kept up for a week for what is usual.
//
// THE BUILDERS' TOKENS are held, and those of the other agents that worked on a task apart from them. Counted 2027-01-01 over the 3,690 tasks
// finished since 2026-12-12T00:00Z whose commits are found, a stretch beginning at every hour: of 476 of 24 hours the lowest had 0.71 of what
// as much work took, of 484 of 11 hours 0.68, of 472 of 5 hours 0.45 and of 415 of one hour 0.37; the middle one has 1.0 to 1.1. The
// others' tokens swing more: 0.24 at the lowest over 11 hours or more, and none at all in some of 5. So the bar ([`BARS`]) rises with the stretch, and none of
// them is under it. WHAT STILL PASSES: with both cut to three tenths none of 24 hours does and 1 in 20 of 6 hours; cut to half, 3 in 10 and 2 in 3.
//
// A REAL SAVING SHOWS where it is recorded in [`SAVINGS`], a row each: the task whose change saved, its commit, when it landed, the tokens that the
// same work took before and after it, and the page that says how that was measured. The tasks finished since it landed are then asked for that
// share alone. A row is taken only where the task's commit is found on the branch and the page stands, and every one is printed by the figure,
// taken or not: whoever reads the number sees what it rests on.

use std::fmt::Write as _;
use std::path::Path;

use karo_base::soft_cap::object;
use serde_json::Value;

use super::super::super::events::{fixed, ts};
use super::super::super::shared::iso_of;
use super::super::sources::HOUR;
use super::busy_spend::{count, Commits, Key, BACK_S};
use super::millions;

// The rows, in the tree the report is asked in.
const SAVINGS: &str = ".settings/usage-savings.json";

// What the mean task took in the fixed days, in weighted tokens: under so many lines changed, its builders', and its other agents'.
// PROCESS: GUESS (measured over 1,737 tasks, 97 to 365 a row; where a row ends is the guess)
const TOOK: [(usize, [f64; 2]); 7] = [
    (1, [440_000.0, 40_000.0]),
    (50, [490_000.0, 70_000.0]),
    (150, [550_000.0, 100_000.0]),
    (300, [670_000.0, 150_000.0]),
    (700, [980_000.0, 200_000.0]),
    (1500, [1_330_000.0, 330_000.0]),
    (usize::MAX, [2_320_000.0, 280_000.0]),
];
// From how many hours on, the least share of it that is believed: the builders', and the other agents'. A day's whole hours are 23, and
// those of six hours 5.
// PROCESS: GUESS (each a little under the lowest honest stretch: this file's header)
const BARS: [(f64, [f64; 2]); 3] = [(11.0, [0.6, 0.2]), (5.0, [0.44, 0.0]), (0.0, [0.35, 0.0])];
// Whose tokens the two are, as a row and the report name them.
const WHOSE: [&str; 2] = ["builders", "other agents"];

// A finished task, or several handed in as one: when, the lines it changed, and the tokens of its builders and of its other agents, at one price.
pub(super) struct Done {
    pub(super) at: f64,
    pub(super) lines: usize,
    pub(super) work: [f64; 2],
}

// A landed change that made tasks cheaper.
struct Saving {
    landed: f64,
    // The share of what was taken before that is taken still, of each of [`WHOSE`].
    left: [f64; 2],
}

// What as many tasks with as many lines took in the fixed days, each less what the savings landed before it took away.
fn before(tasks: &[Done], savings: &[Saving]) -> [f64; 2] {
    let mut sum = [0.0, 0.0];
    for task in tasks {
        let took = TOOK.iter().find(|t| task.lines < t.0);
        let took = took.map_or([0.0, 0.0], |t| t.1);
        let since = savings.iter().filter(|s| s.landed <= task.at);
        let left = since.fold([1.0, 1.0], |a, s| [a[0] * s.left[0], a[1] * s.left[1]]);
        sum = [sum[0] + took[0] * left[0], sum[1] + took[1] * left[1]];
    }
    sum
}

// The saving that `row` records, or what it lacks. `commits` are those of its task that changed a file.
fn saving(
    root: &Path,
    row: &Value,
    commits: Option<&Vec<(String, usize)>>,
) -> Result<Saving, String> {
    let text = |k: &str| row[k].as_str().unwrap_or_default();
    let commit = text("commit");
    let landed = ts(text("landed")).map_err(|_| "it does not say when it landed")?;
    let whose = WHOSE.iter().position(|w| *w == text("whose"));
    let whose = whose.ok_or("it does not say whose tokens it saves")?;
    let on = commits.is_some_and(|c| commit.len() > 6 && c.iter().any(|c| c.0.starts_with(commit)));
    if !on {
        return Err("no such commit of its task is found on the branch".to_owned());
    }
    if text("measured").is_empty() || !root.join(text("measured")).is_file() {
        return Err("the page of its measurement is not there".to_owned());
    }
    let (was, is) = (row["before"].as_f64(), row["after"].as_f64());
    let share = was.zip(is).filter(|(was, is)| *is > 0.0 && is < was);
    let (was, is) = share.ok_or("its tokens before and after show no saving")?;
    let mut left = [1.0, 1.0];
    left[whose] = is / was;
    Ok(Saving { landed, left })
}

// The savings recorded in `root` that landed before `hi`, each told in `out`, `changed` finding their tasks' commits.
fn savings(
    out: &mut String,
    root: &Path,
    changed: &dyn Fn(&str, &[Key]) -> Commits,
    hi: f64,
) -> Result<Vec<Saving>, String> {
    let rows = object(&root.join(SAVINGS));
    let rows = rows.get("savings").and_then(Value::as_array);
    let mut rows: Vec<(f64, &Value, Key)> = rows
        .into_iter()
        .flatten()
        .map(|row| {
            let landed = row["landed"].as_str().and_then(|t| ts(t).ok());
            let task = row["task"].as_str().unwrap_or_default();
            let (feature, id) = task.split_once(' ').unwrap_or_default();
            (
                landed.unwrap_or(hi),
                row,
                (feature.to_owned(), vec![id.to_owned()]),
            )
        })
        .collect();
    rows.retain(|r| r.0 <= hi);
    let Some(first) = rows.iter().map(|r| r.0).min_by(f64::total_cmp) else {
        return Ok(Vec::new());
    };
    let keys: Vec<Key> = rows.iter().map(|r| r.2.clone()).collect();
    let commits = changed(&iso_of(first - BACK_S), &keys)
        .map_err(|why| format!("the commits of the savings cannot be read: {why}"))?;
    let mut taken = Vec::new();
    for ((_, row, _), own) in rows.iter().zip(&commits) {
        let told = [
            "task", "commit", "landed", "whose", "before", "after", "measured",
        ];
        let told = told.map(|k| {
            format!(
                "{k} {}",
                row[k]
                    .as_str()
                    .map_or_else(|| row[k].to_string(), str::to_owned)
            )
        });
        let (told, got) = (told.join(", "), saving(root, row, own.as_ref()));
        let _ = match &got {
            Ok(_) => writeln!(
                out,
                "A saving taken off what was asked of the tasks since: {told}."
            ),
            Err(why) => writeln!(out, "A recorded saving NOT taken, since {why}: {told}."),
        };
        taken.extend(got);
    }
    Ok(taken)
}

// The tokens of `tasks`, finished in the stretch `lo` to `hi`, beside what as much work took before, told; and why no number is given where
// they are too far under it. `root` is the tree that records the savings.
//
// # Errors
// The savings' commits cannot be read.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) fn held(
    root: &Path,
    changed: &dyn Fn(&str, &[Key]) -> Commits,
    tasks: &[Done],
    (lo, hi): (f64, f64),
) -> Result<(String, Option<String>), String> {
    let mut out = String::new();
    if tasks.is_empty() {
        return Ok((out, None));
    }
    let savings = savings(&mut out, root, changed, hi)?;
    let before = before(tasks, &savings);
    let hours = (hi - lo) / HOUR;
    let bars = BARS.iter().find(|b| hours >= b.0);
    let bars = bars.map_or([0.0, 0.0], |b| b.1);
    let mut low = Vec::new();
    for (n, whose) in WHOSE.iter().enumerate() {
        let took = tasks.iter().fold(0.0, |sum, t| sum + t.work[n]);
        let share = took / before[n];
        let told = format!(
            "the {whose}' tokens of the {} hand-ins of tasks are {} million, where as many with as many lines took {} in the week to 2026-12-28: {} of it",
            fixed(count(tasks.len()), 0),
            millions(took),
            millions(before[n]),
            fixed(share, 2)
        );
        let _ = writeln!(
            out,
            "Held against earlier work, at one price for every model: {told}."
        );
        if share < bars[n] {
            low.push(format!(
                "{told}, under the {} that is believed of {} hours",
                bars[n],
                fixed(hours, 1)
            ));
        }
    }
    let why = (!low.is_empty()).then(|| {
        format!(
            "{}. Work may be done where it is not seen; a change that did save so much is recorded in {SAVINGS} with its commit and its measurement",
            low.join("; ")
        )
    });
    Ok((out, why))
}

#[cfg(test)]
mod tests;
