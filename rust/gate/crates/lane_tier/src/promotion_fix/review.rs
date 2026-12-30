// The tier review of a red promotion's repair: where `review-tier` is `staged-to-develop`, `make promotion-fix` moves `develop` only onto a
// tree whose changes ([`changes`]) a review has read and found green, as a snapshot's review is asked before its move (`snapshot/review.rs`).
//
// - The reviews of a repair are the red snapshot's own, asked beside its checks, and those the command asks, `<repair>-<n>`. The last one
//   asked is the one that counts. Its bundle shows a change that an earlier review passed as one line, so only what is new, or still has
//   a finding open, is read again.
// - It is waited for in the command, [`WAIT_S`] at most: the command outlives its call, so its builder waits as on the checks. Past that
//   the command ends with nothing moved, and the next run goes on waiting for the same review.
// - Green and every change of the tree read: `develop` may move, the `moved` line naming the review. A change the review did not read has a
//   new one asked.
// - Red: the findings are told to the builder once, by the command or, where the review itself made the repair, by its brief. The line that
//   tells them holds the changes the tree had ([`TOLD`]). A change beyond those is the answer, and a new review is asked.

use std::time::{Duration, Instant};

use karo_gate_land_base::branches::STAGING;
use karo_gate_lane_base::locks;
use karo_gate_reviews::reviews::tier_review::{standing, State};
use serde_json::{json, Value};

use super::{must, tip, Fix, No, TAKING};
use crate::log;
use crate::snapshot::chain;
use crate::snapshot::review::{
    ask, asked_here, asked_of, findings, reviewed, strings, RELEASED, TOLD,
};
use crate::tier::{line, lines};

// The seconds a review is waited for in one run, and the variable that names others.
// PROCESS: GUESS - half an hour; a review of a whole snapshot is one agent's read
const WAIT_S: f64 = 1800.0;
pub(super) const WAIT: &str = "PROMOTION_REVIEW_WAIT_S";
// The seconds between two looks at the findings log.
// PROCESS: GUESS
const LOOK_S: f64 = 5.0;

// The green review that has read all of the tree's commit `to` over `develop` `d`; none where none is asked. Else the stop.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.builder_tier
pub(super) fn green(fix: &Fix, (to, d): (&str, &str)) -> Result<Option<String>, No> {
    let common = fix.t.common;
    if !asked_here(common) {
        return Ok(None);
    }
    let changes = changes(fix, (to, d))?;
    if changes.is_empty() {
        return Ok(None);
    }
    let new = |read: &[String]| changes.iter().any(|c| !read.contains(c));
    loop {
        let own = lines(common);
        let (last, n) = asked(&own, fix);
        let next = format!("{}-{}", fix.repair, n + 1);
        if let Some((id, read)) = last {
            match waited(fix, &id)? {
                State::Owed => {
                    return Err(No(1, format!("nothing moved, though every check is green: the tier review {id} is not recorded yet - run this again, which waits for it; no check runs twice")));
                }
                State::Green if !new(&read) => return Ok(Some(id)),
                State::Green => {}
                State::Red(_) => {
                    let of = |l: &&Value| l["id"] == id.as_str() && l[TOLD].is_array();
                    let told = own.iter().rfind(of).map(|l| strings(&l[TOLD]));
                    if told.is_none() {
                        let said =
                            json!({"id": id, "repair": fix.repair, "snapshot": to, TOLD: changes});
                        line(common, RELEASED, &said)?;
                    }
                    if !told.is_some_and(|t| new(&t)) {
                        return Err(No(1, format!("nothing moved, though every check is green: the tier review {id} has findings open. Mend each and run this again; one that is wrong is answered in the `Decisions:` list of a commit, `git commit --allow-empty` where nothing else changes. A new review then reads what you changed.\n{}", findings(common, &id))));
                    }
                }
            }
        }
        ask(fix.t, &next, to, fix.found.tree(), &changes)?;
    }
}

// The last review asked for the repair, its id and the changes it was asked to read, and how many this command asked.
fn asked(own: &[Value], fix: &Fix) -> (Option<(String, Vec<String>)>, usize) {
    let id = |n: usize| format!("{}-{n}", fix.repair);
    let n = (1..)
        .take_while(|n| asked_of(own, &id(*n)).is_some())
        .count();
    let last = if n == 0 { fix.batch.clone() } else { id(n) };
    (asked_of(own, &last).map(|read| (last, read)), n)
}

// The review `id` once its reply is recorded, or as it stands when the wait is over.
fn waited(fix: &Fix, id: &str) -> Result<State, String> {
    let secs = locks::knob(fix.t.env, WAIT, WAIT_S)?;
    let end = Instant::now() + Duration::from_secs_f64(secs.max(0.0));
    loop {
        let state = standing(fix.t.common, id);
        let left = end.saturating_duration_since(Instant::now());
        if state != State::Owed || left.is_zero() {
            return Ok(state);
        }
        std::thread::sleep(left.min(Duration::from_secs_f64(LOOK_S)));
    }
}

// The changes of the tree's commit `to` over `d` that a review reads: those a snapshot's reads, and each commit the builder made, a merge
// resolved by hand among them. The command's own merge of `develop` holds nothing new.
fn changes(fix: &Fix, (to, d): (&str, &str)) -> Result<Vec<String>, No> {
    let tree = fix.found.tree();
    let staging = tip(tree, STAGING)?;
    let range = [to, &format!("^{staging}"), &format!("^{d}")].map(str::to_owned);
    let mut args = vec!["log", "--first-parent", "--format=%H %s"];
    args.extend(range.iter().map(String::as_str));
    let said = must(tree, &args)?;
    let own: Vec<&str> = said
        .lines()
        .filter(|l| !l.ends_with(TAKING))
        .filter_map(|l| l.split(' ').next())
        .collect();
    let chain = chain(tree, d, to);
    let read = reviewed(tree, &chain, &log::read(fix.t.common));
    let kept = |c: &String| read.contains(c) || own.contains(&c.as_str());
    Ok(chain.into_iter().filter(kept).collect())
}
