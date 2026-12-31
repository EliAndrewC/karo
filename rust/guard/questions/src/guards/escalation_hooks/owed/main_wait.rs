// A wait on main, which `make owe` and `make wait-for` refuse: main moves only when validation runs, so an item that waits for it can
// stand for days with its work done on `develop`. `MAIN_OK="<why>"` on the make call is the way past, and its reason stays with the item.
//
// A condition is read by its form (`Cond::on_main`), and a trigger in words by its naming main. An item written before the refusal is
// turned once to its form on `develop` ([`turn`]), by the reading each prompt and Stop starts or by `make owed`; those found met as they
// were turned are told in one line ([`told`]).

use std::path::Path;

use serde_json::{json, Value};

use super::{change, open_rows, record};
use crate::guards::escalation_hooks::re;
use karo_base::escape::enough;
use karo_base::state::field;
use karo_lane::owed_due::MAIN_WAIT;
use karo_lane_facts::wait_cond::{parse, refusal, Cond, INSTEAD, MAIN_OK};
use karo_text::regex::Lazy;

// The field of a turned row that keeps the condition it was written with.
const TURNED: &str = "turned";
// The field of a turned row: [`UNREAD`] from its turning till its condition is read, then whether it was found met and is still to be told.
const MET: &str = "turned_met";
// Written with the turn itself, so that a reading cut off after it leaves the item to the next one.
const UNREAD: &str = "unread";

// Main named as a branch: `origin/main`, or main where something lands, not the main session or tree, nor a file `main.rs`.
// NAMES MAIN: finds a wait on it
static NAMED: Lazy = Lazy::new(
    |t| t.contains(karo_project::text("{branches.main}")),
    || {
        re(karo_project::pattern(concat!(
            r"\borigin/{branches.main}\b(?![\w/-])",
            r"|\b(?:on|onto|to|in|into|reach(?:es|ed)?|moves?|moved|updates?|updated|push(?:es|ed)?) {branches.main}\b",
            r"(?![\w/-]|\.\w| (?:session|thread|tree))",
            r"|\b{branches.main} (?:holds|has|gets|takes|contains|moves|advances|catches up)\b",
            r"|\b{branches.main} (?:is|was) (?:updated|pushed|moved|advanced)\b"
        )))
    },
);

// Whether `when`, read as `cond` where it is a condition, waits on main.
fn on_main(when: &str, cond: Option<&Cond>) -> bool {
    cond.map_or_else(|| NAMED.is_match(when), Cond::on_main)
}

// The refusal of the wait `when`, read as `cond` where it is a condition, that `asked` (`make owe: WHEN`) gives; none where it does not
// wait on main, or where `why` is a reason.
// PROCESS: COORDINATOR_KEPT_AWAKE.nothing_waits_on_main
pub(super) fn refused(asked: &str, when: &str, cond: Option<&Cond>, why: &str) -> Option<String> {
    if !on_main(when, cond) {
        return None;
    }
    if enough(why) {
        // ESCAPE RECORDED HERE: MAIN_OK as owed
        record("owed", "escaped", why, MAIN_OK);
        return None;
    }
    record("owed", "blocked", when, "waits-on-main");
    let instead = cond
        .and_then(Cond::on_develop)
        .map_or_else(|| INSTEAD.to_owned(), |c| c.to_string());
    Some(refusal(&format!("{asked}=\"{when}\""), &instead))
}

// `row` with the reason `why` where its wait on main was let through by it.
pub(super) fn kept(mut row: Value, cond: Option<&Cond>, why: &str) -> Value {
    if on_main(field(&row, "when"), cond) {
        row[MAIN_WAIT] = json!(why.trim());
    }
    row
}

// The reason `row` waits on main by, or "".
pub(super) fn reason(row: &Value) -> &str {
    field(row, MAIN_WAIT)
}

// The form on `develop` of an open `row` that waits on main with no reason; none for any other.
fn turned(row: &Value) -> Option<String> {
    if !reason(row).is_empty() {
        return None;
    }
    let cond = parse(field(row, "when"))?.ok().filter(Cond::on_main)?;
    Some(cond.on_develop()?.to_string())
}

// Turns each open item that waits on main with no reason to its form on `develop`, and gives the ids of the turned items whose condition is
// yet to be read ([`settle`]), those a reading cut off before it left among them.
// PROCESS: COORDINATOR_KEPT_AWAKE.nothing_waits_on_main
pub(super) fn turn(clone: &Path) -> Vec<usize> {
    let mut open = open_rows(clone);
    // the list is locked and written only where an item is to be turned
    if open.iter().any(|(_, r)| turned(r).is_some()) {
        change(clone, |items| {
            for row in items.iter_mut() {
                let when = turned(row).filter(|_| field(row, "state") == "open");
                if let Some(when) = when {
                    row[TURNED] = row["when"].clone();
                    row["when"] = json!(when);
                    row[MET] = json!(UNREAD);
                }
            }
        });
        open = open_rows(clone);
    }
    let unread = open.into_iter().filter(|(_, r)| field(r, MET) == UNREAD);
    unread.map(|(id, _)| id).collect()
}

// Keeps of each of the items `ids` that [`turn`] gave whether it is among those `met`, for the next prompt to tell. One that another
// reading has settled meanwhile is left as it is.
pub(super) fn settle(clone: &Path, ids: &[usize], met: &[usize]) {
    if !ids.is_empty() {
        change(clone, |items| {
            for id in ids {
                let row = &mut items[id - 1];
                if field(row, MET) == UNREAD {
                    row[MET] = json!(met.contains(id));
                }
            }
        });
    }
}

// The line that tells the items `ids` were turned and are met.
pub(super) fn line(ids: &[usize]) -> Option<String> {
    let ids: Vec<String> = ids.iter().map(|id| format!("#{id}")).collect();
    (!ids.is_empty()).then(|| {
        format!(
            "OWED, waited on main, now on develop, and met there: {}",
            ids.join(", ")
        )
    })
}

// The line of the items [`settle`] kept as met, said once.
pub(super) fn told(clone: &Path) -> Option<String> {
    let open = open_rows(clone).into_iter();
    let ids: Vec<usize> = open
        .filter(|(_, r)| r[MET] == true)
        .map(|(id, _)| id)
        .collect();
    if !ids.is_empty() {
        change(clone, |items| {
            for id in &ids {
                items[id - 1][MET] = json!(false);
            }
        });
    }
    line(&ids)
}

#[cfg(test)]
mod tests;
