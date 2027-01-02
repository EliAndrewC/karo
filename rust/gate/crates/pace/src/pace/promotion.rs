// PROMOTION, from `staging` to `develop` (`make check-tier`), judged by the changes it carried and never by the length of a run. The GM,
// 2026-12-26: "greater build efficiency means more changes in each promotion, so theoretically promotion might get "worse" in terms of taking
// longer because of greater efficiency", which must not lead to builders made slower so that promotion looks faster. So two figures, each a change's:
//
// - [`COMPILE`], the minutes of promotion's builds in the look's hours, red runs and searches with them, over the changes with Rust in them that
//   reached `develop` in those hours;
// - [`WAIT`], the minutes from a change's landing on `staging` to its reaching `develop`, the mean of all that promotion carried there: what a
//   growing batch harms. Records and filings are laid onto `develop` past promotion, so they wait for none and are in neither figure, as in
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

use karo_text::names::lane_dir;
use serde_json::{json, Value};

use super::figures::Spent;
use super::finished::{self, Closings, Commit, Owners};
use super::git;
use super::lines::Line;
use super::{stood, waited};

pub const COMPILE: &str = "compile-min-a-change";
pub const WAIT: &str = "wait-to-develop-min";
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
        WAIT => Some("changes"),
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

// What promotion did from `since` to `now`, by the lane's log of `common` and the build `lines`: the two figures, each left out where no
// change bears it, with what they are made of; and what of its inputs is gone. The seconds of each crate it compiled are added to `spent`.
#[must_use]
pub fn read(
    common: &Path,
    (lines, closings): (&[Line], &Closings),
    (since, now): (f64, f64),
    spent: &mut Spent,
) -> (Value, Option<&'static str>) {
    let (mut compiled, mut builds) = (0.0, 0);
    for l in lines
        .iter()
        .filter(|l| l.from >= since && l.in_promotion() && l.is("build"))
    {
        compiled += l.took() / 60.0;
        builds += 1;
        for (u, secs) in l.compiled() {
            spent.add(COMPILE, u, secs, &l.run.unwrap_or_default().to_string());
        }
    }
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
    for (c, reached) in held.map(|(all, _)| all).unwrap_or_default() {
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
    let longest: Vec<String> = carried
        .iter()
        .take(LONGEST)
        .map(|(m, c)| {
            format!(
                "{m:.0} min: {} {}",
                c.commit.0.get(..10).unwrap_or_default(),
                c.commit.1
            )
        })
        .collect();
    let mut row = json!({"moves": moved, "changes": carried.len(), "code": code, "laid": papers.len(), "builds": builds, "compile_min": compiled,
        "waiting": left.len(), "waiting_longest": left.iter().copied().fold(0.0, f64::max), "longest": longest});
    if code > 0 {
        row[COMPILE] = json!(compiled / count(code));
    }
    if !carried.is_empty() {
        let all: f64 = carried.iter().map(|(m, _)| m).sum();
        row[WAIT] = json!(all / count(carried.len()));
    }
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
    Some(said)
}

#[cfg(test)]
mod tests;
