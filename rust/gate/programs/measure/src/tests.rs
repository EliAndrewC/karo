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
