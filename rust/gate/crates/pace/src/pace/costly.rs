// THE CRATES WHOSE EDITS COST MOST (`make crate-costs`, S2155): over the last days, how many builds compiled a crate for an edit of its own, the seconds
// of its own compiles, and those of the crates above it that were compiled on its account. One past the share of `.settings/crate-costs.json` gets a
// task that says it is time to weigh a split, unless `weighed` there says that was done of late. Its lines are never counted: a long crate that
// nobody edits costs nothing.
//
// WHOSE ACCOUNT. A build's line gives each crate's reason: `file <path>` is an edit of its own, `dep <crate>` sends on to that library in the same
// build. Seconds whose trail ends at no edit (a first build, a setting that moved, a library made by another build) are no crate's, and are told.
// PROCESS: CRATE_SPLIT_BY_ITS_USERS.costly_crate_named

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use karo_lane_facts::watch_filing::{of_look, Filing};
use serde_json::Value;

use super::crates::Crates;
use super::finished::branch;
use super::lines::{read_compiles, Line};
use super::settings::Settings;
use super::standing::{marked, Task};
use super::{unfiled, utc, Place};

pub(super) const FILE: &str = ".settings/crate-costs.json";
// The seconds of a day.
// PROCESS: NONE - a unit, no setting
const DAY: f64 = 86_400.0;

// What a crate's edits cost: the builds that compiled it for one, its own seconds, and those of the crates above it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cost {
    pub builds: u64,
    pub own: f64,
    pub above: f64,
}

// Each crate's cost over `lines`, all the seconds that crates of `tree` were compiled, and those of them that trace to no edit. A crate that has been
// renamed since is in none of the three, or its days would lower every share.
#[must_use]
pub fn summed(lines: &[Line], tree: &Crates) -> (BTreeMap<String, Cost>, f64, f64) {
    let (mut by, mut all, mut untraced) = (BTreeMap::<String, Cost>::new(), 0.0, 0.0);
    for l in lines.iter().filter(|l| l.is("build")) {
        let libraries = l.every().filter(|u| u.library());
        let why: HashMap<&str, &str> = libraries
            .filter_map(|u| Some((u.name.as_str(), u.why.as_deref()?)))
            .collect();
        let mut edited = BTreeSet::new();
        for (u, secs) in l.compiled().filter(|(u, _)| tree.ours(&u.name)) {
            all += secs;
            let (mut at, mut reason) = (u.name.as_str(), u.why.as_deref());
            let mut seen = BTreeSet::from([at]);
            while let Some(on) = reason.and_then(|r| r.strip_prefix("dep ")) {
                reason = why.get(on).copied().filter(|_| seen.insert(on));
                at = on;
            }
            if !tree.ours(at) || !reason.is_some_and(|r| r.starts_with("file ")) {
                untraced += secs;
                continue;
            }
            let cost = by.entry(at.to_owned()).or_default();
            if at == u.name {
                cost.own += secs;
                edited.insert(at);
            } else {
                cost.above += secs;
            }
        }
        for name in edited {
            by.entry(name.to_owned()).or_default().builds += 1;
        }
    }
    (by, all, untraced)
}

// The task that weighed `name`, where its word still holds at `share` percent: no older than `again-days`, and the share not `again-grown` times what
// it then was.
fn weighed<'s>(set: &'s Value, name: &str, share: f64, now: f64) -> Option<&'s str> {
    let all = set["weighed"].as_array().into_iter().flatten();
    let last = all.filter(|w| w["crate"] == name).next_back()?;
    let day = format!("{}T00:00:00Z", last["on"].as_str()?);
    let age = (now - karo_os::iso::parse(&day)?) / DAY;
    let grown = last["share"].as_f64()? * set["again-grown"].as_f64()?;
    let holds = age < set["again-days"].as_f64()? && share < grown;
    last["task"].as_str().filter(|_| holds)
}

fn filing(name: &str, said: &str) -> Filing {
    Filing {
        key: format!("crate-cost-{name}"),
        mark: of_look(&format!("the crate {name}")),
        title: format!("time to weigh a split of {name}: its edits cost builds much compiling"),
        note: format!("make crate-costs: {said}"),
        asks: format!("Weigh a split by questions 1 and 6 of docs/process/question-lists/moves.md and the rules of CRATE_SPLIT_BY_ITS_USERS: who uses which part, and what a replay says a cut would spare. Most crates stay whole. Cut or not, add a line to `weighed` in {FILE} (crate, task, day, share), or this is filed again"),
        rule: "CRATE_SPLIT_BY_ITS_USERS.saving_outweighs_cut".to_owned(),
        ..Filing::default()
    }
}

// `make crate-costs`: a line for each crate past the share, by the builds of the days before `now`; with `file`, which the lane's runner says, a task for each
// that nobody has weighed and that has no open one.
//
// # Errors
// The settings or the manifests were not read, or a filing could not be written.
pub fn report(place: &Place, now: f64, file: bool) -> Result<String, String> {
    let settings = if file {
        Settings::Develop(&place.common)
    } else {
        Settings::Tree(&place.tree)
    };
    let set: Value =
        serde_json::from_str(&settings.text(FILE)?).map_err(|e| format!("{FILE}: {e}"))?;
    let number = |k: &str| set[k].as_f64().ok_or(format!("{FILE}: no number {k}"));
    let (bar, days) = (number("share")?, number("days")?);
    let tree = Crates::at(&place.common, &branch(&place.common))?;
    let lines = read_compiles(&place.common, (now - days * DAY, now));
    let (by, all, untraced) = summed(&lines, &tree);
    let share = |c: &Cost| 100.0 * (c.own + c.above) / all.max(1.0);
    let mut past: Vec<(&String, &Cost)> = by.iter().filter(|(_, c)| share(c) >= bar).collect();
    past.sort_by(|a, b| share(b.1).total_cmp(&share(a.1)));
    let mut out = format!(
        "{days} days to {}: {:.0} minutes of our crates compiling, {:.0} of them traced to no edit; {} of {} crates edited cost {bar}% or more\n",
        utc(now),
        all / 60.0,
        untraced / 60.0,
        past.len(),
        by.len()
    );
    let mut due = 0;
    for (name, c) in past {
        #[expect(clippy::cast_precision_loss, reason = "a week's builds")]
        let each = c.above / c.builds.max(1) as f64;
        let said = format!("{name}: {:.2}% of our compile minutes, {:.0} of its own and {:.0} of the crates above; {} builds compiled an edit of it, {each:.0} s above it each; {} crates stand on it", share(c), c.own / 60.0, c.above / 60.0, c.builds, tree.users(name));
        let state = if let Some(task) = weighed(&set, name, share(c), now) {
            format!("weighed by {task}")
        } else {
            due += 1;
            let filing = filing(name, &said);
            let open = match marked(&place.common, &filing.mark)? {
                Task::Waits => Some("its task waits to be filed".to_owned()),
                Task::Open(id) | Task::Lands(id) => Some(format!("{id} weighs it")),
                Task::None | Task::Closed(_) => None,
            };
            if file && open.is_none() {
                filing.keep(&place.common).map_err(unfiled)?;
            }
            open.unwrap_or_else(|| "TIME TO WEIGH A SPLIT".to_owned())
        };
        let _ = writeln!(out, "{said} - {state}");
    }
    let _ = writeln!(out, "NUMBER {due}");
    Ok(out)
}
