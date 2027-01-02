// What a queue of replays will cost, said before the first starts, and whether the machine is too full to start the next.

use std::fs::File;
use std::path::{Path, PathBuf};

use karo_gate_measure_usage::measure::usage_log::list_prices::price;
use karo_gate_measure_usage::measure::usage_log::report::token_spend::dollars_of_a_point;
use serde_json::Value;

use super::runs::parsed;
use super::{children, fold_usage, named, records_of, Trial};
use crate::cohort::int;
use crate::measure::text_err;

// How many times its recorded run's list price a replay costs: 104 replays of S3426 and S3462 came to 2.6 times theirs (2026-12-31).
// PROCESS: WORK_PRICED_BEFORE_START.replay_trial_priced
const DEARER: f64 = 2.6;
// The dollars of a point where no day of the usage log tells: 10.1 million weighted tokens at 4 dollars, read 2027-01-01.
// PROCESS: WORK_PRICED_BEFORE_START.replay_trial_priced
const A_POINT: f64 = 40.0;
// The points from which a trial is told to the GM first.
// PROCESS: WORK_PRICED_BEFORE_START.replay_trial_priced
const TOLD_FROM: f64 = 1.0;
// How old the watchdog's last word of an overload may be, in seconds: it looks once a minute, later on a full machine.
// PROCESS: GUESS
const FRESH_S: f64 = 300.0;

pub(super) fn now() -> f64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0.0, |d| d.as_secs_f64())
}

// The cases prepared under `root`.
pub(super) fn cases(root: &Path) -> Vec<PathBuf> {
    let all = children(root).into_iter();
    all.filter(|d| d.join("meta.json").is_file()).collect()
}

// The runs, `runs` a case, that the cases under `root` have not finished.
pub(super) fn unfinished(root: &Path, runs: usize) -> Vec<(PathBuf, usize)> {
    let of = |out: PathBuf| {
        let open: Vec<usize> = (1..=runs)
            .filter(|i| parsed(&out.join(format!("run-{i}.json"))).is_none())
            .collect();
        open.into_iter().map(move |i| (out.clone(), i))
    };
    cases(root).into_iter().flat_map(of).collect()
}

// A place for one more replay among the `most` of all trials of the project, held till the file is dropped; none where all are taken.
// PROCESS: WORK_PRICED_BEFORE_START.replay_trial_priced
pub(super) fn place(common: &Path, most: usize) -> Result<Option<File>, String> {
    let dir = karo_text::names::lane_dir(common);
    std::fs::create_dir_all(&dir).map_err(text_err)?;
    for n in 0..most {
        let file = File::create(dir.join(format!("replay-place.{n}"))).map_err(text_err)?;
        if karo_os::tool::flock(&file, "-n") {
            return Ok(Some(file));
        }
    }
    Ok(None)
}

// The folders of one trial: `root`, and those beside it that the same task made, `standalone-s3462-with` and `standalone-s3462-without`, so
// that a trial laid out in several is priced whole.
fn parts(root: &Path) -> Vec<PathBuf> {
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_owned());
    let task = |p: &Path| {
        let name = p.file_name()?.to_str()?.to_owned();
        let mut words = name.splitn(3, '-');
        Some((words.next()?.to_owned(), words.next()?.to_owned()))
    };
    let mine = task(&root);
    let beside = children(root.parent().unwrap_or(&root)).into_iter();
    let same = |p: &PathBuf| *p == root || mine.is_some() && task(p) == mine;
    beside.filter(same).collect()
}

// The dollars that each finished run of the case at `out` cost, by the run's own count.
fn finished(out: &Path) -> Vec<f64> {
    let runs = children(out).into_iter();
    let runs = runs.filter(|p| named(p, "run-", ".json"));
    let cost = |p: PathBuf| parsed(&p)?["total_cost_usd"].as_f64();
    runs.filter_map(cost).collect()
}

// The dollars a run of the case `meta` tells of should take, from its recorded run's tokens at the tested model's price.
fn expected(meta: &Value) -> f64 {
    let recorded = Path::new(meta["recorded"].as_str().unwrap_or(""));
    let used = fold_usage(&records_of(recorded));
    let model = meta["model"].as_str().or(used["model"].as_str());
    let [_, write, _, read, output] = price(model.unwrap_or("")).dollars;
    #[expect(clippy::cast_precision_loss, reason = "token counts far below 2^52")]
    let of = |key: &str, dollars: f64| int(&used[key]) as f64 * dollars / 1e6;
    DEARER * (of("fresh", write) + of("cached", read) + of("output", output))
}

// The price of `queue`, each a case and its run, in words, beside the whole trial's, `runs` a case in each of its folders; or, where the whole trial comes to a point or more and `told` names no moment
// at which the GM was told, why none is started.
pub(super) fn priced(
    trial: &Trial,
    (root, runs, parallel): (&Path, usize, usize),
    queue: &[(PathBuf, usize)],
    told: Option<&str>,
) -> Result<String, String> {
    let told = told.map(|t| match karo_os::iso::parse(t) {
        Some(at) if at <= now() => Ok(t),
        _ => Err(format!(
            "--told {t}: not a UTC time gone by, such as 2027-01-01T18:00:00Z"
        )),
    });
    let told = told.transpose()?;
    let parts = parts(root);
    let spent: Vec<f64> = parts
        .iter()
        .flat_map(|p| cases(p))
        .flat_map(|c| finished(&c))
        .collect();
    let before: f64 = spent.iter().sum();
    let cost = |queue: &[(PathBuf, usize)]| -> f64 {
        if spent.is_empty() {
            let metas = queue
                .iter()
                .filter_map(|(c, _)| parsed(&c.join("meta.json")));
            metas.map(|m| expected(&m)).sum()
        } else {
            #[expect(clippy::cast_precision_loss, reason = "counts of cases")]
            let (done, ahead) = (spent.len() as f64, queue.len() as f64);
            before / done * ahead
        }
    };
    let ahead = cost(queue);
    let open: Vec<_> = parts.iter().flat_map(|p| unfinished(p, runs)).collect();
    let home = trial.projects.ancestors().nth(2).unwrap_or(&trial.projects);
    let common = karo_text::layout::common_dir(&trial.clone).unwrap_or_default();
    let point = dollars_of_a_point(&common, home, now()).unwrap_or(A_POINT);
    let all = (before + cost(&open)) / point;
    let said = format!(
        "{} run(s) to start, at most {parallel} at once: about {:.2} points of the week ({ahead:.2} dollars). The whole trial, its \
         other folders with it, has {} run(s) finished for {:.2} points and {} to come: about {all:.2} points.",
        queue.len(),
        ahead / point,
        spent.len(),
        before / point,
        open.len(),
    );
    if queue.is_empty() || all < TOLD_FROM || told.is_some() {
        let when = told.map_or_else(String::new, |t| format!(" The GM was told at {t}."));
        return Ok(said + &when + "\n");
    }
    Err(format!(
        "{said}\nNOTHING IS STARTED: a trial of a point or more is told to the GM first (WORK_PRICED_BEFORE_START.replay_trial_priced). Tell \
         them what it asks and this price; they need not answer. A builder writes both in its report's FOR THE SESSION and ends there. \
         Then the same command with --told <the UTC time they were told>"
    ))
}

// Was the machine overloaded at the watchdog's last look?
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered
pub(super) fn overloaded(common: &Path) -> bool {
    let note = parsed(&karo_text::names::lane_dir(common).join(karo_text::names::OVERLOAD));
    let last = note.and_then(|n| n["last"].as_f64());
    last.is_some_and(|t| now() - t <= FRESH_S)
}
