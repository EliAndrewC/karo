// The step's ask of a batch awaiting its fix-up, its order walked on scripted outcomes: no git, no `make`.

use super::*;

// The calls asked of a batch awaiting its fix-up, each answered `true` where `yes` names it, and the step's end.
fn walk(yes: &[Do]) -> (Vec<Do>, bool) {
    let mut asked = Vec::new();
    let end = drive(&true, next, |a| {
        asked.push(a);
        Ok((a, yes.contains(&a)))
    });
    (asked, end.unwrap())
}

const FIRST: [Do; 3] = [Do::Adopt, Do::Held, Do::Brief];

// The calls of [`FIRST`], then `rest`.
fn then(rest: &[Do]) -> Vec<Do> {
    [&FIRST[..], rest].concat()
}

#[test]
fn a_batch_that_awaits_no_fix_up_is_passed_by() {
    assert_eq!(next(&false, &[]), Action::End(false));
}

#[test]
fn an_attempt_a_killed_runner_left_adopted_is_the_step_s_turn() {
    assert_eq!(walk(&[Do::Adopt]), (vec![Do::Adopt], true));
}

#[test]
fn a_batch_still_waiting_is_never_run_and_said_again_past_the_ceiling() {
    let waits = [Do::Waits];
    let rest = [Do::Waits, Do::Supersede, Do::Reowe];
    assert_eq!(walk(&waits), (then(&rest), false));
}

#[test]
fn a_waiting_batch_main_holds_whole_ends_superseded_and_is_the_step_s_turn() {
    let held = [Do::Waits, Do::Supersede];
    assert_eq!(walk(&held), (then(&held), true));
}

#[test]
fn an_arrived_commit_runs_the_batch_at_once() {
    let ran = walk(&[]);
    assert_eq!(ran, (then(&[Do::Waits, Do::Run]), true));
}

#[test]
fn a_head_start_still_held_briefs_no_builder() {
    let (asked, _) = walk(&[Do::Held]);
    assert!(!asked.contains(&Do::Brief));
    assert_eq!(asked[1..3], [Do::Held, Do::Waits]);
}
