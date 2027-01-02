// Would catch a builder at work in a tree the registry reads as free: a task the session holds (`make pool-hold`), its builder
// killed, was briefed again just before the tree's release by hand. A held task is never briefed again in its tree, and a resume
// and a release of one tree take the same lock.

use karo_gate_task_base::run_held::{briefing, briefing_path, SETS_ASIDE};
use karo_lane::pool_hold;

use super::super::git;
use super::*;
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::launch::BRIEFING_KNOB;

// The sweep of `h`, its release answered by the script `release` and kept in `ran`; every other command run as it stands. It waits
// `wait` seconds for a briefing lock (none: the runner's own wait).
fn swept_freeing(h: &Held, release: &str, wait: Option<&str>) -> String {
    let (shell, ran) = (h.t.path().join("shell"), h.t.path().join("ran"));
    let script = format!("#!/bin/sh\ncase \"$2\" in make\\ builder-tree-release*) echo \"$2\" >> '{}'; {release};; esac\nexec sh -c \"$2\"\n", ran.display());
    stand::script(&shell, &script);
    let stub = h.t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\ncat\n");
    let env = |k: &str| match k {
        PROGRAM => Some(stub.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        BRIEFING_KNOB => wait.map(str::to_owned),
        _ => None,
    };
    let proc = h.t.path().join("proc");
    let _ = sweep(&h.common, &env, "2026-12-14T09:00:00Z", &proc);
    std::fs::read_to_string(ran).unwrap_or_default()
}

// Describes the briefing lock of `h`'s task held by another command as the sweep asks it, and let go once that command has done `did`.
fn held_until(h: &Held, did: Did) {
    let (common, tree) = (h.common.clone(), h.tree.clone());
    h.t.held_lock(OTHERS, 1, move || did(&common, &tree));
}

// What a command does under the lock, given the common directory and the task's tree.
type Did = fn(&Path, &Path);

// The locks a sweep asks before the ended task's briefing lock.
const OTHERS: usize = 0;

const STATE: &str = "477 T16; NOT met: its context cap; nothing staged or committed";

fn hold(h: &Held, name: &str) {
    hold_in(&h.common, name);
}

fn hold_in(common: &Path, name: &str) {
    pool_hold::set(
        common,
        &[name.to_owned()],
        "waits for the GM",
        "2026-12-14T08:30:00Z",
    )
    .unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_is_not_briefed_again_its_tree_kept_and_its_end_says_so() {
    let repair = "477 T16 (repair r9)";
    for (tag, name, held) in [
        ("t49-held", "477 T16", "477 T16"),
        ("t49-held-repair", repair, "r9"),
    ] {
        let h = held_as(tag, STATE, name, "");
        hold(&h, held);
        let _ = swept(&h);
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{name}");
        let w = woke(&h.common);
        assert_eq!(w.len(), 1, "{w:?}");
        let said = format!("{held} is held (make pool-hold: waits for the GM)");
        assert!(
            w[0].contains(&said) && w[0].contains("its tree still held: it has changes"),
            "{}",
            w[0]
        );
        // its tree its task's still, its report where it was, and the hold standing
        assert!(!karo_text::builder_pool::read(&h.common)[0].free());
        assert!(h.report.is_file());
        assert_eq!(pool_hold::read(&h.common).len(), 1);
    }
    // a repair is held by its id alone, never by its task's name
    let h = held_as("t49-held-other", STATE, repair, "");
    hold(&h, "477 T16");
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_tree_freed_or_a_task_held_under_the_briefing_lock_is_not_resumed() {
    // what the command holding the lock did meanwhile, and what the end then says
    let cases: [(&str, Did, &str); 2] = [
        (
            "t49-freed",
            |common, tree| pool(common, tree, &[]),
            "is no longer its task's",
        ),
        (
            "t49-late-hold",
            |common, _| hold_in(common, "477 T16"),
            "477 T16 is held (make pool-hold",
        ),
    ];
    for (tag, did, why) in cases {
        let h = held(tag, STATE);
        held_until(&h, did);
        let _ = swept(&h);
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{tag}");
        let w = woke(&h.common);
        assert!(w.len() == 1 && w[0].contains(why), "{w:?}");
        assert!(h.report.is_file());
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_resume_that_cannot_take_the_briefing_lock_starts_no_builder() {
    let h = held("t49-locked", STATE);
    h.t.real_locks();
    let _lock = briefing(&h.common, "477 T16", 4343);
    let _ = swept_freeing(&h, "exit 0", Some("0"));
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
    let w = woke(&h.common);
    assert!(
        w.len() == 1 && w[0].contains("another command holds its briefing lock"),
        "{w:?}"
    );
}

// A held task's tree is freed at its builder's end where it holds no change, whether or not the run list it was dispatched under
// still stands. One with changes, or one the release refuses, stays held, and the end's line says which.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_s_clean_tree_is_freed_at_its_builder_s_end() {
    let release = "make builder-tree-release T=T16 F=477\n";
    let cases = [
        ("t76-clean", "exit 0", false, "its tree freed"),
        ("t76-list-gone", "exit 0", true, "its tree freed"),
        (
            "t76-refused",
            "echo 'no slot' >&2; exit 1",
            false,
            "its tree still held - its release refused: no slot",
        ),
    ];
    for (tag, answer, gone, said) in cases {
        let h = held(tag, STATE);
        git(&h.tree, &["init", "-q"]);
        hold(&h, "477 T16");
        if gone {
            pool_hold::run::clear(&h.common).unwrap();
        }
        assert_eq!(swept_freeing(&h, answer, None), release, "{tag}");
        // the set-aside names itself in the lock it takes, not as a brief
        let stamp = std::fs::read_to_string(briefing_path(&h.common, "477", "T16")).unwrap();
        assert_eq!(stamp, format!("{} {SETS_ASIDE}", std::process::id()));
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{tag}");
        let w = woke(&h.common);
        assert!(w.len() == 1 && w[0].contains(said), "{tag}: {w:?}");
    }
    let h = held("t76-dirty", STATE);
    git(&h.tree, &["init", "-q"]);
    std::fs::write(h.tree.join("new.rs"), "fn f() {}\n").unwrap();
    hold(&h, "477 T16");
    assert!(swept_freeing(&h, "exit 0", None).is_empty());
}

// What the command holding the briefing lock did before the held task's end had it: where it lifted the hold, the task is briefed
// again; where it freed the tree, nothing more is freed; where it never let the lock go, nothing is freed.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_s_end_reads_the_hold_and_the_tree_again_under_the_lock() {
    let lift: Did = |common, _| drop(pool_hold::clear_all(common, "a test"));
    let free: Did = |common, tree| pool(common, tree, &[]);
    for (tag, did, briefed, said) in [
        ("t76-lifted", Some(lift), 2, None),
        (
            "t76-freed",
            Some(free),
            1,
            Some("its tree no longer its task's"),
        ),
        (
            "t76-locked",
            None,
            1,
            Some("its tree still held - another command holds its briefing lock"),
        ),
    ] {
        let h = held(tag, STATE);
        git(&h.tree, &["init", "-q"]);
        hold(&h, "477 T16");
        let lock = did.is_none().then(|| {
            h.t.real_locks();
            briefing(&h.common, "477 T16", 4343)
        });
        if let Some(did) = did {
            held_until(&h, did);
        }
        let wait = lock.as_ref().map(|_| "0");
        let ran = swept_freeing(&h, "exit 0", wait);
        assert!(ran.is_empty(), "{tag}: {ran}");
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), briefed, "{tag}");
        let w = woke(&h.common);
        assert_eq!(w.len(), usize::from(said.is_some()), "{tag}: {w:?}");
        assert!(said.is_none_or(|s| w[0].contains(s)), "{tag}: {w:?}");
    }
}

// Would catch a run-list builder of a category put off started again where it stopped short, or its hold said to be lifted by a brief.
// Asserts RESEARCH_WAITS_ON_SWITCH.work_ends_at_its_page.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_task_of_a_held_category_is_not_started_again_unless_its_hold_goes_on() {
    use pool_hold::category::{set, Category};
    for goes_on in [false, true] {
        let h = held_as("s1565-category", STATE, "477 T16", "");
        let root = h.common.parent().unwrap();
        karo_gate_core::ci::fixtures::tasks(
            root,
            "specs/open/features/477-x",
            &["T16 [kind: local/tooling] the work"],
        );
        let own = Category {
            name: "/tooling".to_owned(),
            reason: "maps first".to_owned(),
            utc: "2026-12-14T08:30:00Z".to_owned(),
            goes_on,
        };
        set(&h.common, &[own]).unwrap();
        let _ = swept(&h);
        let briefed = moves_named(&h.common, DISPATCHED).len();
        assert_eq!(briefed, if goes_on { 2 } else { 1 });
        if !goes_on {
            let w = woke(&h.common);
            let said = "the category /tooling is on hold (maps first); to go on, lift it (make pool-hold CLEAR=1 CATEGORY=/tooling) or brief it by hand: ";
            assert!(w[0].contains(said), "{w:?}");
        }
    }
}

// Would catch a tree with nothing changed in it kept for a task held off, its report saying `NOT met` and asking the session
// something (S3182's light1); and one with work in it given back.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_held_off_task_keeps_its_tree_only_where_there_is_work_in_it() {
    let state =
        "477 T16 stopped before building, NOT met: 34 rows; nothing handed in, until S9 lands";
    for (tag, work) in [("s3194-clean", false), ("s3194-work", true)] {
        let h = held(tag, state);
        git(&h.tree, &["init", "-q"]);
        git(
            &h.tree,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "base",
            ],
        );
        git(&h.tree, &["branch", "-f", "staging"]);
        if work {
            std::fs::write(h.tree.join("new.rs"), "fn f() {}\n").unwrap();
        }
        let _ = swept(&h);
        let w = woke(&h.common);
        assert_eq!(w.len(), 1, "{tag}: {w:?}");
        let given_back = w[0].contains("its tree freed with nothing changed in it")
            || w[0].contains("its tree unchanged and still held (");
        assert_eq!(given_back, !work, "{tag}: {w:?}");
    }
}

// Catches a tree held off with nothing changed in it that cannot be freed, and is not said to be held still.
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_held_off_task_s_tree_that_cannot_be_freed_is_said_still_held() {
    let h = held("t538-unfreed", "stopped before building");
    git(&h.tree, &["init", "-q"]);
    let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = ["commit", "-q", "--allow-empty", "-m", "base"];
    git(&h.tree, &[&id[..], &commit[..]].concat());
    git(&h.tree, &["branch", "-f", "staging"]);
    // the registry cannot be written
    let to = format!("{}.tmp", karo_text::builder_pool::FILE);
    std::fs::create_dir_all(h.common.join(to)).unwrap();
    let d = json!({"task": h.name, FIELD: h.tree.to_string_lossy()});
    let said = crate::dispatch::run::early::freed(&h.common, "2026-12-14T09:00:00Z", &d);
    assert!(
        said.contains("its tree unchanged and still held ("),
        "{said}"
    );
}

// A builder that asks the session for its new suite's estimate, a run-list task's or a lane repair's, is followed by none till the lines stand in its tree, its end waking the
// session once, though it asks in its STATE alone. Would catch S3793 (2027-01-02), whose second and third builders each stopped at the same
// missing lines, and a repair's builders started till its resumes were used up (S3815).
// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
// SLOW: one whole sweep of the runner, whose end, hold and next pick are what is shown together
#[test]
fn a_task_that_asks_for_a_suite_s_estimate_is_briefed_again_once_its_lines_are_there() {
    asks_and_waits("s3801-waits", "477 T16", None);
    asks_and_waits("s3815-repair", "477 T16 (repair r3)", Some("r3"));
}

// One such builder of the dispatch `name`, briefed for lane repair `repair` where it is one's.
fn asks_and_waits(tag: &str, name: &'static str, repair: Option<&str>) {
    let ask = "make expected-suites SUITE=tool-counts";
    let h = held_as(tag, &format!("477 T16; NOT met: no lines: {ask}"), name, "");
    let state = std::fs::read_to_string(&h.report).unwrap();
    let state = state.lines().next().unwrap();
    std::fs::write(
        &h.report,
        format!("{state}\nFOR THE SESSION: nothing owed\n"),
    )
    .unwrap();
    let at = "2026-12-14T08:01:00Z";
    let mut brief = json!({"utc": at, "event": "brief", "tree": h.tree, "detail": "477 T16"});
    if let Some(r) = repair {
        brief["repair"] = json!(r);
    }
    std::fs::write(h.common.join("builder-pool.log"), format!("{brief}\n")).unwrap();
    let launched = karo_lane_facts::launched::path(&h.common);
    std::fs::create_dir_all(launched.parent().unwrap()).unwrap();
    let start = json!({"utc": at, "tree": h.tree, "agent_log": "/a/1.log"});
    std::fs::write(launched, format!("{start}\n")).unwrap();
    // what the runner's next pick would brief again first
    let due = || {
        let due = super::super::super::stopped::due(&h.common).into_iter();
        due.map(|s| s.name()).collect::<Vec<_>>()
    };
    let _ = swept(&h);
    let w = woke(&h.common);
    let till = "held off till make expected-suites SUITE=\"tool-counts\" is run in its tree";
    assert!(w.len() == 1 && w[0].contains(till), "{w:?}");
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
    assert!(due().is_empty());
    let file = h.tree.join("tests/hooks/expected-suites.tsv");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, "tool-counts\t12\tgit 1\t-\twhat\n").unwrap();
    assert_eq!(due(), [name]);
}
