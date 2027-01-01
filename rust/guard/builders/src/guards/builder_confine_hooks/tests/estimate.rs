// A builder's estimate of a suite is refused with the command that only reads; that command, a dry run, a mention and the session's own
// estimate pass.

use serde_json::json;

use super::super::estimate::{asked, refusal as text};
use super::{refusal, world};

// Catches an estimate that a builder starts, or one refused to the session, which makes it in the builder's tree.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
#[test]
fn a_builder_s_estimate_is_refused_and_the_session_s_passes() {
    let w = world("estimate", &["T06"], "");
    let cmd = format!(
        "cd {} && make expected-suites SUITE=discard-hooks",
        w.tree.display()
    );
    let said = w.bash(&cmd);
    let refused = refusal(&said).unwrap();
    assert!(
        refused.contains("`make expected-suites READ=\"discard-hooks\"`"),
        "{refused}"
    );
    let input = json!({ "command": cmd });
    // the main session, and an agent with no brief
    for who in ["", "a9"] {
        assert_eq!(refusal(&w.ask(who, "Bash", &input, &w.tree)), None, "{who}");
    }
    let bare = w.bash(&format!("{cmd}  # BUILDER_CONFINE_OK"));
    assert!(refusal(&bare).unwrap().contains("with no reason"));
    let reasoned = format!("{cmd}  # BUILDER_CONFINE_OK: a stand-in answers for claude");
    assert_eq!(refusal(&w.bash(&reasoned)), None);
    let reads = "make expected-suites READ=discard-hooks";
    assert_eq!(refusal(&w.bash(reads)), None);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
#[test]
fn an_estimate_is_known_by_what_it_runs() {
    for (cmd, suites) in [
        ("make expected-suites SUITE=\"a-hooks b.1\"", "a-hooks b.1"),
        ("SUITE=a timeout 9 make expected-suites", "a"),
        ("make expected-suites; make expected-suites SUITE=b", "b"),
        ("make expected-suites SUITE=new", "new"),
        (
            "bash tests/hooks/expected-suites.sh ask a b.1 | tail",
            "a b.1",
        ),
        ("cd x && ./tests/hooks/expected-suites.sh ask", ""),
    ] {
        assert_eq!(asked(cmd).as_deref(), Some(suites), "{cmd}");
    }
    for cmd in [
        "make expected-suites",
        "make expected-suites SUITE=",
        "make expected-suites READ=a",
        "make expected-suites SUITE=a READ=a",
        "make -n expected-suites SUITE=a",
        "make suite-lines SUITE=a",
        "bash tests/hooks/expected-suites.sh table a",
        "echo 'make expected-suites SUITE=a'",
        "grep -n 'expected-suites.sh ask' docs/x.md",
    ] {
        assert_eq!(asked(cmd), None, "{cmd}");
    }
}

// Catches a refusal that names a command the recipe does not take for a reading.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
#[test]
fn the_command_named_only_reads() {
    assert!(text("new").contains("To read it: `make expected-suites`."));
    assert!(text("").contains("To read it: `make expected-suites`."));
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let recipes = karo_text::makefile::text(std::path::Path::new(at)).unwrap();
    assert!(recipes.contains("expected-suites.sh\" $(if $(READ),table $(READ),$(if $(SUITE),ask "));
}
