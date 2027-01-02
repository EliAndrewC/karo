// The process slots step the builder count down: past `karo_base::pids::DOWN_FRAC` of `pids.max` at once, and an up held until they
// have stayed under it for `PIDS_UP_S`.

use serde_json::json;

use super::super::{decide_rule, seen, Deciding, Seen, Step};
use super::hist;

fn decide(h: &[Seen], count: usize, ceiling: usize) -> Option<Step> {
    decide_rule(h, count, ceiling, None, 10, Deciding::ALL)
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn process_slots_past_their_fraction_step_down_at_once_and_never_under_two() {
    let h = hist(10_000, 1300, |at| if at == 10_000 { 1500 } else { 300 });
    let step = decide(&h, 4, 4).unwrap();
    assert_eq!(step.to, 3);
    assert_eq!(
        step.why,
        "the container's process slots: 1500 of 2048 tasks in use (pids.current), over 0.7 of pids.max (1433)"
    );
    assert_eq!(decide(&h, 2, 4), None);
    // a ceiling of one: the floor is the ceiling
    assert_eq!(decide(&h, 1, 1), None);
    assert_eq!(decide(&[], 4, 4), None);
    // no limit read: never short, and no bar to a step up
    let bare = |i: u64| seen(&json!({"pids": {"current": 1900}}), 8_700 + i * 10);
    let unread: Vec<Seen> = (0..=130).map(bare).collect();
    assert_eq!(decide(&unread, 4, 4), None);
    let up = decide(&unread, 3, 4).unwrap();
    assert!(up.why.ends_with("(unread now)"), "{}", up.why);
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_count_steps_back_up_only_once_the_process_slots_have_stayed_under_their_line() {
    // over the line five minutes ago, under since: no up yet
    let h = hist(10_000, 1300, |at| if at == 9_700 { 1500 } else { 300 });
    assert_eq!(decide(&h, 3, 4), None);
    let h = hist(10_000, 1300, |at| if at == 9_300 { 1500 } else { 300 });
    let up = decide(&h, 3, 4).unwrap();
    assert_eq!(up.to, 4);
    assert_eq!(
        up.why,
        "process slots under 0.7 of pids.max for 10 min (300 of 2048 now)"
    );
    // a history that does not reach back to the window's start is not yet calm
    assert_eq!(decide(&hist(10_000, 580, |_| 300), 3, 4), None);
}
