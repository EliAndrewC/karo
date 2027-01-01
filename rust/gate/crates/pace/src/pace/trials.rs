// A BUILDER'S OWN TRIALS (S3457): runs of `make rust-test ONLY=` over a test that the builder wrote to measure or to try something and threw
// away. Each needs a build of its own and may be meant to end red, so they are no builds without an edit and no red runs; they are told by a
// count and minutes of their own, and each task that ran some is named on the page.
//
// HOW ONE IS KNOWN: cargo made the crate again for a source file that neither the branch nor the task's change holds, and the run asked for that
// file's tests: the file stands in the crate's `tests/`, or every word of `ONLY=` names its module. Each further run of the task that asked the
// same words of the same crates is one too, whatever it was built for. So a needless build of another crate still counts, and so does a run that
// failed to compile, which tested nothing and has no words in the log. A test file renamed before the hand-in is taken for a trial: the logs
// tell it from none. So is a run that asks for a thrown file of `tests/` and for real tests beside it: no log says which words are whose.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde_json::Value;

use super::crates::Crates;
use super::lines::Line;
use super::minutes::held;

pub const RUNS: &str = "trial-runs";
pub const MINUTES: &str = "trial-min";
pub const PLANTED_RUNS: &str = "planted-runs";
pub const PLANTED_MINUTES: &str = "planted-min";

// The runs of `mine` that said they were over a fault planted on purpose (`make rust-test PLANTED=`, S3568): a red one shows that a test
// catches the fault, so they are left out as trials are, under names of their own. One whose planted code did not compile ran no test,
// says nothing, and still counts.
#[must_use]
pub fn planted(mine: &[&Line]) -> BTreeSet<u64> {
    let said = mine.iter().filter(|l| l.planted.is_some());
    said.filter_map(|l| l.run).collect()
}

// The runs of `mine`, a task's lines, that were trials; `files` are those its change touched.
#[must_use]
pub fn of(mine: &[&Line], tree: &Crates, files: &[String]) -> BTreeSet<u64> {
    let mut thrown: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for l in mine.iter().filter(|l| l.is("build")) {
        let gone = l.every().filter_map(|u| l.remade_for(u));
        let gone = gone.filter(|f| !tree.holds(f) && !files.contains(f));
        if let Some(run) = l.run {
            thrown.entry(run).or_default().extend(gone);
        }
    }
    let asked = || mine.iter().filter_map(|l| Some((l.run?, l.trial_words()?)));
    let tries = |(run, (_, only)): &(u64, (&[String], &str))| {
        let files = thrown.get(run).into_iter().flatten();
        files.into_iter().any(|f| names(only, f))
    };
    let words: BTreeSet<_> = asked().filter(tries).map(|(_, words)| words).collect();
    let all = asked().filter(|(_, asked)| words.contains(asked));
    all.map(|(run, _)| run).collect()
}

// Whether the words `only` ask for the tests of the file at `path`, and, where it is a module, for no others.
fn names(only: &str, path: &str) -> bool {
    let Some((_, inside)) = path.rsplit_once("/src/") else {
        return path.contains("/tests/");
    };
    let module = inside.trim_end_matches(".rs").trim_end_matches("/mod");
    let module: Vec<&str> = module.split('/').collect();
    only.split_whitespace().all(|word| {
        let word: Vec<&str> = word.split("::").collect();
        (1..=word.len()).any(|n| module.ends_with(&word[..n]))
    })
}

// How many of `runs` there were, under the name `n`, and the minutes in which one of them ran, its waits for the compiler among them,
// under `min`.
#[must_use]
pub fn figures(
    mine: &[&Line],
    runs: &BTreeSet<u64>,
    (n, min): (&'static str, &'static str),
) -> [(&'static str, f64); 2] {
    let its = mine.iter().filter(|l| l.in_runs(runs));
    let spans = its.map(|l| (l.from, l.to)).collect();
    let count = f64::from(u32::try_from(runs.len()).unwrap_or(u32::MAX));
    [(n, count), (min, held(spans) / 60.0)]
}

// The parts of the page: each task of the look `row` that ran trials, or planted faults, whether or not a figure is past its limit.
#[must_use]
pub fn part(row: &Value) -> String {
    let trials = "Runs of a test that the task wrote to try something and threw away";
    let planted = "Runs over a fault that the task planted to show that a test catches it";
    told(row, (RUNS, MINUTES), ("Trials", trials))
        + &told(
            row,
            (PLANTED_RUNS, PLANTED_MINUTES),
            ("Planted faults", planted),
        )
}

fn told(row: &Value, (n, m): (&str, &str), (head, what): (&str, &str)) -> String {
    let mut out = String::new();
    for t in row["tasks"].as_array().into_iter().flatten() {
        let of = |name: &str| t["figures"][name].as_f64().unwrap_or_default();
        let (runs, min) = (of(n), of(m));
        if runs > 0.0 {
            let task = t["task"].as_str().unwrap_or_default();
            let _ = writeln!(out, "- {task}: {runs} runs, {min:.1} min");
        }
    }
    if out.is_empty() {
        return out;
    }
    format!("\n## {head}\n\n{what}, in neither `builds-without-an-edit` nor `red-runs`:\n\n{out}")
}
