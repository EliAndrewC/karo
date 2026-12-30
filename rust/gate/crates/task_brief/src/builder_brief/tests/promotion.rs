// A red promotion's repair as briefed: what is red, a tree that is the whole of `staging`, its own page, and one command that checks it
// and lands it.

use super::*;

// The brief of an entry red in `units`, its real length, and the commit its tree stands at beside `staging`'s.
fn briefed(tag: &str, units: &[String]) -> (String, usize, String, String) {
    let (dir, root) = world(tag);
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    let files = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let untested = ["commit-tree", &files, "-p", "HEAD", "-m", "never tested"];
    let staging = git(&root, &untested);
    git(&root, &["update-ref", "refs/heads/staging", &staging]);
    let entry = serde_json::json!({"utc": "2026-12-30T21:00:00Z", "repair": "r1", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "check-4300", "why": "promotion", "units": units, "attempt": "/karo/.git/karo-lane/attempts/check-4300.log"});
    put(
        &common_of(&root),
        "karo-lane/repairs.jsonl",
        &format!("{entry}\n"),
    );
    let e = Env {
        staged: true,
        ..env(&dir)
    };
    let r = run(
        &words(&["", "", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let at = git(&root.with_file_name("b1"), &["rev-parse", "HEAD"]);
    let long = real_length(&r.stdout, &dir);
    (r.stdout, long, at, staging)
}

// Asserts REPAIR_TREE_AT_ITS_REF.change_applied_at_staging.
// Would catch a builder sent to `make builder-done`, to a plan review, or into a tree short of `staging`'s tip.
#[test]
fn a_red_promotion_s_brief_names_its_reds_its_page_and_its_one_command() {
    let units = ["rust/gate/crates/task test".to_owned()];
    let (out, _, at, staging) = briefed("brief-promotion", &units);
    assert_eq!(at, staging);
    for said in [
        "Read first: docs/instructions/builder/common.md, promotion-fix.md. Scratch",
        "REPAIR r1 (batch check-4300, integrate: red promotion). RED: rust/gate/crates/task test. Your tree is the whole of staging, taken once: take no newer one. Mend every red, whichever change brought it. Read first: the gate's output /karo/.git/karo-lane/attempts/check-4300.log\n",
        "\nSTOP POINT (promotion fix): ",
        "\nCHECKS: your page's step 4 command runs promotion's own",
        "\nHAND IN last: your page's step 4 command, with its `MSG`, never `make builder-done`.",
    ] {
        assert!(out.contains(said), "{said}\n{out}");
    }
    // the command is the page's to name: named here, the brief's row would ask it of every builder
    let page = include_str!("../../../../../../../docs/instructions/builder/promotion-fix.md");
    let step = page.split("\n4. ").nth(1).unwrap_or_default();
    assert!(step
        .split("\n5. ")
        .next()
        .unwrap_or_default()
        .contains("make promotion-fix MSG="));
    for none in [
        "make promotion-fix",
        "make builder-checks",
        "make builder-done T=",
        "wait-reply",
        ", fix.md",
    ] {
        assert!(!out.contains(none), "{none}\n{out}");
    }
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.block_short.
// However many reds, and however long: the block stays under the prefix guard's cap, the count saying the rest.
#[test]
fn a_red_promotion_s_brief_of_many_reds_stays_under_the_cap() {
    let long = "a test's name and what it said, ".repeat(20);
    let units: Vec<String> = (1..=6).map(|n| format!("rust/x{n} {long}")).collect();
    let (out, chars, _, _) = briefed("brief-promotion-many", &units);
    assert!(chars < 2000, "{chars}");
    assert!(out.contains("(+2 more, in the gate's output)"), "{out}");
    assert!(out.contains("(cut; whole: "), "{out}");
}
