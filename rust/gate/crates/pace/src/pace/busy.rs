// THE LOAD BESIDE A LOOK'S TIMES, read only while steps ran: a mean over every hour of a look takes in the idle ones, and told a reader that
// a slow evening was a quick one (2026-12-30: 18.3% of stall while the builders ran, 0.7% for the hours after). Since these hours: the steps
// of the tasks the look read, those begun earlier too, and promotion's. Before them: the steps of any pool tree and of promotion in the day
// before, those of the look's own tasks apart.

use std::path::Path;

use karo_lane_facts::machine_load::{self, ran::merged};

use super::lines::{Line, BACK_S};

fn hours(spans: &[(f64, f64)]) -> f64 {
    spans.iter().map(|(from, to)| to - from).sum::<f64>() / 3600.0
}

// The load of the look of `since` to `now` beside that of the day before, in words, with the hours each is read over. `lines` are all that the
// look read, `mine` those of its tasks.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
pub(super) fn beside<'a>(
    common: &Path,
    (lines, mine): (impl Iterator<Item = &'a Line>, &[&Line]),
    (since, now): (f64, f64),
) -> String {
    let is_mine = |l: &Line| mine.iter().any(|m| std::ptr::eq(*m, l));
    let (mut before, mut during) = (Vec::new(), Vec::new());
    for l in lines.filter(|l| l.in_pool() || l.in_promotion()) {
        if is_mine(l) || l.from >= since {
            during.push((l.from, l.to.min(now)));
        } else {
            before.push((l.from, l.to.min(since)));
        }
    }
    let (before, during) = (merged(before), merged(during));
    let first = during.first().map_or(since, |s| s.0.min(since));
    let of = |spans: &[(f64, f64)]| machine_load::over(common, spans);
    format!(
        "{} Both are read only while steps ran: now over the {:.1} h of the {:.1} h from {} in which these tasks and promotion built or ran them; before over the {:.1} h of the {:.0} h before these hours in which a pool tree or promotion did.",
        machine_load::compared(of(&before).as_ref(), of(&during).as_ref()),
        hours(&during),
        (now - first) / 3600.0,
        super::utc(first),
        hours(&before),
        BACK_S / 3600.0,
    )
}
