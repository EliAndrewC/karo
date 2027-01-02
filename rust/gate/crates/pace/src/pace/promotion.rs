// PROMOTION, from `staging` to `develop` (`make check-tier`), judged by the changes it carried and never by the length of a run. The GM,
// 2026-12-26: "greater build efficiency means more changes in each promotion, so theoretically promotion might get "worse" in terms of taking
// longer because of greater efficiency", which must not lead to builders made slower so that promotion looks faster. So four figures, each a change's:
//
// - [`COMPILE_PASSED`], the minutes that the promotions without a problem compiled in the look's hours, over the changes with Rust in them that
//   those carried to `develop` in them; and [`COMPILE_PROBLEM`], the minutes that those with a problem compiled, over the changes with Rust in them
//   that waited through one in those hours. Many of the second kind are given up and carry nothing, so they are not divided by what they carried. A
//   change that met a problem and went with the next promotion was compiled by both, and counts in both (S3806);
// - [`PASSED`] and [`PROBLEM`], the minutes from a change's landing on `staging` to its reaching `develop`, which a growing batch harms: of the
//   changes that waited through no promotion with a problem, and of those that waited through one. The GM, 2027-01-02, on one limit for both:
//   "having some threshold that's like the average of the two doesn't really make sense." What a problem is, `make promotion-report` says, here as
//   there. Each is the median of its kind, so that one long standstill does not speak for all, and is left out where its kind had none. Records and filings are laid onto `develop` past promotion, so they wait for none and are in neither figure, as in
//   [`super::waited`], which reads when each landing got there: they are told beside, and count among the finished tasks.
//
// Beside them stand the finished tasks that landed on `develop` an hour, for a stage is not judged without the whole way; and how long `develop`
// stood still, with what the snapshots were red in ([`super::stood`]).
//
// The moves are the lane log's `moved` lines. A change is a commit of `staging`'s own line, a merge as one, that touched more than `specs/`; a merge
// that brings back what `develop` holds ([`BACK`]) is none. One taken out again, and the revert that did it, are none; its repair is a change of its
// own, whose wait begins at its own landing. Only a `revert` line is a taking out: an `eject` line says which change is blamed, and one that could
// not be reverted stays on `staging`. A search in a
// red snapshot moves `develop` to a part of it: that move carried the part, and the line names its last commit beside the whole snapshot.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::measure::median;
use karo_gate_measure_usage::measure::usage_log::report::promotions;
use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::figures::Spent;
use super::finished::{self, Closings, Commit, Owners};
use super::git;
use super::lines::Line;
use super::{stood, waited};

pub const COMPILE_PASSED: &str = "compile-no-problem-min-a-change";
pub const COMPILE_PROBLEM: &str = "compile-problem-min-a-change";
pub const PASSED: &str = "wait-to-develop-no-problem-min";
pub const PROBLEM: &str = "wait-to-develop-problem-min";
// The compiling and the mean wait of both kinds, which had the one limit until S3806 and S3804. They have none now: they are kept so that the looks
// before stay readable beside the new ones, and so that the tasks filed to lower them are still judged by them ([`super::mends`]).
pub const COMPILE: &str = "compile-min-a-change";
pub const BOTH: &str = "wait-to-develop-min";
// The changes that waited longest, kept in the row for the page.
// PROCESS: NONE - how much a page prints
const LONGEST: usize = 10;

// How the lane's subjects open for a merge of `develop` into `staging`.
// PROCESS: NONE - the lane's own words
pub(super) const BACK: [&str; 3] = [
    "take develop: ",
    "file-staged: develop's ",
    "staging linked to develop ",
];

// The field of the look's row that counts the changes `figure` is a mean of; none for a figure that is not promotion's.
#[must_use]
pub fn over(figure: &str) -> Option<&'static str> {
    match figure {
        COMPILE => Some("code"),
        COMPILE_PASSED => Some("code_without_problem"),
        COMPILE_PROBLEM => Some("code_with_problem"),
        BOTH => Some("changes"),
        PASSED => Some("without_problem"),
        PROBLEM => Some("with_problem"),
        _ => None,
    }
}

// A commit of `staging`'s own line, and when it landed there.
pub(super) struct Change {
    pub(super) at: f64,
    pub(super) commit: Commit,
}

impl Change {
    // Whether it is a change: it touched more than `specs/`, brings no work of `develop`'s back, and is none of `out`.
    pub(super) fn real(&self, out: &BTreeSet<String>) -> bool {
        let (hash, subject, files) = &self.commit;
        files.iter().any(|f| !f.starts_with("specs/"))
            && !BACK.iter().any(|b| subject.starts_with(b))
            && !out.contains(hash)
    }

    fn rust(&self) -> bool {
        let built = |f: &String| {
            let kind = Path::new(f)
                .extension()
                .is_some_and(|e| e == "rs" || e == "toml");
            f.starts_with("rust/") && kind
        };
        self.commit.2.iter().any(built)
    }

    fn minutes(&self, until: f64) -> f64 {
        ((until - self.at) / 60.0).max(0.0)
    }
}

// What the lane's log says of promotion up to a time, the oldest first.
#[derive(Default)]
pub(super) struct Log {
    // The moves of `develop` to a snapshot, or to a part of one.
    pub(super) moves: Vec<(f64, Value)>,
    // When `make develop-fix` put a mend onto `develop`, and the change on `staging` that it put there.
    pub(super) fixes: Vec<(f64, String)>,
    // The runs of promotion's checks, those of a search in a red snapshot with them.
    pub(super) runs: Vec<(f64, Value)>,
    // The reds told with the command that ends them: the `owed` lines marked `shut_in`, which nothing has written since 533 T06
    // deleted promotion's search, so only older lines of the log count.
    pub(super) told: usize,
    // The commits taken out of `staging`, with their reverts.
    pub(super) out: BTreeSet<String>,
    // The same up to the time alone, the lane's lines of them.
    pub(super) taken: Vec<(f64, Value)>,
    // When work that owes no check was laid onto `develop` as far as a commit of `staging`'s own line.
    pub(super) laid: Vec<(f64, Value)>,
    // The starts and stops of promotion's runner.
    pub(super) runner: Vec<(f64, Value)>,
}

impl Log {
    fn take(&mut self, v: Value, now: f64) {
        let at = v["utc"].as_str().and_then(karo_os::iso::parse);
        match v["event"].as_str() {
            Some("eject") => {}
            Some("revert") => {
                let with = v["with"].as_array().into_iter().flatten();
                let named = [&v["reverted"], &v["to"]].into_iter().chain(with);
                let named = named.filter_map(Value::as_str).map(str::to_owned);
                self.out.extend(named);
            }
            event => {
                let Some(at) = at.filter(|t| *t < now) else {
                    return;
                };
                match event {
                    Some("moved") => self.moves.push((at, v)),
                    Some("laid") if v["tier"] == "check" => self.laid.push((at, v)),
                    Some("develop-fix") => {
                        let change = v["change"].as_str().unwrap_or_default();
                        self.fixes.push((at, change.to_owned()));
                    }
                    Some("start" | "stop") if v["tier"] == "check" => self.runner.push((at, v)),
                    Some("run") if v["tier"] == "check" => self.runs.push((at, v)),
                    Some("owed") if v["shut_in"] == true => self.told += 1,
                    _ => {}
                }
                return;
            }
        }
        if let Some(at) = at.filter(|t| *t < now) {
            self.taken.push((at, v));
        }
    }
}

// The lane's log up to `now`; none where it cannot be read.
pub(super) fn log(common: &Path, now: f64) -> Option<Log> {
    let bytes = std::fs::read(lane_dir(common).join("lane.jsonl")).ok()?;
    let mut log = Log::default();
    // most lines are of something else, and are told so by their text
    let wanted = |l: &&str| {
        let said = l.split_once("\"event\":\"").map(|(_, rest)| rest);
        let event = said.and_then(|r| r.split('"').next());
        matches!(
            event,
            Some("moved" | "eject" | "revert" | "run" | "develop-fix" | "start" | "stop" | "laid")
        ) || l.contains("\"shut_in\"")
    };
    for l in String::from_utf8_lossy(&bytes).lines().filter(wanted) {
        log.take(serde_json::from_str(l).unwrap_or_default(), now);
    }
    Some(log)
}

// The last commit that the move `v` carried to `develop`: of a part of a snapshot the part's own, and from before the line named that, what
// `develop` was moved to.
pub(super) fn end(v: &Value) -> &str {
    let of_part = if v["prefix"].is_null() { "" } else { "to" };
    let named = ["ran", of_part, "snapshot"];
    named.iter().find_map(|k| v[k].as_str()).unwrap_or_default()
}

// The commits of `range` on its own line, the newest first.
pub(super) fn landings(common: &Path, range: &str) -> Result<Vec<Change>, String> {
    commits(common, &[range, "--first-parent"])
}

// The commits that `git log` names for `asked`, with their files, the newest first.
pub(super) fn commits(common: &Path, asked: &[&str]) -> Result<Vec<Change>, String> {
    let words = [
        "--diff-merges=first-parent",
        "--format=%x01%H %ct %s",
        "--name-only",
    ];
    let words = [&["log"], asked, &words].concat();
    let one = |(hash, rest, files): Commit| {
        let (at, subject) = rest.split_once(' ')?;
        let at = at.parse().ok()?;
        let commit = (hash, subject.to_owned(), files);
        Some(Change { at, commit })
    };
    let all = finished::parsed(&git(common, &words)?);
    Ok(all.into_iter().filter_map(one).collect())
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

// What promotion did from `since` to `now`, by the lane's log of `common` and the build `lines`: the figures, each left out where no
// change bears it, with what they are made of; and what of its inputs is gone. The seconds of each crate it compiled are added to `spent`.
#[must_use]
pub fn read(
    common: &Path,
    (lines, closings): (&[Line], &Closings),
    (since, now): (f64, f64),
    spent: &mut Spent,
) -> (Value, Option<&'static str>) {
    let problems = problems(common);
    // the minutes and the builds of the promotions without a problem, and of those with one
    let mut ran = [(0.0, 0); 2];
    for l in lines
        .iter()
        .filter(|l| l.from >= since && l.in_promotion() && l.is("build"))
    {
        let with = problems.iter().any(|(a, b)| *a <= l.from && l.from < *b);
        let (minutes, builds) = &mut ran[usize::from(with)];
        *minutes += l.took() / 60.0;
        *builds += 1;
        let figure = [COMPILE_PASSED, COMPILE_PROBLEM][usize::from(with)];
        for (u, secs) in l.compiled() {
            spent.add(figure, u, secs, &l.run.unwrap_or_default().to_string());
        }
    }
    let (compiled, builds) = (ran[0].0 + ran[1].0, ran[0].1 + ran[1].1);
    let Some(log) = log(common, now) else {
        return (
            Value::Null,
            Some("promotion's moves (karo-lane/lane.jsonl)"),
        );
    };
    let moved = log.moves.iter().filter(|(at, _)| *at >= since).count();
    let held = waited::held(common, &log, (since, now));
    // a move that git cannot read any more shows what it carried as waiting till the next, and is said
    let lost = held.as_ref().map_or(moved > 0, |(_, lost)| *lost > 0);
    let (mut carried, mut papers, mut left) = (Vec::new(), Vec::new(), Vec::new());
    // the changes with Rust in them that a promotion without a problem carried, and those that waited through one with a problem in these hours
    let mut code_of = [0, 0];
    for (c, reached) in held.map(|(all, _)| all).unwrap_or_default() {
        if c.real(&log.out) && c.rust() && !matches!(reached, Some((_, true))) {
            let until = reached.map_or(now, |(at, _)| at);
            let begun = c.at.max(since);
            let met = problems.iter().any(|(a, b)| *a < until && begun < *b);
            code_of[1] += usize::from(until >= since && met);
            let by_one = problems.iter().any(|(a, b)| *a < until && until <= *b);
            code_of[0] += usize::from(reached.is_some() && until >= since && !by_one);
        }
        match reached {
            _ if !c.real(&log.out) => {}
            None => left.push(c.minutes(now)),
            Some((at, _)) if at < since => {}
            Some((_, true)) => papers.push(c),
            Some((at, false)) => carried.push((c.minutes(at), c)),
        }
    }
    carried.sort_by(|a, b| b.0.total_cmp(&a.0));
    let code = carried.iter().filter(|(_, c)| c.rust()).count();
    let mut row = json!({"moves": moved, "changes": carried.len(), "code": code, "laid": papers.len(), "builds": builds, "compile_min": compiled,
        "waiting": left.len(), "waiting_longest": left.iter().copied().fold(0.0, f64::max)});
    if code > 0 {
        row[COMPILE] = json!(compiled / count(code));
    }
    for ((figure, (minutes, builds)), n) in [COMPILE_PASSED, COMPILE_PROBLEM]
        .into_iter()
        .zip(ran)
        .zip(code_of)
    {
        row["compiled_of"][figure] = json!({"min": minutes, "builds": builds});
        row[over(figure).unwrap_or_default()] = json!(n);
        if n > 0 {
            row[figure] = json!(minutes / count(n));
        }
    }
    if !carried.is_empty() {
        let all: f64 = carried.iter().map(|(m, _)| m).sum();
        row[BOTH] = json!(all / count(carried.len()));
    }
    waits(&mut row, &carried, &problems);
    let commits = carried.into_iter().map(|(_, c)| c).chain(papers);
    let commits: Vec<Commit> = commits.map(|c| c.commit).collect();
    row["tasks_an_hour"] = json!(
        count(landed(common, (&commits, closings), (since, now))) * 3600.0 / (now - since).max(1.0)
    );
    row["stood"] = stood::read(common, &log, now);
    let lacks = if lost || moved == 0 && builds > 0 {
        Some("promotion's moves (karo-lane/lane.jsonl)")
    } else if code > 0 && builds == 0 {
        Some("promotion's builds (make check-tier in karo-events/*.jsonl)")
    } else {
        None
    };
    (row, lacks)
}

// The stretches in which a promotion with a problem was under way, by the lane's log.
fn problems(common: &Path) -> Vec<(f64, f64)> {
    let bytes = std::fs::read(lane_dir(common).join("lane.jsonl")).unwrap_or_default();
    promotions::with_a_problem(&String::from_utf8_lossy(&bytes))
}

// Writes into `row` the two waits of `carried`, the longest first, each change with its minutes: how many changes there were of each kind, their
// median, and those that waited longest. A change is of the second kind where one of the stretches `problems` met its wait.
fn waits(row: &mut Value, carried: &[(f64, Change)], problems: &[(f64, f64)]) {
    let met = |(m, c): &&(f64, Change)| {
        let until = m.mul_add(60.0, c.at);
        problems.iter().any(|(a, b)| *a < until && c.at < *b)
    };
    let said = |(m, c): &(f64, Change)| {
        let hash = c.commit.0.get(..10).unwrap_or_default();
        format!("{m:.0} min: {hash} {}", c.commit.1)
    };
    // those of both kinds, as every look before S3804 kept them: a later look of S3778 reads them in all the rows
    let longest: Vec<String> = carried.iter().take(LONGEST).map(said).collect();
    row["longest"] = json!(longest);
    let (with, without): (Vec<_>, Vec<_>) = carried.iter().partition(met);
    for (figure, all) in [(PASSED, without), (PROBLEM, with)] {
        let longest: Vec<String> = all.iter().take(LONGEST).map(|c| said(c)).collect();
        row["longest_of"][figure] = json!(longest);
        row[over(figure).unwrap_or_default()] = json!(all.len());
        let mut each: Vec<f64> = all.iter().map(|(m, _)| *m).collect();
        if !each.is_empty() {
            row[figure] = json!(median(&mut each));
        }
    }
}

// How many of the tasks finished from a day before `since` have their commit among `carried`.
fn landed(
    common: &Path,
    (carried, closings): (&[Commit], &Closings),
    (since, now): (f64, f64),
) -> usize {
    let hours = (super::utc(since - super::lines::BACK_S), super::utc(now));
    let done = finished::between(common, (&hours.0, &hours.1));
    let owners = Owners::of(&done);
    let own = |c: &Commit| owners.owning((&c.0, &c.1), closings);
    carried.iter().flat_map(own).collect::<BTreeSet<_>>().len()
}

// What the look `row` saw of promotion, in words; none for a look that did not read it.
#[must_use]
pub fn said(row: &Value) -> Option<String> {
    let p = &row["promotion"];
    let changes = p["changes"].as_u64()?;
    let mut said = format!(
        "{changes} changes reached develop in {} moves, {} with Rust in them, {:.1} finished tasks an hour",
        p["moves"],
        p["code"],
        p["tasks_an_hour"].as_f64().unwrap_or_default()
    );
    if let Some(laid) = p["laid"].as_u64().filter(|n| *n > 0) {
        let _ = write!(
            said,
            "; beside them {laid} of paperwork, laid there past promotion"
        );
    }
    // a look before S3804 did not tell them apart
    if let Some((without, with)) = p["without_problem"]
        .as_u64()
        .zip(p["with_problem"].as_u64())
    {
        let _ = write!(
            said,
            "; {without} waited through no promotion with a problem, {with} through one"
        );
    }
    Some(said)
}

#[cfg(test)]
mod tests;
