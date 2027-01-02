// A builder's long `make` asked for in the background, rewritten to the foreground.

use serde_json::{json, Value};

use super::{refusal, world, World};
use karo_hooks::protocol::Answer;

// The answers to agent `agent`'s Bash call of `cmd` with `run_in_background`.
fn background(w: &World, agent: &str, cmd: &str) -> Vec<Answer> {
    let input = json!({"command": cmd, "run_in_background": true, "description": "d"});
    w.ask(agent, "Bash", &input, &w.clone)
}

// A rewrite and its notice, or `Null` and no text where the answers are not that pair (so the caller's assert names them).
fn rewritten(a: &[Answer]) -> (Value, String) {
    let [Answer::Rewrite(v), Answer::Notice(n)] = a else {
        return (Value::Null, String::new());
    };
    (v.clone(), n.clone())
}

// The helper's own miss, tested so that the line it returns there is covered.
// Asserts PLAN_READ_BY_SECTION.direct_read_refused.
#[test]
fn rewritten_reads_no_pair_as_none() {
    assert_eq!(rewritten(&[]), (Value::Null, String::new()));
}

// Asserts CHECK_OUTLIVES_ITS_CALL.long_make_foreground.
#[test]
fn a_builder_s_long_make_in_the_background_is_run_in_the_foreground() {
    let w = world("background", &["T06"], "");
    let tree = w.tree.display();
    for target in [
        "crate-checks",
        "lint-fix",
        "builder-checks",
        "rust-test",
        "rust-recheck",
        "builder-done",
        "promotion-fix",
    ] {
        let cmd = format!(
            "cd {tree} && make {target} CRATE=rust/guard > {}/scratch/log 2>&1",
            w.base.display()
        );
        let said = background(&w, "a1", &cmd);
        let (ti, text) = rewritten(&said);
        assert!(!text.is_empty(), "{target}: {said:?}");
        // the same call, in the foreground at the harness's longest timeout
        assert_eq!(ti["command"], json!(cmd));
        assert_eq!(ti["run_in_background"], json!(false));
        assert_eq!(ti["timeout"], json!(600_000));
        assert_eq!(ti["description"], json!("d"));
        assert!(text.contains(&format!("`make {target}`")), "{text}");
        // a moved call is stopped 10 min later, so each is waited on by itself: a target the stand-in does not keep would be lost
        let again = text.contains(&format!("`timeout 170 make {target} <the same arguments>`"));
        assert!(again, "{text}");
    }
    let kept = |t: &&str| crate::guards::last_run_hooks::SLOW.contains(t);
    assert!(super::super::background::LONG.iter().all(kept));
}

// Asserts CHECK_OUTLIVES_ITS_CALL.long_make_foreground.
#[test]
fn a_background_call_the_rule_does_not_name_passes() {
    let w = world("bg-pass", &["T06"], "");
    let tree = w.tree.display();
    // another target, a mention, a foreground call
    assert!(background(&w, "a1", &format!("cd {tree} && make plan-section T=T06")).is_empty());
    assert!(background(&w, "a1", "echo 'make crate-checks CRATE=x'").is_empty());
    let fore = json!({"command": format!("cd {tree} && make crate-checks CRATE=rust/guard")});
    assert!(w.ask("a1", "Bash", &fore, &w.clone).is_empty());
    // the main session and an agent with no marker
    let cmd = format!("cd {tree} && make crate-checks CRATE=rust/guard");
    assert!(background(&w, "", &cmd).is_empty());
    assert!(background(&w, "a9", &cmd).is_empty());
}

// Asserts WHO_MAY_WRITE_WHERE.builder_confined.
#[test]
fn a_write_outside_its_tree_is_refused_before_the_background_rule() {
    let w = world("bg-write", &["T06"], "");
    let said = background(&w, "a1", "make crate-checks CRATE=rust/guard > notes.txt");
    assert!(refusal(&said).is_some(), "{said:?}");
}
