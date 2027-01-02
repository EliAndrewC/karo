// A builder's terminal capture is refused unless it is bounded in time, in what it writes and in what it is fed; a bounded one, a mention
// and the main session's own pass.

use serde_json::json;

use super::super::capture::{unbounded, Unbounded};
use super::{refusal, world};

// The command that took 4.7 GB, as it was typed.
const RAN_AWAY: &str = "cd /tmp && (env -u CLAUDE_JOB_DIR -u CLAUDECODE TERM=xterm script -qfc \"claude attach e2d96d1a\" /tmp/470-t06-attach.typescript < /dev/zero > /dev/null 2>&1 &) ; sleep 4";

#[expect(
    clippy::unnecessary_wraps,
    reason = "compared with what `unbounded` answers"
)]
fn lacks(time: bool, size: bool, input: bool) -> Option<Unbounded> {
    Some(Unbounded { time, size, input })
}

// Catches the capture that filled the containers' memory let through, its refusal naming no bounded form, or that form refused in turn.
// Asserts BUILDER_MEMORY_WARNED.endless_capture_refused.
#[test]
fn a_builder_s_unbounded_capture_is_refused_naming_forms_that_pass() {
    let w = world("capture", &["T06"], "");
    let said = w.bash(RAN_AWAY);
    let text = refusal(&said).unwrap();
    for part in ["no `timeout`", "no limit on", "never ends"] {
        assert!(text.contains(part), "{text}");
    }
    let form = text.split('`').find(|s| s.starts_with("sleep 20 |"));
    let typed = form
        .unwrap()
        .replace("<command>", "claude attach e2d96d1a")
        .replace("<file>", "/tmp/470-t06-screen");
    assert_eq!(refusal(&w.bash(&typed)), None, "{typed}");
    let input = json!({ "command": RAN_AWAY });
    // the main session, and an agent with no brief
    for who in ["", "a9"] {
        assert_eq!(refusal(&w.ask(who, "Bash", &input, &w.tree)), None, "{who}");
    }
    let bare = w.bash(&format!("{RAN_AWAY}  # BUILDER_CONFINE_OK"));
    assert!(refusal(&bare).unwrap().contains("with no reason"));
    let reasoned = format!("{RAN_AWAY}  # BUILDER_CONFINE_OK: a stand-in answers for claude");
    assert_eq!(refusal(&w.bash(&reasoned)), None);
}

// Catches a capture that lacks one bound alone: the input most of all, which neither a timeout nor a thrown-away output bounds.
// Asserts BUILDER_MEMORY_WARNED.endless_capture_refused.
#[test]
fn each_missing_bound_is_found() {
    for (cmd, found) in [
        (RAN_AWAY, lacks(true, true, true)),
        ("script", lacks(true, true, false)),
        ("claude attach x", lacks(true, true, false)),
        ("ls; claude attach x > /dev/null", lacks(true, false, false)),
        (
            "timeout 9 claude attach x > f 2> /dev/null",
            lacks(false, true, false),
        ),
        (
            "timeout 9 claude attach x | tail -5",
            lacks(false, true, false),
        ),
        (
            "timeout 0 claude attach x &> /dev/null",
            lacks(true, false, false),
        ),
        (
            "timeout 9 claude attach x </dev/zero >/dev/null",
            lacks(false, false, true),
        ),
        (
            "timeout 9 script -qc top /dev/null > /dev/null < /dev/zero",
            lacks(false, false, true),
        ),
        ("yes | timeout 9 script -o 1M f", lacks(false, false, true)),
        (
            "cat /dev/urandom | timeout 9 script -o 1M f",
            lacks(false, false, true),
        ),
        (
            "tr a b < /dev/zero | timeout 9 script -o 1M f",
            lacks(false, false, true),
        ),
        // its file is not its output, and its output not its file
        (
            "timeout 9 script -qc top f > /dev/null",
            lacks(false, true, false),
        ),
        (
            "timeout 9 script -qc top /dev/null",
            lacks(false, true, false),
        ),
        (
            "timeout 9 script -qc top > /dev/null",
            lacks(false, true, false),
        ),
        (
            "timeout 9 script -q --log-in=f /dev/null > /dev/null",
            lacks(false, true, false),
        ),
        (
            "timeout 9 script -T f /dev/null > /dev/null",
            lacks(false, true, false),
        ),
        ("/usr/bin/script -o 1M f", lacks(true, false, false)),
        // after a loop's or a condition's own words
        (
            "for i in 1 2; do claude attach x; sleep 5; done",
            lacks(true, true, false),
        ),
        (
            "while true; do script -qfc 'claude attach x' f < /dev/zero; done",
            lacks(true, true, true),
        ),
        (
            "if true; then timeout 9 script -qfc top /dev/null > /dev/null < /dev/zero; fi",
            lacks(false, false, true),
        ),
        (
            "if a; then b; elif claude attach x; then c; else d; fi",
            lacks(true, true, false),
        ),
        (
            "until ! script -o 1M f; do a; done",
            lacks(true, false, false),
        ),
        ("if a; then b; else script; fi", lacks(true, true, false)),
        ("f() { script; }; f", lacks(true, true, false)),
        // the first capture is bounded and the second is not
        (
            "timeout 9 script -o 1M f; script -o 1M f",
            lacks(true, false, false),
        ),
    ] {
        assert_eq!(unbounded(cmd), found, "{cmd}");
    }
}

// Catches a bounded capture, or a command that captures nothing, refused.
// Asserts BUILDER_MEMORY_WARNED.endless_capture_refused.
#[test]
fn a_bounded_capture_and_a_mention_pass() {
    for cmd in [
        "timeout -k 5 20s script -qfc 'claude attach x' -o 1M f < /dev/null",
        "timeout 20 script --output-limit=1M --quiet --command top f",
        "timeout 20 script -qo1M -E never f <<< q",
        "timeout 20 script -qfc top \"/dev/null\" 1>/dev/null 2>&1",
        "timeout 20 script -O /dev/null -c top | head -c 1M > f",
        // `script` ends with the command it runs
        "script -qfc 'timeout 20 claude attach x' /dev/null > /dev/null",
        "timeout $T claude attach x | head --bytes=1M",
        "while true; do timeout 9 script -o 1M f; done",
        "script --version",
        "script --help",
        "script -V",
        "claude attach --help",
        "claude agents; echo attach",
        "echo 'script -qfc top f'",
        "grep -rn 'claude attach' docs",
        "./script f",
        "git commit -m 'a<b: script'",
        "T=script",
        "script 'unclosed",
    ] {
        assert_eq!(unbounded(cmd), None, "{cmd}");
    }
}
