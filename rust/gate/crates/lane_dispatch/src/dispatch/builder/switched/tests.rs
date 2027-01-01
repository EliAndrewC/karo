// A batch's fix-up builder whose API key ran out of credit, resumed on the next account.

use serde_json::json;

use crate::dispatch::account::refused::described::{keys, launched, refused};
use crate::dispatch::builder::{stranded, wake, FIELD};
use crate::dispatch::{stand, DISPATCH};
use crate::{log, moves};

// Catches a fix-up whose key ran out left to the session, or its new builder one no reader finds.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn a_fix_up_whose_key_ran_out_is_resumed_on_the_next_account() {
    let (t, common) = stand::repo("s3647-fixup");
    t.real_locks();
    let base = stand::git(t.path(), &["rev-parse", "HEAD"]);
    let (tree, proc) = (t.path().join("b5"), t.path().join("proc"));
    keys(t.path());
    let out = launched(&common, t.path(), (&tree, "lane-9"));
    let at = "2026-12-03T10:00:00Z";
    let start = |event: &str, fields: serde_json::Value| {
        log::append(&common, at, event, &fields).unwrap();
    };
    start("batch", json!({"batch": "lane-9", "changes": ["a"]}));
    start(
        "fixup",
        json!({"batch": "lane-9", "n": 1, "repair": "r7", "base": base, "ref": "refs/karo/batch/lane-9"}),
    );
    start(
        "owed",
        json!({"batch": "lane-9", "line": "mend it", "repair": "r7", "moved": true, "pid": 4242, "agent_log": out, FIELD: tree.to_string_lossy()}),
    );
    start(
        moves::MOVE,
        json!({"move": DISPATCH, "batch": "lane-9", "brief": "b", "agent_log": out}),
    );
    let env = crate::dispatch::account::refused::described::env(t.path());
    let all = || stranded(&common, &proc);
    // another end is left to the wake
    std::fs::write(&out, "STATE: NOT met\n").unwrap();
    assert!(super::resume(&common, &env, at, &all).is_empty());
    refused(
        t.path(),
        &tree,
        "billing_error",
        "Credit balance is too low",
    );
    // the step that is restarting its repair has its turn
    let turn = crate::dispatch::run::one_path::turn(&common, "r7", 0.0);
    assert!(super::resume(&common, &env, at, &all).is_empty());
    drop(turn);
    let made = super::resume(&common, &env, at, &all);
    assert_eq!(made.len(), 2, "{made:?}");
    assert_eq!(made[0]["line"], "mend it");
    assert!(made[0]["agent_log"] != out.as_str() && made[0]["moved"] == true);
    assert_eq!(made[1]["agent_log"], made[0]["agent_log"]);
    assert_eq!(
        (&made[1]["brief"], &made[1]["on"]),
        (&json!("b"), &json!("julie's API key"))
    );
    // it ended with no refusal of its own: a wake, as any stranded one
    assert!(super::resume(&common, &env, at, &all).is_empty());
    assert_eq!(wake(&common, at, &proc).len(), 1);
}

// One whose command is not on record is left to the wake.
// Asserts BUILDER_ACCOUNT_BY_KNOB.refused_key_resumed.
#[test]
fn a_fix_up_with_no_command_on_record_is_left_to_the_wake() {
    let (t, common) = stand::repo("s3647-fixup-old");
    let tree = t.path().join("b5");
    keys(t.path());
    let out = launched(&common, t.path(), (&tree, "lane-9"));
    std::fs::remove_file(crate::dispatch::alone::cmd_of(std::path::Path::new(&out))).unwrap();
    refused(t.path(), &tree, "billing_error", "");
    let env = crate::dispatch::account::refused::described::env(t.path());
    let all = || vec![json!({"repair": "r7", "agent_log": out})];
    assert!(super::resume(&common, &env, "2026-12-03T10:00:00Z", &all).is_empty());
}
