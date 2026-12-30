// A landing written as words in `make owe`'s `WHEN=` (`490 T51 landed`). Nothing would ever wake the session for such words, so `make owe`
// refuses them and names the condition to write.

use std::collections::BTreeMap;

use super::super::{re, said, words};
use karo_lane_facts::wait_cond::Cond;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;
use karo_text::regex::Lazy;

static SAID: Lazy = Lazy::new(
    |t| words::task(t) && said(t, &["land"]),
    || re(r"(?i)^.*\b(?:F?\d{3}(?:\s+|\.)T|S)\d+\b.*\b(?:lands?|landed)\b"),
);
static TASK: Lazy = Lazy::new(words::task, || re(r"\b(?:F?(\d{3})(?:\s+|\.))?([ST]\d+)\b"));

// The landing `when` says in words as its condition (`on-develop:490 T51,T54`, or `landed:` where it may wait `on_main`), of the tasks before the last `land`: a bare `T<n>` is of the
// feature named last before it, a standalone task (`S2`) of none, and of several features the first in order is given.
// PROCESS: COORDINATOR_KEPT_AWAKE.wait_for_conditions
pub(super) fn worded(when: &str, on_main: bool) -> Option<String> {
    let m = SAID.on(when)?.find(when).ok().flatten()?;
    let mut last = String::new();
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in TASK.captures_iter(m.as_str()).map_while(Result::ok) {
        let id = c.get(2).map_or("", |g| g.as_str());
        if let Some(given) = c.get(1) {
            given.as_str().clone_into(&mut last);
        }
        let feature = if is_standalone(id) {
            STANDALONE
        } else {
            last.as_str()
        };
        let ids = by.entry(feature.to_owned()).or_default();
        if !feature.is_empty() && !ids.iter().any(|i| i == id) {
            ids.push(id.to_owned());
        }
    }
    let mut each = by.into_iter().filter(|(_, ids)| !ids.is_empty());
    let (feature, tasks) = each.next()?;
    let cond = if on_main {
        Cond::Landed { feature, tasks }
    } else {
        Cond::OnDevelop { feature, tasks }
    };
    Some(cond.to_string())
}

#[cfg(test)]
mod tests;
