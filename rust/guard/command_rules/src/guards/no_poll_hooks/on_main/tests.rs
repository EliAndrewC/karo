// A wait loop on main, through the whole no-poll judge.

use super::super::waiter::tests::run;
use super::LOOP_ON_MAIN;
use karo_hooks::protocol::Answer;

fn refusal(cmd: &str) -> String {
    match &run(cmd, true)[..] {
        [Answer::Refuse(text)] => text.clone(),
        _ => String::new(),
    }
}

// Would catch a loop on main passed by the reason that permits its polling, or by its watching a file.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn a_loop_that_waits_for_main_is_refused_with_the_wait_on_develop() {
    for cmd in [
        "until git merge-base --is-ancestor abc1234 origin/main; do sleep 30; done",
        "until git merge-base --is-ancestor abc1234 origin/main; do sleep 30; done # POLL_OK: the push is remote",
        "until git merge-base --is-ancestor abc1234 main; do sleep 30; done",
        "while true; do git fetch -q origin main; git log -1 FETCH_HEAD; sleep 30; done",
        "until grep -q abc1234 .git/refs/remotes/origin/main; do sleep 30; done",
        "until git log main --oneline | grep -q S3071; do sleep 60; done",
        "until git log --oneline main | grep -q S3071; do sleep 60; done",
        "until git show main:specs/a.md 2>&1 | grep -q x; do sleep 60; done",
        "until git log -1 abc1234..main | grep -q x; do sleep 60; done",
        "until git branch --contains abc1234 2>&1 | grep -qw main; do sleep 60; done",
        "until git -C /karo branch --contains abc1234 | grep -qw 'main'; do sleep 60; done",
        "until git --no-pager branch --contains abc1234 | grep -qw main; do sleep 30; done",
        "until git --no-pager -C /karo branch -a | grep -qw main; do sleep 30; done",
        "until git grep -q x main; do sleep 60; done",
        "bash -c 'until [ \"$(git rev-parse main)\" = x ]; do sleep 5; done'",
    ] {
        let said = refusal(cmd);
        let (form, past) = (said.find("on-develop:"), said.find("MAIN_OK="));
        assert!(form.is_some() && form < past, "{cmd}: {said}");
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn a_loop_on_main_passes_on_its_reason_and_a_loop_on_another_branch_is_not_its_matter() {
    let own = |cmd: &str| refusal(cmd).contains("waits on main");
    let on = "until git merge-base --is-ancestor abc1234 origin/main; do sleep 30; done";
    // the other rules still ask their own reason
    let reason = format!("{on} # MAIN_OK: the push itself is awaited");
    assert!(!own(&reason) && refusal(&reason).contains("busy-wait"));
    let both = format!("{reason}; POLL_OK: the remote is no file");
    assert_eq!(refusal(&both), "");
    assert!(refusal(&format!("{on} # MAIN_OK")).contains("MAIN_OK with no reason"));
    let develop = "until git merge-base --is-ancestor abc1234 develop; do sleep 30; done";
    assert!(!own(develop));
    assert!(!own("for r in origin/main develop; do git log -1 $r; done"));
    // each other form is asked of the pattern that the judge goes by, not of every rule of its page
    for cmd in [
        develop,
        "until grep -q x /tmp/a.log; do sleep 30; done; git log -1 origin/main",
        "until grep -q x /tmp/origin/main-lane.log; do sleep 30; done",
        "until tail -1 main.log | grep -q x; do sleep 30; done",
        "until git log develop | grep -q x; do sleep 30; done",
        "until git log develop --oneline | grep -q 'fix main'; do sleep 30; done",
        "until git log develop -- src/main.rs | grep -q x; do sleep 30; done",
        "until git log main-x | grep -q x; do sleep 30; done",
        "until git -C /karo/main/x log develop | grep -q x; do sleep 30; done",
        "until git branch --contains abc1234 | grep -q develop || test -e main; do sleep 30; done",
    ] {
        assert!(!LOOP_ON_MAIN.is_match(cmd), "{cmd}");
    }
}
