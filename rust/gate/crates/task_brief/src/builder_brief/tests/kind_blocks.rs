// The closing half's and a measurement's blocks.

use super::*;

#[test]
fn the_closing_half_s_block_reads_its_handoff_first() {
    let (dir, root) = world("brief-closing");
    let e = env(&dir);
    let handoff = common_of(&root).join("karo-handoffs/9001-T01-build.md");
    let ask = |a: &[&str]| checked(&dir, &root, &e, a);
    let hand_in = HAND_IN;
    // the closing half reads the handoff first, and is told when none is written yet
    let early = ask(&["T01", "9001", "closing-half", "", "", "rust/guard"]);
    assert!(early.stderr.contains(&format!(
        "NOTE - the build half's handoff {} is not written yet",
        handoff.display()
    )),);
    // a handoff keyed by task alone is read only where it names this feature's task, since another feature's of the same number can
    // stand under that name
    let legacy = common_of(&root).join("karo-handoffs/T01-build.md");
    put(
        &common_of(&root),
        "karo-handoffs/T01-build.md",
        "# 9002 T01 - build half\n",
    );
    let other = ask(&["T01", "9001", "closing-half", "", "", "rust/guard"]);
    assert!(other.stderr.contains(&format!(
        "NOTE - the build half's handoff {} is not written yet",
        handoff.display()
    )));
    put(
        &common_of(&root),
        "karo-handoffs/T01-build.md",
        "# 9001 T01 - build half\n",
    );
    let old = ask(&["T01", "9001", "closing-half", "", "", "rust/guard"]);
    assert!(!old.stderr.contains("NOTE"), "{}", old.stderr);
    assert!(old.stdout.contains(&format!(
        "STOP POINT (closing half): read {} first.",
        legacy.display()
    )));
    put(
        &common_of(&root),
        "karo-handoffs/9001-T01-build.md",
        "built\n",
    );
    let closing = ask(&["T01", "9001", "closing-half", "", "", "rust/guard"]);
    assert!(!closing.stderr.contains("NOTE"), "{}", closing.stderr);
    assert!(
        closing.stdout.contains(&format!(
            "STOP POINT (closing half): read {} first. Then the approach known, the plan section,",
            handoff.display()
        )),
        "{}",
        closing.stdout
    );
    // Asserts PLAN_REVIEWED_BEFORE_TICK.reviewed_beside_work.
    // the review is named before the work it stands beside: named last, it leaves the builder nothing to do but wait
    assert!(
        closing
            .stdout
            .contains("; beside it, the tests it lists as owed. Small change"),
        "{}",
        closing.stdout
    );
    assert!(closing.stdout.contains(hand_in), "{}", closing.stdout);
    // TWO TIERS: the closing half runs the first tier like every kind, and no coverage, the second tier's alone; the exception, a
    // batch gate's coverage repair, is a fix's alone
    assert!(closing.stdout.contains("CHECKS, first tier only: `make builder-checks CRATE=\"rust/guard\"`; closing-checks, static, hooks-test, coverage: the landing tier's. Long runs, repeat till done: `timeout 170 make ...`; review: `make wait-reply FORM=plan-review` once, last; no sleep, no turn end.\n"), "{}", closing.stdout);
    let was = ["real coverage", "(tests, lint, format, coverage)"];
    assert!(!was.iter().any(|w| closing.stdout.contains(w)));
    // no kind but a measurement is told of the earlier scripts for its question
    assert!(
        !closing.stdout.contains("TOOLS first"),
        "{}",
        closing.stdout
    );
}

#[test]
fn a_measurement_s_block_changes_no_source_and_names_earlier_scripts() {
    let (dir, root) = world("brief-measured");
    let e = env(&dir);
    let marker = Marker {
        feature: "9001".to_owned(),
        task: "T01".to_owned(),
        kind: "measurement".to_owned(),
        jobs: 2,
        tree: root.with_file_name("b1"),
    };
    // a measurement changes no source and is told of no test; its section reviewed before it hands in, as the tick asks
    let measured = checked(&dir, &root, &e, &["T01", "9001", "measurement", "2", "6"]);
    assert_eq!(parse(&measured.stdout), Some(marker));
    // Catches a measurement sent to a page of its own that is gone, or told no place for scratch too large for `/tmp`.
    // Asserts WHO_MAY_WRITE_WHERE.builder_confined.
    assert!(
        measured.stdout.contains(
            "Read first: docs/instructions/builder/common.md. Scratch: `/tmp/9001-t01-*`; builds, repo copies: `"
        ),
        "{}",
        measured.stdout
    );
    assert!(
        measured
            .stdout
            .contains("karo-tmp-kept/builders/9001-t01-*`."),
        "{}",
        measured.stdout
    );
    assert!(measured.stdout.contains("STOP POINT (measurement, 6 things): change NO source. Write the record (commands, figures, units) in its <IDENT>'s/feature's measurements/, named in its history.md or docs/process/audits/ (push-checked), and file each priced lever; then the plan section (the record's figures its Approach; its Measurement questions its review) and `make decide`.\nCHECKS: none.\nTOOLS first: `make task-time`, "), "{}", measured.stdout);
    assert!(measured.stdout.contains("earlier scripts for its question: none matched its line. A repeat analysis becomes a `measure` subcommand (rust/gate/crates/measure/), never a copied script.\nMake no advisor call.\nHAND IN last, the record and checklist written, your one commit: `make builder-done T=T01 F=9001 MSG="), "{}", measured.stdout);
    // the earlier records' scripts for its question, named by the words they share with its line, the block under its cap
    for rel in [
        "docs/process/NO_POLLING/measurements/2026-11-28/451-t9999-quoted-path-reader/t9999-misreads-census.py",
        "docs/process/NO_POLLING/measurements/2026-11-29/462-t9998-quoted-path-reader/t9998-reader-history.py",
        "docs/process/NO_POLLING/measurements/2026-11-27/462-t9997-quoted-path-reader/t9997-reader-report.sh",
    ] {
        put(&root, rel, "");
    }
    let named = checked(&dir, &root, &e, &["T01", "9001", "measurement", "", "6"]);
    let scripts = "earlier scripts for its question: docs/process/NO_POLLING/measurements/2026-11-28/451-t9999-quoted-path-reader/t9999-misreads-census.py, docs/process/NO_POLLING/measurements/2026-11-29/462-t9998-quoted-path-reader/t9998-reader-history.py. A repeat";
    assert!(named.stdout.contains(scripts), "{}", named.stdout);
    let gone = ["no plan section", "claims-triage", "as if coverage ran"];
    assert!(!gone.iter().any(|w| measured.stdout.contains(w)));
}

// The push refuses a saved measurement that no entry of a process decision, docs/process/process-decisions.md or
// docs/process/audits/ names, so a measurement's STOP POINT, and a fix's SHAPE whose line implies one, say where its decision entry
// goes; a fix whose line measures nothing is not told, and both blocks stay under the cap.
#[test]
fn a_measurement_s_block_names_where_its_decision_entry_goes() {
    let named = "named in its history.md or docs/process/audits/ (push-checked)";
    let (dir, root) = world("brief-decided");
    let e = env(&dir);
    let measured = checked(&dir, &root, &e, &["T01", "9001", "measurement", "", "2"]);
    let stop = format!("Write the record (commands, figures, units) in its <IDENT>'s/feature's measurements/, {named}, and file each priced lever");
    assert!(measured.stdout.contains(&stop), "{}", measured.stdout);
    let fix = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(!fix.stdout.contains(named), "{}", fix.stdout);
    assert!(fix.stdout.contains(SHAPE), "{}", fix.stdout);
    // a fix whose line opens on a measurement's verb (the shared `measurement` rule) saves one too: its SHAPE says so, and no sweep
    // hint follows, under the cap at the longest tier's block
    let (dir, root) = world("brief-decided-fix");
    crate::tests::at_tier(&root, "develop-to-main");
    let tasks = TASKS.replace(
        "T01 the reader misreads a quoted path",
        "T01 measure which reader misreads a quoted path, then fix it",
    );
    task_files(&root.join("specs/open/features/9001-x"), &tasks);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a measuring fix"]);
    let e = env(&dir);
    let r = super::super::hinted(&words(&["T01", "9001", "fix"]), &root, &e, "", true);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let shape = format!("\nSHAPE: its line measures first: the record in its <IDENT>'s/feature's measurements/, {named}; then the fix, its tests run with it.\nMake no advisor");
    assert!(r.stdout.contains(&shape), "{}", r.stdout);
    assert!(
        !r.stdout.contains(HINT) && !r.stdout.contains(SHAPE),
        "{}",
        r.stdout
    );
    let n = real_length(&r.stdout, &dir);
    assert!(n < 2000, "{n}");
}
