// The wait on a workflow, by the headless session that launched it, and the procedure that tells it to.

use std::path::PathBuf;
use std::time::Duration;

use super::super::{await_reply, Form};

// A headless session's wait on the workflow it launched: owed while the output file is absent or empty, saved whole once the result is
// written, with no closing line asked of it. It would catch a result read as a transcript, which never ends the wait.
// Asserts NO_POLLING.workflow_waited_in_turn.
#[test]
fn a_workflows_result_ends_the_wait_and_an_empty_output_file_does_not() {
    let dir = karo_gate_core::ci::fixtures::scratch("wait-reply-workflow");
    let out = dir.path().join("w1.output");
    let reply = dir.path().join("result.json");
    let form = Form::named("workflow").expect("the workflow's form");
    let zero = Duration::ZERO;
    let (said_, code) = await_reply(&out, &reply, form, zero, zero).unwrap();
    assert_eq!(code, 3, "{said_}");
    std::fs::write(&out, "\n").unwrap();
    let (said_, code) = await_reply(&out, &reply, form, zero, zero).unwrap();
    assert_eq!(code, 3, "{said_}");
    assert!(said_.contains("run the same command again"), "{said_}");
    assert!(said_.contains("no notice wakes a headless"), "{said_}");
    assert!(!reply.exists());
    let result = "{\n  \"agentCount\": 25,\n  \"result\": \"check-wave: 4 replies\"\n}";
    std::fs::write(&out, result).unwrap();
    let (said_, code) = await_reply(&out, &reply, form, zero, zero).unwrap();
    assert_eq!(code, 0, "{said_}");
    let saved = std::fs::read_to_string(&reply).unwrap();
    assert_eq!(saved, format!("{result}\n"));
}
