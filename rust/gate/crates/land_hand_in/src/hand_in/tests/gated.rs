// The hand-in's first pass asked by the hand-in itself, end to end: what refuses a hand-in - a plan review, a ledger
// row - and what each kind of builder still owes when it hands in.

use super::*;
use karo_gate_core::ci::fixtures::plan_files;

// A landing's fixture (`fx`: its tools stubbed, its in-process asks faked) with a pool tree off its clone held by 449 T1, the
// landing re-rooted at that tree, as [`super::super::first_pass`] roots it.
pub(super) fn at_hand_in(tag: &str) -> (Fx, PathBuf) {
    let mut fx = world::landing(tag);
    let tree = fx.dir.join("t1");
    git(
        &fx.root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "449".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: String::new(),
    };
    register(&fx.root, held);
    fx.land.root = fx.land.root.at(tree.clone());
    put(&tree, "rust/held.rs", "fn held() {}\n");
    (fx, tree)
}

// `make builder-done T=T1 F=449` with the real first pass over the fixture's landing.
pub(super) fn handed_in(fx: &Fx, tree: &Path) -> Reply {
    super::at_head(tree);
    let args = ["T1".to_owned(), "449".to_owned()];
    run(&args, tree, ("449 T1: the work", "", ""), &|a| {
        pass(&fx.land, a)
    })
}

// The hand-in refused by its first pass, nothing committed, the tree still held, the reason said with its command.
pub(super) fn refused_by_the_first_pass(fx: &Fx, said: &Reply, reason: &str) {
    nothing_done(
        &fx.root,
        said,
        2,
        "hand-in: refused by the first pass - nothing committed",
    );
    has(&said.stderr, reason);
    assert!(!holds(&fx.root, &format!("{REFS_DONE}449-T1")));
}

// The hand-in refused by a task's own tick, nothing committed, the tree still held, the reason said.
pub(super) fn refused_by_the_tick(fx: &Fx, said: &Reply, reason: &str) {
    let head = "hand-in: refused by the tick - nothing committed";
    nothing_done(&fx.root, said, 2, head);
    has(&said.stderr, reason);
    assert!(!holds(&fx.root, &format!("{REFS_DONE}449-T1")));
}

pub(super) const REFS_DONE: &str = "refs/heads/task/";

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_first_pass_that_cannot_be_asked_refuses_never_clears() {
    // no spec directory for the feature in the tree: the real pass, rooted at the tree as the process roots it
    let (_dir, root, tree) = pool("hand-in-no-spec");
    let tasks = ["T01".to_owned()];
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "9001",
        tasks: &tasks,
        note: "9001 T01: the work",
        message: "9001 T01: the work",
        kind: "",
    };
    let why = super::super::first_pass(None, ("", ""), &asked).join("\n");
    has(&why, "no single feature 9001 with a task in ");
    has(&why, "make builder-done T=T01 F=<feature>");
    // through the hand-in, nothing committed
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    super::at_head(&tree);
    let asking = super::super::asking(None, String::new(), "");
    let said = run(&args, &tree, ("9001 T01: the work", "", ""), &asking);
    nothing_done(&root, &said, 2, "no single feature 9001");
    // a pass that raises, the lane's own over its fix-up: no repository where it is rooted
    let (mut fx, tree) = at_hand_in("hand-in-raise");
    fx.land.root = fx.land.root.at(fx.dir.join("none"));
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "fixup",
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "the first pass could not be asked: ",
    );
}

// The first pass lists what changed in the tree once for all it asks. Would catch each question asking git for it again.
#[test]
fn the_first_pass_lists_the_tree_once() {
    let (fx, tree) = at_hand_in("hand-in-pass-scans");
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "",
    };
    let _ = karo_base::untracked::scans();
    let _ = pass(&fx.land, &asked);
    assert_eq!(karo_base::untracked::scans(), 1);
}

// The fixture's hand-in with T1's plan section the unfilled stub (`make task-add`'s), the approach checklist beside it and the
// tree's builder briefed as `kind` on the pool's log (none where empty), as `make builder-brief` logs it.
fn briefed_as(tag: &str, kind: &str) -> (Fx, PathBuf) {
    let (fx, tree) = at_hand_in(tag);
    let stub = karo_gate_plan::plan::template::stubs("T1")[1].clone();
    plan_files(
        &tree.join("specs/open/features/449-x"),
        format!("# Plan\n\n{stub}"),
    );
    put(
        &tree,
        "docs/process/approach-checklist.md",
        "## A. the approach\n\n1. one\n13. one the stub leaves unanswered\n",
    );
    if !kind.is_empty() {
        brief(&fx, &tree, kind);
    }
    (fx, tree)
}

// The pool log's one line: the tree briefed as `kind` as `make builder-brief` writes it.
fn brief(fx: &Fx, tree: &Path, kind: &str) {
    let line = serde_json::json!({"utc": "2026-12-09T15:00:00Z", "event": "brief", "tree": tree, "detail": "449 T1", "kind": kind});
    put(&fx.root, ".git/builder-pool.log", &format!("{line}\n"));
}

// The two asks of a stub section. The fixture's checklist holds an item 13, which no stub answers.
const UNREVIEWED: &str = "449-x's plan decisions have no current CLEAR review (feature 243)";
const NO_APPROACH: &str = "T1's Approach block leaves part A item(s) 13 unanswered";

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_hands_in_with_its_section_still_to_come() {
    let (fx, tree) = briefed_as("hand-in-build-half", "build-half");
    landed(&handed_in(&fx, &tree));
    has(
        &git(
            &fx.root,
            &["show", "--name-only", "--format=", "refs/heads/task/449-T1"],
        ),
        "rust/held.rs",
    );
}

// A tree of `kind` holding the feature's last open box.
fn last(kind: &str) -> (Fx, PathBuf) {
    let (fx, tree) = briefed_as(&format!("hand-in-{kind}-last"), kind);
    karo_gate_core::ci::fixtures::tick(&tree, "specs/open/features/449-x", &["T2"]);
    (fx, tree)
}

// A build half's hand-in of the feature's last open box is not asked the feature-close check (`report.md` owed), which its closing
// half answers. The landing still asks it, and any other kind's hand-in writes the report itself (`closing.rs`).
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_of_the_feature_s_last_task_hands_in_with_its_close_still_to_come() {
    let (fx, tree) = last("build-half");
    let stops = fx
        .land
        .cheap_refusals(
            &tree.join("specs/open/features/449-x"),
            &["T1".to_owned()],
            "449 T1: the work",
            &karo_gate_land_run::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, CLOSE);
    // its first pass asks nothing of the close, and it has no tick to ask it
    assert_eq!(passed(&fx, &tree, "build-half", "449 T1: the work"), "");
    let args = ["T1".to_owned(), "449".to_owned()];
    let words = super::Words {
        msg: "449 T1: the work",
        guard: "",
        model: "",
    };
    let f = super::super::builder_done::found(&args, &tree, words).unwrap();
    assert!(super::super::own_tick::closed(&f, "449 T1: the work").is_empty());
}

// The first pass's reasons over the work in `tree`, staged as the hand-in stages it, of a builder briefed as `kind` with `message`.
fn passed(fx: &Fx, tree: &Path, kind: &str, message: &str) -> String {
    git(tree, &["add", "-A"]);
    let asked = Asked {
        tree,
        base: "HEAD",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message,
        kind,
    };
    let reasons = pass(&fx.land, &asked).join("\n");
    git(tree, &["reset", "-q"]);
    reasons
}

// A measurement's record written in `tree`, and the message that says what it completes.
fn measured(tree: &Path) {
    let at = "docs/process/NO_POLLING/measurements/2026-11-27/x/results.md";
    put(tree, at, "| a | 1 s |\n");
    put(tree, READ, "CLEAR\n");
}
// The verdict of the agent that read that record.
const READ: &str = "docs/process/NO_POLLING/measurements/2026-11-27/x/read-by-another.md";
const COMPLETED: &str = "449 T1: the work\n\nCompletes: T1\n";

// The feature-close ask's refusal.
const CLOSE: &str = "this tick would close the feature, and:\n  449-x has no report.md";

// What T1's own tick in `tree` refuses of a hand-in with `msg`, "" where it ticks. [`a_fix_still_owes_the_section_at_hand_in`] shows a whole
// hand-in refused by it.
fn tick_refuses(tree: &Path, msg: &str) -> String {
    let args = ["T1".to_owned(), "449".to_owned()];
    let (guard, model) = ("", "");
    let words = super::Words { msg, guard, model };
    let f = super::super::builder_done::found(&args, tree, words).unwrap();
    let pairs = super::super::own_tick::closed(&f, msg);
    assert_eq!(pairs, [("449".to_owned(), "T1".to_owned())]);
    let changed = super::super::changed::against(tree, "HEAD");
    let write = |_: &Path, feature: &str| panic!("{feature}'s report written");
    super::super::own_tick::ticked(tree, &pairs, (&changed, None), None, &write, &|_, _| ())
        .err()
        .unwrap_or_default()
}

// A tree of `kind`, "" one never briefed, refused by its tick for the section it owes.
fn owes_its_section(kind: &str) {
    let (_fx, tree) = briefed_as(&format!("hand-in-owed-{}", kind.len()), kind);
    has(&tick_refuses(&tree, "449 T1: the work"), UNREVIEWED);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_fix_still_owes_the_section_at_hand_in() {
    let (fx, tree) = briefed_as("hand-in-owed-fix", "fix");
    refused_by_the_tick(&fx, &handed_in(&fx, &tree), UNREVIEWED);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_closing_half_still_owes_the_section_at_hand_in() {
    owes_its_section("closing-half");
}

// A measurement owes its section at the hand-in as a fix does. Its tick asks it all the same, so the hand-in asks it while the
// builder that holds the context is there to answer.
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_measurement_still_owes_the_section_at_hand_in() {
    let (_fx, tree) = briefed_as("hand-in-owed-measurement", "measurement");
    measured(&tree);
    has(&tick_refuses(&tree, COMPLETED), UNREVIEWED);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn an_unbriefed_tree_still_owes_the_section_at_hand_in() {
    owes_its_section("");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_s_tree_still_owes_its_section_at_the_landing() {
    let (fx, tree) = briefed_as("hand-in-landing-owed", "build-half");
    let d = tree.join("specs/open/features/449-x");
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &["T1".to_owned()],
            "449 T1: the work",
            &karo_gate_land_run::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, UNREVIEWED);
    has(&stops, NO_APPROACH);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
// Asserts PLAN_REVIEWED_BEFORE_TICK.analysis_read_by_another.
#[test]
fn a_measurement_hands_in_its_record_beside_its_section() {
    let (fx, tree) = briefed_as("hand-in-measurement", "measurement");
    let none = "a measurement hands in its record beside its plan section, and the work holds none in docs/process/<IDENT>/measurements/ or its feature's measurements/";
    has(&passed(&fx, &tree, "measurement", COMPLETED), none);
    measured(&tree);
    std::fs::remove_file(tree.join(READ)).unwrap();
    has(
        &passed(&fx, &tree, "measurement", COMPLETED),
        "no read-by-another.md stands beside its record",
    );
    measured(&tree);
    // the record written and read, the stub section is still refused, by the tick
    assert_eq!(passed(&fx, &tree, "measurement", COMPLETED), "");
    has(&tick_refuses(&tree, COMPLETED), UNREVIEWED);
}

// Catches a measurement briefed as a fix, as most are, handed in with a record nobody else has read; and a fix that measures nothing held.
// Asserts PLAN_REVIEWED_BEFORE_TICK.analysis_read_by_another.
#[test]
fn a_measurement_briefed_as_a_fix_owes_the_reading_too() {
    let (_fx, tree) = briefed_as("hand-in-measured-fix", "fix");
    let held = |types: &str| {
        let text = format!("---\nid: S7\ntitle: a count\ntype: {types}\nkind: docs/tooling\nresearch: rendering\n---\n\n### S7 (it)\n\nA count.\n");
        put(&tree, "specs/open/standalone-tasks/S7.md", &text);
        git(&tree, &["add", "-A"]);
        super::super::record_refusal(&Asked {
            tree: &tree,
            base: "HEAD",
            feature: "standalone",
            tasks: &["S7".to_owned()],
            note: "S7: a count",
            message: "S7: a count",
            kind: "fix",
        })
    };
    // no record, nothing to read
    assert_eq!(held("Measurement"), None);
    measured(&tree);
    assert_eq!(held("Measurement"), None);
    std::fs::remove_file(tree.join(READ)).unwrap();
    has(
        &held("Measurement").unwrap(),
        "S7 is a measurement, whose conclusion is read by an agent that did not write it",
    );
    assert_eq!(held("Rule text"), None);
    // a record saved by its moment (S2164's was) is one too
    git(&tree, &["commit", "-qm", "read"]);
    let by_moment = "docs/process/NO_POLLING/measurements/results/2026-12-27T23-30-00Z/results.md";
    put(&tree, by_moment, "| a | 1 s |\n");
    has(&held("Measurement").unwrap(), "S7 is a measurement");
}

#[test]
fn a_measurement_s_record_that_cannot_be_looked_for_is_a_reason() {
    let (fx, tree) = briefed_as("hand-in-measurement-raise", "measurement");
    let asked = Asked {
        tree: &tree,
        base: "no-such-base",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "measurement",
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "a measurement's record could not be looked for: git diff --cached --name-only no-such-base -- failed",
    );
}

// A message that lists its decisions.
const LISTED: &str = "449 T1: the work\n\nDecisions:\n- the knob's default: the GM's words\n";

// At the hand-in a fix with no plan section reviewed and a Decisions list in its message is refused for the
// section.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_decisions_only_hand_in_is_refused() {
    let (_fx, tree) = briefed_as("hand-in-tier-builder", "fix");
    has(&tick_refuses(&tree, LISTED), UNREVIEWED);
}

// Would catch a first-pass refusal that leaves the tick's for a second hand-in to hear.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_first_pass_refusal_carries_the_ticks() {
    let (_fx, tree) = briefed_as("hand-in-both-refused", "fix");
    super::at_head(&tree);
    let args = ["T1".to_owned(), "449".to_owned()];
    let first = |_: &super::Asked| vec!["a first-pass reason".to_owned()];
    let said = run(&args, &tree, ("449 T1: the work", "", ""), &first);
    has(&said.stderr, "a first-pass reason");
    has(&said.stderr, UNREVIEWED);
    // a build half is asked nothing of the tick: its section is its closing half's
    let (_fx, half) = briefed_as("hand-in-both-half", "build-half");
    super::at_head(&half);
    let said = run(&args, &half, ("449 T1: the work", "", ""), &first);
    has(&said.stderr, "a first-pass reason");
    assert!(!said.stderr.contains("tick: refused"), "{}", said.stderr);
}

// Would catch a hand-in that leaves a source file past the line bar let through where the setting asks it there, or refused where it is
// left to validation.
// Asserts FILE_LINE_CAP.place_is_a_setting.
#[test]
fn a_hand_in_with_a_long_file_is_refused_where_the_bar_is_asked_of_one() {
    let (_dir, root, tree) = pool("hand-in-long-file");
    put(&tree, "rust/a.rs", &"// a line\n".repeat(1_001));
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "9001",
        tasks: &[],
        note: "the work",
        message: "the work",
        kind: "fix",
    };
    let refused = || {
        let why = super::super::reasons_of(&asked).join("\n");
        why.contains("rust/a.rs is 1001 lines")
    };
    assert!(!refused());
    let home = karo_lane_facts::knobs::clone_of(&root.join(".git"));
    let list = r#"{"line-bar-at": {"takes": ["hand-in", "promotion", "validation"], "default": "hand-in"}}"#;
    put(&home, ".settings/knobs.json", list);
    assert!(refused());
}
