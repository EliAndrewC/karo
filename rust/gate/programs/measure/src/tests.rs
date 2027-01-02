// Every verb the program names reaches its arm, a word it does not know refused by its crate; another area's verb has none.

use std::ffi::OsStr;
use std::path::Path;

use super::{arm, cli, command, dispatch, VERBS};

#[test]
fn every_verb_named_reaches_its_command_and_no_other() {
    let _none = karo_gate_core::ci::fixtures::no_repo("program-verbs");
    for verb in VERBS {
        assert!(arm(verb).is_some(), "{verb}");
        let r = cli(&[(*verb).to_owned(), "--no-such-word".to_owned()]);
        assert_ne!(r.code, 0, "{verb}: {}", r.stderr);
    }
    for other in ["lane", "land", "plan", "x"] {
        assert!(arm(other).is_none(), "{other}");
    }
    assert!(dispatch(&[]).is_none());
    assert_eq!(
        cli(&["lane".to_owned()]).stderr,
        format!("{}: no subcommand lane\n", super::NAME)
    );
}

// Catches the runner's `make process-review KEEP=1` reaching the `make pace JUDGE=` of a report, which would then run as the look that is kept,
// refuse its words and lose the report.
// Asserts PROCESS_REVIEWED_DAILY.one_judge_a_figure.
#[test]
fn a_report_s_own_make_is_told_no_setting_of_the_make_it_runs_under() {
    let c = command("make", &["-s", "pace"], Path::new("/"));
    for v in ["KEEP", "MAKEFLAGS"] {
        let held = c
            .get_envs()
            .any(|(k, to)| k == OsStr::new(v) && to.is_none());
        assert!(held, "{v}");
    }
}

// Catches a report whose own command line is not reached, or that runs on a word it does not know.
// SLOW: asks each report of a scratch home with a word none takes
#[test]
fn every_report_refuses_a_word_it_does_not_know() {
    let dir = karo_gate_core::ci::fixtures::no_repo("program-reports");
    karo_text::env::set("HOME", dir.path().to_str().unwrap());
    for word in [
        "pace",
        "process-review",
        "week-usage",
        "busy-spend",
        "token-spend",
        "throttle-spend",
        "ttt",
        "format-repeats",
        "promotion-report",
        "validation-report",
        "step-times",
    ] {
        let words = ["measure", word, "--no-such-word"].map(str::to_owned);
        assert_ne!(cli(&words).code, 0, "{word}");
    }
}

// Catches `make` or `git` asked somewhere other than the tree, or a refusal told with no reason.
// SLOW: starts `make` and `git` once each
#[test]
fn a_report_asks_make_and_git_in_its_tree() {
    let dir = karo_gate_core::ci::fixtures::no_repo("program-places");
    let tree = dir.path().to_path_buf();
    let (made, refused) = super::reviewing(tree.clone(), |p| {
        ((p.make)(&["--version"]), (p.git)(&["no-such-command"]))
    });
    assert!(made.unwrap().contains("Make"));
    assert!(!refused.unwrap_err().is_empty());
    let git = super::stepping(tree.clone(), |p| (p.git)(&["--version"]));
    assert!(git.unwrap().starts_with("git version"));
    let missing = super::asked(&tree, "/no/such/program", &[]);
    assert!(missing.unwrap_err().starts_with("/no/such/program: "));
    assert_eq!(super::last_said("\n \n"), "it said nothing");
}
