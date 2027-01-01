// What a push, a stop and a sync-in of `scripts/sync-with-main.sh` are to do, each choice on facts handed in. One test reads a feature's
// files, for which features a push asks after; the rest read nothing.

use karo_gate_core::ci::fixtures::{put, scratch};

use super::{answer, cli, hold, replaced, sync_in, Asked, Facts, Path, Reply, USAGE};

// The verb asked `words`, `input` on its stdin, from a directory that is no tree.
fn ask(words: &[&str], input: &str) -> Reply {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let nowhere = Path::new("/nonexistent");
    cli(&args, &mut input.as_bytes(), nowhere, &|_| String::new())
}

// The words answered to `words`, exit 0.
fn words(asked: &[&str]) -> String {
    let said = ask(asked, "");
    assert_eq!(said.code, 0, "{asked:?}: {}", said.stderr);
    said.stdout.trim_end().replace('\n', " ")
}

fn feature(dir: &str, held: &[&str], closed: bool) -> Asked {
    Asked {
        dir: dir.to_owned(),
        held: Ok(held.iter().map(|l| (*l).to_owned()).collect()),
        closed,
    }
}

const X: &str = "specs/open/features/140-x";
const Y: &str = "specs/open/features/150-y";

// Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
// Asserts LANDING_TAKES_FINISHED_WORK.spec_claim_passes.
// Would catch a started task's work landing beside another change, and a claim, a closed feature or an untouched one refused.
#[test]
fn a_push_is_held_by_a_started_task_unless_it_is_that_feature_s_directory_alone() {
    let (spec, both) = (format!("{X}/spec.md\n"), format!("{X}/spec.md\nnote.md\n"));
    let holds = || feature(X, &["T01 open"], false);
    let free = [
        (vec![], both.as_str()),
        (vec![feature(X, &[], false)], &both),
        (vec![feature(X, &["T01 open"], true)], &both),
    ];
    for (asked, delta) in free {
        assert_eq!(hold(&asked, delta).stdout, "free\n");
    }
    // the directory alone, and a push of no change at all
    for delta in [spec.as_str(), "\n"] {
        let said = hold(&[holds(), feature(Y, &[], false)], delta);
        assert_eq!(said.code, 0);
        assert_eq!(said.stdout, format!("claim\nsync-with-main: feature {X} is in progress - this push is its specs/ directory alone (the claim), allowed\n"));
    }
    let said = hold(&[holds()], &both);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    for part in [
        format!("REFUSED: feature {X} has a task IN PROGRESS"),
        format!("  {X} holds: T01 open\n"),
        "this delta also touches:\n  note.md\nHand the task in with `make builder-done".to_owned(),
    ] {
        assert!(said.stderr.contains(&part), "{}", said.stderr);
    }
    assert!(!said.stderr.contains("spec.md"), "{}", said.stderr);
    // a directory whose name only begins the same is no part of it
    assert_eq!(hold(&[holds()], &format!("{X}-more/spec.md\n")).code, 1);
}

// Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
// Would catch a claim of two features let by, and a hold that could not be read taken for none.
#[test]
fn two_features_in_progress_are_refused_and_an_unreadable_hold_holds() {
    let unread = Asked {
        dir: Y.to_owned(),
        held: Err("the mark is no object".to_owned()),
        closed: false,
    };
    let delta = format!("{X}/spec.md\n{Y}/spec.md\n");
    let said = hold(&[feature(X, &["T01 open"], false), unread], &delta);
    assert_eq!(said.code, 1);
    for part in [
        format!("feature {X} {Y} has"),
        format!("  {Y} holds: the mark is no object\n"),
    ] {
        assert!(said.stderr.contains(&part), "{}", said.stderr);
    }
}

// Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
// Would catch a push that asks every open feature, or that passes over the one the pointer names or a status line that closes one.
#[test]
fn a_push_asks_after_the_features_it_touches_and_the_one_the_pointer_names() {
    let root = scratch("sync-plan-asked");
    for (dir, status) in [(X, "Done (2026-10-08): landed"), (Y, "Implemented, mostly")] {
        put(
            &root,
            &format!("{dir}/spec.md"),
            &format!("# x\n\n**Status**: {status}\n"),
        );
    }
    let asked = |delta: &str| -> Vec<(String, bool)> {
        let all = super::asked(&root, delta, &|_| String::new());
        all.into_iter().map(|a| (a.dir, a.closed)).collect()
    };
    let (x, y) = ((X.to_owned(), true), (Y.to_owned(), false));
    assert_eq!(asked("note.md\n"), []);
    assert_eq!(asked(&format!("{X}/a\n{X}/b\nnote.md\n")), [x.clone()]);
    // the pointer named, its feature in no change; and a pointer that names none
    let pointer = karo_os::tooling_home::pointer(&root);
    let pointer = pointer.strip_prefix(&*root).unwrap().to_str().unwrap();
    put(
        &root,
        pointer,
        &format!("{{\"feature_directory\": \"{Y}/\"}}"),
    );
    assert_eq!(asked("note.md\n"), [y.clone()]);
    assert_eq!(asked(&format!("{X}/a\n{Y}/a\n")), [x, y]);
    put(&root, pointer, "{}");
    assert_eq!(asked("note.md\n"), []);
    // the whole question, on a tree where no task is started
    let args = ["hold".to_owned()];
    let said = cli(&args, &mut format!("{Y}/a\n").as_bytes(), &root, &|_| {
        String::new()
    });
    assert_eq!(said, answer(&["free"], String::new()));
}

// Asserts PAID_CI_RUN_CONDITIONS.route_by_delta.
// Asserts PAID_CI_RUN_CONDITIONS.undecided_refused.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
// Would catch an unknown route read as the free one, the fixture's seam heard in a real tree, and the cohort's gate asked of a push that
// changes no map or left out of one that does.
#[test]
fn the_route_is_what_make_says_and_only_the_gated_one_owes_the_cohort_s_gate() {
    let gates = ["always=entry-gate claims-gate", "gated=cohort-gate"];
    let on = |facts: &[&str]| ask(&[&["route"], facts, &gates[..]].concat(), "");
    for (facts, want) in [
        (
            vec!["makefile=yes", "said=DIRECT"],
            "DIRECT\nentry-gate\nclaims-gate\n",
        ),
        (
            vec!["makefile=yes", "said=GATED", "asked=DIRECT"],
            "GATED\nentry-gate\nclaims-gate\ncohort-gate\n",
        ),
        (vec![], "DIRECT\nentry-gate\nclaims-gate\n"),
        (
            vec!["asked=GATED"],
            "GATED\nentry-gate\nclaims-gate\ncohort-gate\n",
        ),
    ] {
        assert_eq!(on(&facts).stdout, want, "{facts:?}");
    }
    for (said, named) in [("said=GATED-LOCAL", "GATED-LOCAL"), ("said=", "nothing")] {
        let no = on(&["makefile=yes", said, "asked=DIRECT"]);
        assert_eq!((no.code, no.stdout.as_str()), (1, ""));
        let want = format!(
            "could not decide the route ('make ci-status ROUTE=1' said '{named}') - not pushing"
        );
        assert!(no.stderr.contains(&want), "{}", no.stderr);
    }
    // a project with no gate of its own
    assert_eq!(words(&["route", "makefile=yes", "said=GATED"]), "GATED");
}

// Asserts UNLANDED_WORK_BACKED_UP.deleted_once_on_main.
// Asserts UNLANDED_WORK_BACKED_UP.fast_forward_only.
// Would catch a backup deleted that holds work main lacks, one forced over another's commits, and one pushed again at HEAD.
#[test]
fn a_stop_pushes_the_backup_deletes_it_or_leaves_it() {
    let stop = |facts: &[&str]| {
        let given = ["stop", "root=/t", "branch=backup/c", "head=h1"];
        ask(&[&given[..], facts].concat(), "")
    };
    for (facts, want) in [
        (vec![], "push"),
        (vec!["tip=h0", "tip-behind=yes"], "push"),
        (vec!["tip=h1", "tip-behind=yes"], "leave"),
        (vec!["landed=yes"], "leave"),
        (vec!["landed=yes", "tip=h0", "tip-landed=yes"], "delete"),
    ] {
        let said = stop(&facts);
        let got = (said.stdout.trim_end(), said.stderr.as_str());
        assert_eq!(got, (want, ""), "{facts:?}");
    }
    let kept = stop(&["landed=yes", "tip=h9"]);
    assert_eq!(kept.stdout, "leave\n");
    assert!(kept
        .stderr
        .contains("backup/c on GitHub holds commits main lacks - kept"));
    let diverged = stop(&["tip=h9"]);
    assert_eq!(diverged.stdout, "leave\n");
    assert!(diverged
        .stderr
        .contains("HEAD is NOT backed up - backup/c on GitHub holds commits HEAD lacks"));
    assert!(diverged.stderr.ends_with("\n  git -C /t fetch origin refs/heads/backup/c && git -C /t merge --no-edit FETCH_HEAD && git -C /t push origin HEAD:refs/heads/backup/c\n"));
}

// Asserts SYNC_IN_LOCK_BOUNDED.staged_tree_takes_develop.
// Asserts SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded.
// Asserts SYNC_IN_LOCK_BOUNDED.checkout_follows_develop.
// Would catch GitHub main merged into the coordinator's tree, develop into another, and a hook's run that asks GitHub with no bound.
#[test]
fn a_sync_in_takes_develop_in_the_coordinator_s_tree_alone_and_a_hook_waits_for_no_one() {
    for (hook, develop, coordinator, want) in [
        (false, false, true, "waited refreshed pull no"),
        (false, false, false, "waited refreshed pull no"),
        (true, false, true, "bounded local merge no"),
        (false, true, true, "waited follows none yes"),
        (true, true, true, "no follows none yes"),
        (false, true, false, "waited follows pull no"),
        (true, true, false, "bounded follows merge no"),
    ] {
        let yes = |on| if on { "yes" } else { "" };
        let facts = Facts(vec![("hook", yes(hook)), ("develop", yes(develop))]);
        let said = sync_in(&facts, coordinator).stdout;
        let got = said.trim_end().replace('\n', " ");
        assert_eq!(got, want, "{hook} {develop} {coordinator}");
    }
    // a directory in no tree is nobody's coordinator's
    assert_eq!(words(&["in", "develop=yes"]), "waited follows pull no");
}

// Asserts SYNC_IN_LOCK_BOUNDED.checkout_moved_clean.
// Asserts SYNC_IN_LOCK_BOUNDED.diverged_checkout_stops.
// Would catch a main checkout moved over someone's work in it, or off a commit made there by hand.
#[test]
fn the_main_checkout_is_moved_only_where_nothing_in_it_would_be_lost() {
    let behind = ["follow", "at=a", "want=b"];
    for (facts, want) in [
        (vec![], "move"),
        (
            vec!["dirty= M f; M g"],
            "held its tracked files are changed:  M f; M g",
        ),
        (
            vec!["lock=yes"],
            "held a git command is at work in it (index.lock)",
        ),
        (
            vec!["dirty=M f", "lock=yes"],
            "held its tracked files are changed: M f",
        ),
        (
            vec!["stray=carries abc x\nmore", "dirty=M f"],
            "held carries abc x",
        ),
    ] {
        assert_eq!(words(&[&behind[..], &facts].concat()), want);
    }
    // at develop already, work in it is nobody's concern; a stray commit still is
    assert_eq!(words(&["follow", "at=b", "want=b", "dirty=M f"]), "stand");
    assert_eq!(words(&["follow", "at=b", "want=b", "stray=s"]), "held s");
}

// Asserts SYNC_IN_LOCK_BOUNDED.render_detached.
// Would catch a failed render written down as ok, and a runner that ends though the checkout or develop moved while it drew.
#[test]
fn a_render_is_done_only_when_it_passed_and_nothing_moved_since() {
    for (facts, want) in [
        (["code=0", "held=", "want=", "now=a", "tip=a"], "ok"),
        (["code=0", "held=", "want=a", "now=a", "tip=a"], "ok"),
        (["code=0", "held=", "want=b", "now=a", "tip=a"], "again"),
        (["code=0", "held=", "want=", "now=b", "tip=a"], "again"),
        (["code=0", "held=why", "want=b", "now=a", "tip=a"], "held"),
        (["code=2", "held=why", "want=", "now=a", "tip=a"], "failed"),
    ] {
        assert_eq!(words(&[&["next"], &facts[..]].concat()), want, "{facts:?}");
    }
}

// Asserts UNRELATED_HISTORY_REFUSED.unrelated_tree_refused.
// Would catch a commit the rewrite kept read as replaced, or a replaced one passed.
#[test]
fn a_commit_is_replaced_where_the_rewrite_gives_it_another_id() {
    let rows = "    old new\n    a1 b1\n    a2 a2\n    a3 b3\n";
    assert_eq!(replaced(rows, "c9\na3\na2\na1"), ["a3", "a1"]);
    for (ours, want) in [("c9\na3\na2\na1\n", "2\na3\n"), ("c9\na2\n", "0\n")] {
        assert_eq!(ask(&["replaced"], &format!("{rows}{ours}")).stdout, want);
    }
}

// Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
// Would catch a fact the script names and this build does not know passed over in silence.
#[test]
fn a_question_or_fact_not_known_is_a_usage_error() {
    for asked in [&[][..], &["push"], &["stop", "tipp=a"], &["next", "code"]] {
        let usage = super::refused(USAGE.to_owned(), 2);
        assert_eq!(ask(asked, ""), usage, "{asked:?}");
    }
    struct Broken;
    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("gone"))
        }
    }
    for question in ["hold", "replaced"] {
        let said = cli(&[question.to_owned()], &mut Broken, Path::new("/"), &|_| {
            String::new()
        });
        assert_eq!(
            (said.code, said.stderr.as_str()),
            (2, "karo-gate sync-plan: cannot read stdin: gone\n")
        );
    }
}
