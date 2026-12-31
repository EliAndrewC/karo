// A batch that a red naming no unit ended files one repair on the whole candidate (`red::WHOLE`), and `develop`'s next snapshot waits
// for it: formed before, it would hold the same red. No snapshot batch forms while the last such end's repair is open, or is
// answered by a commit that `develop`'s tip does not hold yet. A repair closed with no done line (`make repair-moot`) holds nothing.

use std::path::Path;

use serde_json::Value;

use super::MODE;

// Whether the last such end still holds `develop`'s next snapshot, `d` its tip in `clone`: no snapshot batch has formed since its
// line of `event`, and its repair is open or answered by a commit `d` does not hold.
pub(super) fn waits(common: &Path, clone: &Path, lane: (&[Value], &str), d: &str) -> bool {
    waits_by(common, lane, &|c| super::holds(clone, d, c))
}

// [`waits`], with `holds` answering whether `d` holds a commit.
fn waits_by(common: &Path, (lane, event): (&[Value], &str), on: &dyn Fn(&str) -> bool) -> bool {
    let Some(repair) = last(lane, event) else {
        return false;
    };
    let dones = crate::log::pool(common);
    let answered = dones
        .iter()
        .rev()
        .find(|x| x["event"] == "done" && x["repair_of"] == repair)
        .and_then(|x| x["commit"].as_str())
        .map(on);
    let open = || karo_queue::builder_queue::repairs::open(common);
    holds(answered, &|| open().iter().any(|r| r.id == repair))
}

// The repair of the last such end of the `lane`'s log (its line's `event`) that no snapshot batch has formed since: the one that may
// hold the next.
fn last<'a>(lane: &'a [Value], event: &str) -> Option<&'a str> {
    let at = lane.iter().rposition(|x| x["event"] == event)?;
    let formed = |x: &Value| x["event"] == "batch" && x["mode"] == MODE;
    (!lane[at..].iter().any(formed)).then(|| lane[at]["repair"].as_str().unwrap_or_default())
}

// Whether that repair holds `develop`'s next snapshot: answered by a commit (`answered`: whether `develop` holds it), until `develop`
// does; else while it is open.
fn holds(answered: Option<bool>, open: &dyn Fn() -> bool) -> bool {
    answered.map_or_else(open, |held| !held)
}

#[cfg(test)]
mod tests;
