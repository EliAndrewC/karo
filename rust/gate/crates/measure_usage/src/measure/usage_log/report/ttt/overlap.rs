// WHAT RAN AT THE SAME TIME, by the times of the steps alone: the one rule by which the report of the tasks and that of the promotions
// (`super::super::promotions`) lay steps that overlapped in one group, so that no two of one level share a moment.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together

use std::collections::BTreeSet;

// The least seconds that two steps overlap to have run side by side: the log's times are of whole milliseconds, and a step's start is often
// one before the end of the step it came after.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
pub const OVERLAP: f64 = 0.005;

// The seconds by the clock that `spans` cover, a moment of several once.
pub fn by_clock(mut spans: Vec<(f64, f64)>) -> f64 {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut out, mut end) = (0.0, f64::MIN);
    for (a, b) in spans {
        out += (b - a.max(end)).max(0.0);
        end = b.max(end);
    }
    out
}

// The sets of what ran together, by `moments`, each the things on in one: two of one moment are of one set, and so are two that a third
// overlapped both.
pub fn together<T: Ord>(moments: impl IntoIterator<Item = BTreeSet<T>>) -> Vec<BTreeSet<T>> {
    let mut sets: Vec<BTreeSet<T>> = Vec::new();
    for mut one in moments {
        let (own, apart): (Vec<_>, Vec<_>) =
            sets.into_iter().partition(|set| !set.is_disjoint(&one));
        one.extend(own.into_iter().flatten());
        sets = apart;
        sets.push(one);
    }
    sets
}
