// A hook is slow by its own expected time: the same seconds are slow for one and in time for another.

use karo_os::tempdir::TempDir;

use super::super::bars::Bars;
use super::super::OUTSIDE;
use super::{bars, calls, check_by, row, row_of, stamp, SLOW_S, T};
use serde_json::json;

// Four runs of `event` whose rows are `steps`, as the watchdog says them by `own`.
fn said(event: &str, steps: &[(&str, f64)], own: &[(&str, f64)]) -> String {
    let d = TempDir::new("watchdog-hooks-bars");
    calls(&d, 4, T, (event, ""));
    let one = |i: u32| -> String {
        let at = T + f64::from(i);
        let all = steps.iter().map(|(g, s)| row(at, event, g, *s));
        all.collect()
    };
    let rows: String = (0..4).map(one).collect();
    let found = check_by(&d, (&rows, &[]), T + 30.0, &bars(own));
    found.map(|f| f.line).unwrap_or_default()
}

// Would catch a guard of a tenth of a second that takes 1.5 and is never said, being under 3 s, and a guard expected to take long said for it.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_guard_is_slow_past_its_own_bar() {
    let own = [("quick-hooks", 0.1), ("long-hooks", 2.0)];
    let line = said("PreToolUse", &[("quick-hooks", 1.5)], &own);
    let want = "PreToolUse quick-hooks, past 1.1 s, is slow in 4 of 4 run(s)";
    assert!(line.contains(want) && line.contains(": 1.5 s"), "{line}");
    // three times over and no second more, and the same seconds of one expected to take longer or with no estimate
    for (guard, secs) in [("quick-hooks", 1.05), ("long-hooks", 2.9), ("x-hooks", 2.9)] {
        assert_eq!(said("PreToolUse", &[(guard, secs)], &own), "");
    }
}

// Would catch a slow guard that hides behind a slower one in time, which 65 runs of the three days to 2027-01-01 did, and one blamed for the
// seconds of the others or for those it waited on purpose.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn a_slow_guard_is_named_beside_a_slower_one_in_time() {
    let own = [("quick-hooks", 0.1)];
    let both = [
        ("x-hooks", 1.5),
        ("quick-hooks", 1.3),
        ("quick-hooks/git", 1.0),
    ];
    let line = said("PreToolUse", &both, &own);
    let want = "PreToolUse quick-hooks/git, past 1.1 s, is slow in 4 of 4 run(s)";
    assert!(line.contains(want) && line.contains(": 1.3 s"), "{line}");
    let waits = [("quick-hooks", 41.0), ("quick-hooks/waited", 40.5)];
    assert_eq!(said("PostToolUse", &waits, &own), "");
}

// A whole event goes by its own estimate, and one prompt of ten times that is said at its first run. Another program's hook does not go by it.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn an_event_and_a_prompt_are_slow_by_their_own_time() {
    let own = [("Stop", 0.7), ("UserPromptSubmit", 0.7)];
    let whole = |secs: f64| [("a-hooks", 0.9), ("(all)", secs)];
    assert_eq!(said("Stop", &whole(2.0), &own), "");
    assert!(said("Stop", &whole(2.2), &own).contains("Stop a-hooks, past 2.1 s,"));
    let d = TempDir::new("watchdog-hooks-bars-felt");
    let one = |secs: f64| {
        let rows = row_of((T, "UserPromptSubmit", ""), "(all)", secs, "s");
        check_by(&d, (&rows, &[]), T + 30.0, &bars(&own)).is_some()
    };
    assert!(!one(6.9));
    let d = TempDir::new("watchdog-hooks-bars-told");
    let told = |command: &str| {
        let one = |i: u32| json!({"timestamp": stamp(T + f64::from(i)), "sessionId": "s", "attachment": {"hookEvent": "Stop", "command": command, "durationMs": 2_500}});
        let lines: Vec<_> = (0..4).map(one).collect();
        let f = check_by(&d, ("", &lines), T + 30.0, &bars(&own));
        f.map(|f| f.line).unwrap_or_default()
    };
    assert_eq!(told("bash tab-title.sh"), "");
    let _ = std::fs::remove_file(d.join("karo-lane/slow-hooks.json"));
    let line = told("/hooks/karo-hook Stop");
    assert!(
        line.contains(&format!("Stop {OUTSIDE}, past 2.1 s,")),
        "{line}"
    );
    let d = TempDir::new("watchdog-hooks-bars-long");
    let rows = row_of((T, "UserPromptSubmit", ""), "(all)", 7.1, "s");
    assert!(check_by(&d, (&rows, &[]), T + 30.0, &bars(&own)).is_some());
}

// Would catch the estimates' rows renamed, which would leave every hook to the flat figure unseen.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn the_tracked_estimates_are_the_bars() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let got = Bars::read(root.ancestors().nth(4).unwrap(), SLOW_S);
    for hook in ["Stop", "UserPromptSubmit", "event-log-hooks"] {
        assert!(got.own.contains_key(hook), "{hook}");
    }
    assert!(got.own.keys().all(|k| !k.contains(':')));
    assert_eq!(Bars::read(&TempDir::new("bars-none"), SLOW_S), bars(&[]));
}

// Would catch two guards both past their bars told as the lesser of them.
// Asserts STOP_HOOKS_TIME_BUDGET.slow_hook_said.
#[test]
fn of_two_guards_past_their_bars_the_slower_is_named() {
    let own = [("quick-hooks", 0.1), ("y-hooks", 0.1)];
    let line = said(
        "PreToolUse",
        &[("quick-hooks", 1.2), ("y-hooks", 1.4)],
        &own,
    );
    assert!(line.contains("PreToolUse y-hooks, past 1.1 s"), "{line}");
}
