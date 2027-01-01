// The shared compiler cache serving little. A builder's run asks it for the crates its task did not change alone, which promotion has put
// there, so most are served: where few are, something parts one tree's libraries from another's, and every task compiles them again. On
// 2026-12-29 that went on for six hours, 3% served, and only the four-hourly look at the tasks' figures told it.
//
// Each run that asked the cache writes its counts on a `Phase` line of the event logs (`rustc/shared.rs`). Those of the builders' trees are
// summed over the last hour, promotion's left out: it asks for what is new. So are those that name no task: such a tree holds a batch
// under repair, which promotion has not yet put there (S3259). Said once, then anew only of runs that ended later. It wakes
// nobody: the cause is a task's to find, and promotion's runner files that task ([`super::filing`]).
//
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache

use std::path::Path;

use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::{filing, needless, Finding};

// The finding's kind in the watchdog's log.
pub const KIND: &str = "cache-serves-little";
// The step of the line, `shared.rs`'s own word.
const STEP: &str = "\"shared-build\"";
// GUESS: the hour whose runs are summed, the crates they must have asked for, and the share of them served that is too few. Over the
// logs of 2026-12-26T19:00Z to 12-29T23:00Z these say the fault of 2026-12-29 from 18:17Z on, and before it one hour alone, 54 of 226.
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
pub const WINDOW_S: f64 = 3_600.0;
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
const ASKED: u64 = 100;
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
const SHARE: u64 = 25;

// Whether `clone` is a builder's tree, `b<n>`.
fn builders(clone: &str) -> bool {
    let name = clone.rsplit('/').next().unwrap_or_default();
    let number = name.strip_prefix('b').unwrap_or_default();
    !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
}

// The finding at `now`, where the runs that ended since `log`, the watchdog's, last said one were served too little.
#[must_use]
pub fn found(events: &Path, log: &[Value], now: f64) -> Option<Finding> {
    let since = needless::last(log, KIND).max(now - WINDOW_S);
    let (mut hits, mut asked, mut last) = (0, 0, since);
    for line in needless::fresh(events, since, STEP) {
        let v: Value = serde_json::from_str(&line).unwrap_or_default();
        let to = v["t1"].as_str().and_then(karo_os::iso::parse);
        let Some(to) = to.filter(|t| {
            *t > since && builders(v["clone"].as_str().unwrap_or("")) && v["task"].is_string()
        }) else {
            continue;
        };
        let count = |k: &str| v[k].as_u64().unwrap_or(0);
        hits += count("hits");
        asked += count("hits") + count("misses");
        last = last.max(to);
    }
    if asked < ASKED || hits * 100 >= asked * SHARE {
        return None;
    }
    let said = format!("{hits} of the {asked} crates that builders' runs asked the shared compiler cache for were served, from {} to {}", super::stamp(since), super::stamp(last));
    let own = Filing {
        key: format!("{KIND} {}", super::stamp(last)),
        mark: KIND.to_owned(),
        title: "the shared compiler cache serves builders' trees little of what their tasks did not change"
            .to_owned(),
        note: said.clone(),
        asks: "What parts the trees' libraries is found and mended. The counts are the `hits` and `misses` of the event logs' `Phase` rows with step `shared-build`. Find the lowest crate whose \
               `.rmeta` under `~/.cache/l7r-cargo-target/<tree>/debug/deps/` differs between two trees of one base: its `.d` file names what \
               it read, its last lines the variables compiled in. The commit that began it is one of the hour in which the share fell. Mend \
               that and every other crate that shares the cause."
            .to_owned(),
        ..Filing::default()
    };
    Some(Finding {
        kind: KIND,
        line: format!("watchdog: {said} - promotion's runner files it"),
        evidence: filing::with(json!({"to": last, "hits": hits, "asked": asked}), &[own]),
    })
}

#[cfg(test)]
mod tests;
