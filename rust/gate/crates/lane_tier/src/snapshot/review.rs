// The tier review asked by the correctness tier: at `review-tier` `staged-to-develop` each snapshot is reviewed before it moves
// `develop`, as `lane_snapshot/src/run/snapshot/review.rs` reviews a batch before it moves main at `develop-to-main`.
//
// - The owed line ([`owe`]): at the snapshot's `snapshot` line, before its checks, its bundle is written
//   (`crate::review::write_bundle` over the chain's changes less the merges that took main and the tier's own reverts,
//   [`reviewed`]) and one `owed` line of the tier: `batch` the snapshot's id, `review` the bundle, `changes` the reviewed
//   commits, which `make tier-review DO=record BATCH=check-<n>` reads (`crate::review`'s `commits`). Where the clone's
//   `lane-dispatch` is `runner` the line is moved to the runner's `tier-cycle` dispatch (`crate::dispatch::moved`). There is none
//   where the snapshot holds no change to review. The snapshot's own checks run while the reviewer reads.
// - Held ([`hold`]): green checks whose review is not yet green write one [`HELD`] line and leave `develop` where it stands. Each
//   later step reads the standing hold first ([`poll`]). While the review is owed, the step waits and freezes no new snapshot.
//   Where it is green, `develop` is moved to the held snapshot as a green run moves it (`super::moved_to`). A red check run is
//   read as any other (placed, bisected, ejected) and its review left: the run again is a new snapshot, whose own bundle shows
//   each change's earlier verdict.
// - A red mended by `make promotion-fix`: the command asks the review of what the tree adds, and moves nothing before it is green
//   (`promotion_fix/review.rs`).
// - Red: the open findings are one builder's, as a red run is (`whole.rs`): [`given_whole`] files the promotion's one repair, their texts
//   written at the end of the run's output its brief names, and one [`RELEASED`] line says `spent`. Nothing is ejected. The two ends
//   below hold only where the setting `red-promotion` is `search`.
// - Red, searched: each open finding on a change of the held chain ejects that change as a placed red does (`red.rs`'s `one`, its units
//   `review <id> <class>`). One [`RELEASED`] line is written, and the next step runs the snapshot again over `staging` as the
//   ejection left it. The ejected change's repair stands in place of a fix-up check: a fresh builder hands it in onto `staging`,
//   and the next snapshot's review reads it.
// - Spent: a finding on a commit no ejection takes out (a merge, a revert, a commit the held chain does not review) ends the
//   hold. One `integrate` repair `why` `review` is filed with its owed line (`dispatch::builder::tier::owe`), nothing is ejected,
//   one [`RELEASED`] line says `spent`, and `develop` stays. The tier waits for `staging` to move (`super::ran_red` reads the
//   spent snapshot as a red one).
// - Bisection: a green prefix has had no review, so it moves no `develop` ([`asked_here`]; `red.rs`'s `bisect`) and only helps to
//   find the red change.

use std::path::Path;

use karo_gate_land_base::branches::{self, short, DEVELOP};
use karo_gate_reviews::reviews::tier_review::{self, State};
use karo_lane::lane_log::write;
use karo_lane_facts::knobs::ReviewTier;
use serde_json::{json, Value};

use super::red::Snap;
use super::{whole, Tier, RED};
use crate::log;
use crate::tier::{line, lines};

// The `owed` line's field naming the review's bundle (the lane's own, `karo_lane::lane_log::REVIEW_FIELD`).
const FIELD: &str = karo_lane::lane_log::REVIEW_FIELD;
// The event of a snapshot run green and held for its review.
pub const HELD: &str = "review-held";
// The event ending a hold its review turned red: its findings' changes ejected, or (`spent`) its one repair filed.
pub const RELEASED: &str = "review-released";
// The `why` of a review's hold and of the spent review's repair.
pub const WHY: &str = "review";

// The field of a line that says the findings of its `id`'s review were told to a repair's builder: the changes the tree held then. A change
// beyond them is the builder's answer, which a new review reads (`promotion_fix/review.rs`).
pub(crate) const TOLD: &str = "told";

// Whether the clone of `common` asks the review at the correctness tier: `review-tier` `staged-to-develop`. A record that does not
// read is `builder`, the review asked of each builder (and so not here).
pub(crate) fn asked_here(common: &Path) -> bool {
    karo_lane_facts::knobs::review_tier(common).unwrap_or(ReviewTier::Builder)
        == ReviewTier::StagedToDevelop
}

// The changes of `chain` the review reads: no merge that took main, no revert the tier made, no change already ejected.
pub(crate) fn reviewed(tree: &Path, chain: &[String], lane: &[Value]) -> Vec<String> {
    chain
        .iter()
        .filter(|c| super::red::ejectable(tree, c, lane))
        .cloned()
        .collect()
}

// The owed line (the module's doc) of snapshot `id` (`s`, its chain `chain` read in `tree`): true where the review was asked.
pub(super) fn owe(
    t: &Tier,
    id: &str,
    s: &str,
    tree: &Path,
    chain: &[String],
) -> Result<bool, String> {
    if !asked_here(t.common) {
        return Ok(false);
    }
    let changes = reviewed(tree, chain, &log::read(t.common));
    if changes.is_empty() {
        return Ok(false);
    }
    ask(t, id, s, tree, &changes).map(|()| true)
}

// The review of `changes`, read in `tree`, asked under the id `id` for the commit `s`: its bundle, its owed line and its dispatch.
pub(crate) fn ask(
    t: &Tier,
    id: &str,
    s: &str,
    tree: &Path,
    changes: &[String],
) -> Result<(), String> {
    let (file, count, _, _) = crate::review::write_bundle(t.common, tree, id, changes)?;
    let at = file.to_string_lossy().into_owned();
    let said = format!(
        "lane: the correctness tier's snapshot {id} ({}) waits - its tier review is owed (review-tier staged-to-develop, 483 T55), {count} change(s) bundled at {at}: {} - develop moves once the reply is recorded green",
        short(s),
        crate::review::review_dispatch(t.common, &file, id)
    );
    let prompt = crate::review::review_prompt(t.common, &file, id);
    let mut fields =
        json!({"id": id, "batch": id, "snapshot": s, "line": said, FIELD: at, "changes": changes});
    let sent = crate::dispatch::moved(t.common, t.env, id, &prompt, &mut fields);
    line(t.common, "owed", &fields)?;
    crate::dispatch::logged(t.common, id, sent.as_ref(), &at)
}

// The changes the review of `id` was last asked to read, by the tier's lines `own`; none where it was never asked.
pub(crate) fn asked_of(own: &[Value], id: &str) -> Option<Vec<String>> {
    let asked = |l: &&Value| l["event"] == "owed" && l["id"] == id && l[FIELD].is_string();
    own.iter().rfind(asked).map(|l| strings(&l["changes"]))
}

// Whether snapshot `id`'s review was owed at its `snapshot` line ([`owe`]): an `owed` line of its id naming a bundle.
pub(super) fn asked_for(common: &Path, id: &str) -> bool {
    asked_of(&lines(common), id).is_some()
}

// Whether snapshot `id`'s review is green as it stands.
pub(super) fn green(common: &Path, id: &str) -> bool {
    tier_review::standing(common, id) == State::Green
}

// Snapshot `id` (`s`) held (the module's doc): it ran green, its review not yet green. One [`HELD`] line, `develop` left.
pub(super) fn hold(common: &Path, id: &str, s: &str) -> Result<(), String> {
    line(common, HELD, &json!({"id": id, "snapshot": s, "why": WHY}))
}

// The tier's standing hold among its lines `own`: the last [`HELD`] line with no `moved` or [`RELEASED`] line of its id after it.
pub(super) fn standing(own: &[Value]) -> Option<&Value> {
    let at = own.iter().rposition(|l| l["event"] == HELD)?;
    let held = &own[at];
    let ended = own[at + 1..]
        .iter()
        .any(|l| (l["event"] == "moved" || l["event"] == RELEASED) && l["id"] == held["id"]);
    (!ended).then_some(held)
}

// What the standing hold's step did ([`poll`]).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Poll {
    // No hold stands: the step goes on.
    None,
    // The review is owed: the step waits.
    Wait,
    // The hold ended - `develop` moved, a change ejected, or its repair filed.
    Ended,
}

// The standing hold read at a step (the module's doc).
pub(super) fn poll(t: &Tier) -> Result<Poll, String> {
    let own = lines(t.common);
    let Some(held) = standing(&own) else {
        return Ok(Poll::None);
    };
    let id = held["id"].as_str().unwrap_or_default();
    let of = |event: &str| {
        own.iter()
            .rev()
            .find(|l| l["event"] == event && l["id"] == id)
            .cloned()
            .unwrap_or(Value::Null)
    };
    let (snapshot, run) = (of("snapshot"), of("run"));
    let s = snapshot["snapshot"].as_str().unwrap_or_default();
    let d = snapshot["develop"].as_str().unwrap_or_default();
    match tier_review::standing(t.common, id) {
        State::Owed => Ok(Poll::Wait),
        State::Green => {
            let tree = (t.tree)(s)?;
            let minutes = run["minutes"].as_f64().unwrap_or_default();
            // a red it is promoted with too (`red/shared.rs`)
            let mut reported: Vec<String> = strings(&run["red"]);
            reported.extend(strings(&run["reported"]));
            super::moved_to(t, &tree, (id, s, d), (minutes, &reported), true).map(|_| Poll::Ended)
        }
        State::Red(open) if whole::on(t.common) => {
            given_whole(t, (id, s, d), &run, &open).map(|()| Poll::Ended)
        }
        State::Red(open) => {
            // the review's own line: `develop`'s repair may have been owed after it
            let reviewed = asked_of(&own, id).unwrap_or_default();
            let chain = strings(&snapshot["changes"]);
            let tree = (t.tree)("")?;
            let attempt = run["attempt"].as_str().unwrap_or_default();
            let since = super::untested::since(&super::lines(t.common));
            let snap = Snap {
                id,
                s,
                d,
                tree: &tree,
                attempt: Path::new(attempt),
                span: ("", ""),
                red: &[],
                unrun: &[],
                chain: &chain,
                since: since.as_deref(),
                part: None,
                nth: 0,
                from: 0,
                asked: &[],
            };
            red(t, &snap, &reviewed, &open).map(|()| Poll::Ended)
        }
    }
}

// A JSON list of strings, read.
pub(crate) fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(str::to_owned))
        .collect()
}

// A red review given to one builder (the module's doc): the `open` findings of snapshot `id` (`s`, over `develop` `d`), its run's line
// `run`. The repair is filed before the hold ends: a runner killed between the two leaves the repair holding promotion, and the
// `moved` line that `make promotion-fix` writes under this id ends the hold.
// PROCESS: RED_BATCH_SEARCH.red_promotion_given_whole
fn given_whole(
    t: &Tier,
    (id, s, d): (&str, &str, &str),
    run: &Value,
    open: &[(String, tier_review::Class)],
) -> Result<(), String> {
    let attempt = Path::new(run["attempt"].as_str().unwrap_or_default());
    super::append_to(attempt, &findings(t.common, id))?;
    let units: Vec<String> = open.iter().map(|(fid, class)| unit(fid, *class)).collect();
    whole::owe(t, (id, s, d), attempt, &units)?;
    let told = asked_of(&lines(t.common), id);
    line(
        t.common,
        RELEASED,
        &json!({"id": id, "snapshot": s, "spent": true, TOLD: told}),
    )
}

// The open findings of the review of `id`, a line each, as a builder is told them.
pub(crate) fn findings(common: &Path, id: &str) -> String {
    let found = tier_review::open_findings(&tier_review::read(common), id);
    let told = found.iter().map(|(fid, commit, text)| {
        format!("tier review finding {fid} on {}: {text}\n", short(commit))
    });
    told.collect()
}

// What a repair names the finding `fid` of `class` by.
fn unit(fid: &str, class: tier_review::Class) -> String {
    format!("review {fid} {}", class.word())
}

// A red review searched, and a spent one (the module's doc): the `open` findings of the held snapshot `snap` whose review read `reviewed`.
fn red(
    t: &Tier,
    snap: &Snap,
    reviewed: &[String],
    open: &[(String, tier_review::Class)],
) -> Result<(), String> {
    let log = tier_review::read(t.common);
    let mut on: Vec<(String, Vec<String>)> = Vec::new();
    let mut stuck = Vec::new();
    for (fid, class) in open {
        let unit = unit(fid, *class);
        let commit = log
            .iter()
            .find(|x| x["event"] == "finding" && x["batch"] == snap.id && x["id"] == fid.as_str())
            .and_then(|x| x["commit"].as_str())
            .unwrap_or_default();
        let here = reviewed
            .iter()
            .find(|c| !commit.is_empty() && log::names(c, commit));
        match here {
            Some(c) => match on.iter_mut().find(|(x, _)| x == c) {
                Some((_, units)) => units.push(unit),
                None => on.push((c.clone(), vec![unit])),
            },
            None => stuck.push(unit),
        }
    }
    if !stuck.is_empty() {
        return spent(t, snap, &stuck);
    }
    let pool = crate::log::pool(t.common);
    let hand_ins = log::hand_ins(&pool);
    for (c, units) in &on {
        super::red::one(t, snap, &hand_ins, c, units, snap.d)?;
    }
    line(
        t.common,
        RELEASED,
        &json!({"id": snap.id, "snapshot": snap.s, "ejected": on.iter().map(|(c, _)| c).collect::<Vec<_>>()}),
    )
}

// A spent review (the module's doc): the `units` of findings no ejection takes out filed as the held snapshot's one repair.
fn spent(t: &Tier, snap: &Snap, units: &[String]) -> Result<(), String> {
    let repair = write::file(
        t.common,
        &karo_gate_core::record::repo::utc_now(),
        &write::Entry {
            feature: String::new(),
            tasks: Vec::new(),
            kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
            ejected: Vec::new(),
            batch: snap.id.to_owned(),
            why: WHY.to_owned(),
            units: units.to_vec(),
            attempt: snap.attempt.to_string_lossy().into_owned(),
        },
    )?;
    let said = format!(
        "lane: the correctness tier's snapshot {} ({}) has tier review findings no ejection takes out ({}) - filed as its ONE repair {repair}: its builder fixes them and hands the fix in on staging; develop stays at {}",
        snap.id,
        short(snap.s),
        units.join(", "),
        short(snap.d)
    );
    crate::dispatch::builder::tier::owe(
        t.common,
        t.env,
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "repair": repair, "line": said}),
    )?;
    line(
        t.common,
        RELEASED,
        &json!({"id": snap.id, "snapshot": snap.s, "spent": true, "repair": repair}),
    )
}

// Whether `sha` is a snapshot whose hold ended spent: run again, it would ask the same review of the same changes.
pub(super) fn spent_on(own: &[Value], sha: &str) -> bool {
    own.iter()
        .any(|l| l["event"] == RELEASED && l["snapshot"] == sha && l["spent"] == true)
}

// `develop`'s tip in `tree`, or `d` where it names none.
pub(super) fn develop_now(tree: &Path, d: &str) -> Result<String, String> {
    Ok(branches::tip(tree, DEVELOP)?.unwrap_or_else(|| d.to_owned()))
}
