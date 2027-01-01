// A builder that `claude` could not start for want of its agent file.

use super::*;
use crate::dispatch::stderr_of;

// A builder started a second time, ended with `said` on its stderr and no report, and the sweep after it.
fn ended_saying(tag: &str, said: &str) -> Held {
    let h = held(tag, "");
    std::fs::remove_file(&h.report).unwrap();
    let out = h.t.path().join("2.log");
    log::append(
        &h.common,
        "2026-12-14T08:01:30Z",
        moves::MOVE,
        &json!({"move": ENDED, "task": h.name, "agent_log": "/a/1.log", "owes": true}),
    )
    .unwrap();
    std::fs::write(stderr_of(&out), said).unwrap();
    dispatch(&h, &out.to_string_lossy(), "2026-12-14T08:02:00Z");
    let _ = swept(&h);
    h
}

// Catches such a builder started again, which ends the same way at once, three times and then its reviewer (2026-12-31, S3351), and a line that
// names neither the fault nor its mend.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_builder_with_no_agent_file_is_told_as_that_and_not_started_again() {
    let h = ended_saying(
        "s3351-agentless",
        "a warning\n--agent 'builder' not found. Available agents: claude, Explore\n",
    );
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
    let line = woke(&h.common).join("\n");
    assert!(
        line.contains("has no agent file `.claude/agents/builder.md`"),
        "{line}"
    );
    assert!(
        line.contains("make builder-tree-release T=T16 F=477"),
        "{line}"
    );
    // the tree stays its task's, so that no pick starts it again
    assert_eq!(
        karo_text::builder_pool::read(&h.common)[0].holder(),
        "477 T16"
    );
    // one that ended the same way but for what it said is started again as ever
    let h = ended_saying("s3351-crash", "a crash\n");
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 3);
}
