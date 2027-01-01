// A case that needs nothing done by hand (S2614): the change and its section, the bundle's own paths, the effort, the gate, and a
// headless run in the catalog.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{cli, git, lines, meta, role_tree, transcript, words, world};
use crate::measure::model_trial::Trial;

// A commit in `tree` whose date, and so its reflog's, is `seconds` after 1970.
fn commit(tree: &Path, seconds: u64, subject: &str) {
    karo_held_git::dated(Some(seconds), || {
        git(tree, &["add", "-A"]);
        git(tree, &["commit", "-qm", subject]);
    });
}

fn put(tree: &Path, path: &str, text: &str) {
    let file = tree.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

// A tree `work` that committed, after the recorded run started, a change that closed its task with `section`.
fn worked(t: &Trial, section: &str) -> PathBuf {
    let main = t.clone.parent().unwrap().parent().unwrap();
    let tree = role_tree(main, "work");
    put(
        &tree,
        "specs/open/standalone-tasks/S1.md",
        "---\nid: S1\n---\nstub\n",
    );
    commit(&tree, 1_861_920_000, "S1 filed");
    std::fs::remove_file(tree.join("specs/open/standalone-tasks/S1.md")).unwrap();
    put(&tree, "specs/closed/standalone-tasks/S1.md", section);
    put(&tree, "code.rs", "fn made() {}\n");
    put(&tree, ".tooling/logs/ledger.md", "BLOCKED\n");
    put(&tree, "docs/process/X/history.md", "found it\n");
    commit(&tree, 1_924_992_000, "S1: done");
    tree
}

// A recorded run of 2030 that judged the tree `work`.
fn recorded(top: &Path, prompt: &str) -> PathBuf {
    let tr = transcript(top, prompt);
    let mut records = crate::measure::model_trial::records_of(&tr);
    records[0]["timestamp"] = json!("2030-01-01T00:00:00.000Z");
    lines(&tr, &records);
    tr
}

fn prepare(t: &Trial, tr: &Path, out: &Path, extra: &[&str]) -> crate::Reply {
    let (a, b) = (tr.display().to_string(), out.display().to_string());
    let mut args = words(&["prepare", &a, &b]);
    args.extend(words(extra));
    cli(&args, t)
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn prepare_takes_all_the_recorded_run_read() {
    let (top, mut t) = world("mt-fair");
    let work = worked(&t, "### S1\nthe approach\n");
    put(&top.join("tools"), "good/karo-gate", "gate");
    let claude = top.join("claude");
    crate::write_executable(
        &claude,
        "#!/bin/sh\necho \"$KARO_GATE_AS_BUILT ${PATH%%:*} $CARGO_BUILD_RUSTC_WRAPPER $*\"\n",
    );
    t.claude = claude.display().to_string();
    put(&t.clone, "scripts/gates/rustc-placed.sh", "");
    let bundle = top.join("bundle");
    put(
        &bundle,
        "deep/MANIFEST.md",
        &format!(
            "# Plan review bundle - standalone-tasks, S1-0\n\nread /karo/.worktrees/work/code.rs and {}/deep/x",
            bundle.display()
        ),
    );
    std::fs::write(bundle.join("image.png"), [0xff_u8, 0xfe]).unwrap();
    put(
        &bundle,
        "deep/blocks.md",
        "<!-- block \"the section of S1\" sha256 0 -->\n### S1\nas judged\n",
    );
    let tr = recorded(&top, &format!("judge /karo/.worktrees/work on {}/deep/MANIFEST.md and /karo/.git/review-snapshot/u--x", bundle.display()));
    let out = top.join("case");
    let got = prepare(&t, &tr, &out, &["--effort", "medium"]);
    // a snapshot's rewritten path stands in the case's own folder and is no missing input
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(got.stdout.contains("change applied"), "{}", got.stdout);
    let tree = crate::measure::model_trial::case::arm_checkout(&out, "");
    assert_eq!(
        std::fs::read_to_string(tree.join("code.rs")).unwrap(),
        "fn made() {}\n"
    );
    // the section as the bundle holds it, and nothing the commit wrote of the outcome
    assert_eq!(
        std::fs::read_to_string(tree.join("specs/open/standalone-tasks/S1.md")).unwrap(),
        "---\nid: S1\n---\n\n### S1\nas judged\n"
    );
    for told in [
        "specs/closed/standalone-tasks/S1.md",
        ".tooling/logs/ledger.md",
        "docs/process/X/history.md",
    ] {
        assert!(!tree.join(told).exists(), "{told}");
    }
    assert!(
        got.stdout.contains("left out") && got.stdout.contains("in its task's file: S1"),
        "{}",
        got.stdout
    );
    // uncommitted: the case's HEAD is what the run read
    assert_eq!(
        git(&tree, &["rev-parse", "HEAD"]),
        git(&work, &["rev-parse", "HEAD^"])
    );
    let frozen = std::fs::read_to_string(out.join("inputs/deep/MANIFEST.md")).unwrap();
    assert_eq!(
        frozen,
        format!(
            "# Plan review bundle - standalone-tasks, S1-0\n\nread {}/code.rs and {}/inputs/deep/x",
            tree.display(),
            out.display()
        )
    );
    let agent = std::fs::read_to_string(tree.join(".claude/agents/spec-fidelity.md")).unwrap();
    assert!(agent.contains("effort: medium"), "{agent}");
    let m: Value = meta(&out);
    assert_eq!(m["effort"], "medium");
    assert!(m["change"].is_string());
    let ran = cli(
        &words(&["run-all", &top.display().to_string(), "--runs", "1"]),
        &t,
    );
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    let said = std::fs::read_to_string(out.join("run-1.json")).unwrap();
    let gate = std::fs::canonicalize(out.join("bin/karo-gate")).unwrap();
    assert!(said.starts_with(&gate.display().to_string()), "{said}");
    assert!(said.contains("--effort medium"), "{said}");
    // a run has no hook: a cargo it types is the placed one, or its build runs outside the compiler places
    // Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
    let placed = t.clone.join(karo_lane_facts::placed_cargo::DIR);
    assert!(said.contains(&placed.display().to_string()), "{said}");
    let wrapper = t.clone.join("scripts/gates/rustc-placed.sh");
    assert!(said.contains(&wrapper.display().to_string()), "{said}");
    // prepared again: the change and the gate stand as they were
    assert_eq!(prepare(&t, &tr, &out, &[]).code, 0);
}

// A bundle under `top` that asks for the verdict on `task` of `feature`, its section hashed as `hash`; the prompt that names it.
fn bundled(top: &Path, feature: &str, task: &str, hash: &str) -> String {
    let bundle = top.join("bundle");
    let asks = format!("# Plan review bundle - {feature}, {task}-0\n\nRecord it: the JSON is `{{\"section_sha256\": \"{hash}\", \"decisions\": [...]}}`\n");
    put(&bundle, "MANIFEST.md", &asks);
    let shown = format!("<!-- block \"the section of {task}\" sha256 {hash} -->\n### {task}\nno answers, filed as S2\n\n");
    put(&bundle, "blocks.md", &shown);
    format!(
        "judge /karo/.worktrees/work on {}/MANIFEST.md",
        bundle.display()
    )
}

// The hash that the frozen bundle of the case at `out` asks for, and the one the section of `task` has in the case's checkout.
fn hashes(out: &Path, feature: &str, task: &str) -> (String, String) {
    let tree = crate::measure::model_trial::case::arm_checkout(out, "");
    let asks = std::fs::read_to_string(out.join("inputs/bundle/MANIFEST.md")).unwrap();
    let asked = asks.split("sha256\": \"").nth(1).unwrap()[..64].to_owned();
    let dir = karo_records::features::lookup::dir_named(&tree, feature).unwrap();
    let plan = karo_records::features::archive::plan_parts::full(&dir);
    let section = &karo_os::plan_text::task_sections(&plan)[task];
    (asked, karo_base::sha256::hex(section.as_bytes()))
}

// Catches the setup of S3426, where 27 of 28 replays had their verdict refused: the section cut as the bundle shows it, under the hash of the
// whole one; the change's other specs/ files left out; the settings today's tools read missing, or lent ones shown as part of the change.
// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_replay_has_the_section_as_hashed_the_change_s_specs_and_the_settings() {
    let (top, t) = world("mt-hashed");
    let work = role_tree(t.clone.parent().unwrap().parent().unwrap(), "work");
    let home = "specs/open/standalone-tasks";
    for id in ["S1", "S4", "S5"] {
        put(&work, &format!("{home}/{id}.md"), &format!("---\nid: {id}\ntitle: t\ndescription: d\ntype: Measurement\nkind: local/tooling\n---\n### {id}\nstub\n"));
    }
    put(&work, ".settings/knobs.json", "{}\n");
    commit(&work, 1_861_920_000, "filed");
    put(&work, &format!("{home}/S1.md"), "---\nid: S1\ntitle: t\ndescription: d\ntype: Measurement\nkind: local/tooling\n---\n### S1\nwhat the review found\n");
    put(&work, &format!("{home}/S2.md"), "---\nid: S2\ntitle: t\ndescription: d\ntype: Measurement\nkind: local/tooling\n---\nnamed by the section\n");
    put(&work, &format!("{home}/S3.md"), "---\nid: S3\ntitle: t\ndescription: d\ntype: Measurement\nkind: local/tooling\n---\nof what the review found\n");
    put(&work, &format!("{home}/S4.md"), "---\nid: S4\ntitle: t\ndescription: d\ntype: Measurement\nkind: local/tooling\n---\n### S4\nreworded\n");
    std::fs::remove_file(work.join(home).join("S5.md")).unwrap();
    put(&work, "specs/closed/standalone-tasks/S5.md", "---\nid: S5\ntitle: t\ndescription: d\ntype: Measurement\nkind: local/tooling\n---\nclosed\n");
    put(&work, "specs/open/features/9-x/rulings/r.md", "ruled\n");
    put(&work, "specs/open/features/9-x/plan.md", "# plan\n");
    commit(&work, 1_924_992_000, "S1: done");
    // the tree the trial runs from is newer: a setting the case lacks, and one it has with other words
    put(&t.clone, ".settings/project/build.toml", "new\n");
    put(&t.clone, ".settings/knobs.json", "{\"later\": 1}\n");
    commit(&t.clone, 1_925_000_000, "newer");

    let whole = "### S1\nwhole, filed as S2\n\n### S1 Questions\n\nits answers\n\n";
    let hash = karo_base::sha256::hex(whole.as_bytes());
    let common = karo_text::layout::common_dir(&t.clone).unwrap();
    put(&common, &format!("plan-seen/{hash}.txt"), whole);
    let tr = recorded(&top, &bundled(&top, "standalone-tasks", "S1", &hash));
    let out = top.join("case");
    let got = prepare(&t, &tr, &out, &[]);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let tree = crate::measure::model_trial::case::arm_checkout(&out, "");
    let read = |path: &str| std::fs::read_to_string(tree.join(path)).unwrap_or_default();
    assert!(read(&format!("{home}/S1.md")).ends_with(&format!("---\n\n{whole}")));
    assert_eq!(hashes(&out, "standalone-tasks", "S1"), (hash.clone(), hash));
    // the change's own specs/ files, but what may tell what the review found
    assert!(read(&format!("{home}/S2.md")).contains("named by the section"));
    assert!(read(&format!("{home}/S4.md")).contains("reworded"));
    assert!(read("specs/closed/standalone-tasks/S5.md").contains("closed"));
    assert_eq!(read("specs/open/features/9-x/plan.md"), "# plan\n");
    for told in [
        &*format!("{home}/S3.md"),
        &*format!("{home}/S5.md"),
        "specs/open/features/9-x/rulings/r.md",
    ] {
        assert!(!tree.join(told).exists(), "{told}");
    }
    // the settings, and git's status of them
    assert_eq!(
        (
            read(".settings/project/build.toml"),
            read(".settings/knobs.json")
        ),
        ("new\n".to_owned(), "{}\n".to_owned())
    );
    assert!(got.stdout.contains("the copy lacked: 1"), "{}", got.stdout);
    assert!(read(".git/info/exclude").ends_with("/.settings/project/build.toml\n"));
    // prepared again, nothing is laid twice
    let again = prepare(&t, &tr, &out, &[]);
    assert!(!again.stdout.contains("lent"), "{}", again.stdout);
}

// Catches a verdict refused where no text of the hashed section is kept, and a feature's task passed over, its file standing deeper than a
// standalone one's.
// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_section_no_text_is_kept_of_is_asked_by_the_hash_it_has() {
    let (top, t) = world("mt-rehashed");
    let work = role_tree(t.clone.parent().unwrap().parent().unwrap(), "work");
    let tasks = "specs/open/features/9-x/tasks";
    put(
        &work,
        "specs/open/features/9-x/plan.md",
        "# plan\n\n## T02 in the plan\n\nx\n",
    );
    put(&work, &format!("{tasks}/F9.T01.md"), "---\nid: F9.T01\ntitle: t\ndescription: d\ntype: Measurement\nkind: local/tooling\n---\n### T01\nstub\n");
    commit(&work, 1_861_920_000, "filed");
    let old = "0".repeat(64);
    for (task, shown) in [("T01", true), ("T02", false)] {
        let tr = recorded(&top, &bundled(&top, "9-x", task, &old));
        let out = top.join(task);
        let got = prepare(&t, &tr, &out, &[]);
        assert_eq!(
            got.stdout.contains(&format!("task's file: {task}")),
            shown,
            "{}",
            got.stdout
        );
        let (asked, has) = hashes(&out, "9-x", task);
        assert_eq!(asked, has);
        assert_ne!(asked, old);
    }
}

// Catches a change turned away for a clash under specs/ alone, where its code goes on.
// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_clash_under_specs_is_left_out_and_the_code_goes_on() {
    let (top, t) = world("mt-clash");
    let work = role_tree(t.clone.parent().unwrap().parent().unwrap(), "work");
    let plan = "specs/open/features/9-x/plan.md";
    put(&work, plan, "one\n");
    put(
        &work,
        "specs/open/standalone-tasks/S1.md",
        "---\nid: S1\n---\n### S1\nstub\n",
    );
    commit(&work, 1_861_920_000, "filed");
    put(&work, plan, "two\n");
    put(&work, "code.rs", "fn made() {}\n");
    commit(&work, 1_924_992_000, "S1: done");
    let change = git(&work, &["rev-parse", "HEAD"]);
    git(&work, &["checkout", "-q", "-b", "later", "HEAD^"]);
    put(&work, plan, "three\n");
    commit(&work, 1_925_000_000, "another's");
    let later = git(&work, &["rev-parse", "HEAD"]);
    let tr = recorded(&top, &bundled(&top, "standalone-tasks", "S1", ""));
    let out = top.join("case");
    let got = prepare(&t, &tr, &out, &["--at", &later, "--change", &change]);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let tree = crate::measure::model_trial::case::arm_checkout(&out, "");
    assert_eq!(std::fs::read_to_string(tree.join(plan)).unwrap(), "three\n");
    assert!(
        tree.join("code.rs").is_file() && got.stdout.contains(plan),
        "{}",
        got.stdout
    );
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_change_goes_onto_a_later_base_or_is_said_not_to() {
    let (top, t) = world("mt-unfair");
    let work = worked(&t, "### S1\n");
    let head = git(&work, &["rev-parse", "HEAD"]);
    let tr = recorded(&top, "judge /karo/.worktrees/work");
    let none = prepare(&t, &tr, &top.join("none"), &["--change", "none"]);
    assert_eq!(none.code, 0, "{}", none.stdout);
    assert!(
        none.stdout.contains("no change taken") && none.stdout.contains("no good gate"),
        "{}",
        none.stdout
    );
    // a base that is not the change's parent, and takes it cleanly
    git(&work, &["checkout", "-q", "-b", "later", "HEAD^"]);
    put(&work, "other.rs", "fn other() {}\n");
    commit(&work, 1_925_000_000, "another task");
    let later = git(&work, &["rev-parse", "HEAD"]);
    let onto = prepare(
        &t,
        &tr,
        &top.join("onto"),
        &["--at", &later, "--change", &head],
    );
    assert_eq!(onto.code, 0, "{}", onto.stdout);
    let tree = crate::measure::model_trial::case::arm_checkout(&top.join("onto"), "");
    assert!(tree.join("code.rs").is_file());
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), later);
    // one that conflicts
    put(&work, "code.rs", "fn clash() {}\n");
    commit(&work, 1_925_000_001, "a clash");
    let clash = git(&work, &["rev-parse", "HEAD"]);
    let wrong = prepare(
        &t,
        &tr,
        &top.join("wrong"),
        &["--at", &clash, "--change", &head],
    );
    assert_eq!(wrong.code, 1, "{}", wrong.stdout);
    assert!(
        wrong.stdout.contains("CHANGE NOT APPLIED"),
        "{}",
        wrong.stdout
    );
    // a tree whose first move after the start landed elsewhere had nothing of the run's to give
    assert_eq!(
        crate::measure::model_trial::fair::change_after(&work, &clash, "1970-01-02T00:00:00Z"),
        None
    );
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_judged_tree_that_is_gone_gives_no_other_tree_s_change() {
    let (top, t) = world("mt-gone");
    worked(&t, "### S1\n");
    // run in a tree whose reflog reaches back, judging one that is no more
    let tr = recorded(&top, "judge /karo/.worktrees/gone");
    let mut records = crate::measure::model_trial::records_of(&tr);
    records[0]["cwd"] = json!("/karo/.worktrees/work");
    lines(&tr, &records);
    let got = prepare(&t, &tr, &top.join("case"), &[]);
    assert_eq!(got.code, 1, "{}", got.stdout);
    assert!(
        got.stdout.contains("THE JUDGED TREE CANNOT BE READ"),
        "{}",
        got.stdout
    );
    assert!(meta(&top.join("case"))["change"].is_null());
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn a_bundle_s_manifest_names_the_judged_tree_over_the_one_run_in() {
    let (top, t) = world("mt-manifest");
    let work = worked(&t, "### S1\n");
    for (name, judged, code) in [("there", "work", 0), ("gone", "gone", 1)] {
        let bundle = top.join(format!("bundle-{name}"));
        let line = format!("Built from the tree `/karo/.worktrees/{judged}`: record there.\n");
        put(&bundle, "MANIFEST.md", &line);
        let tr = recorded(&top, &format!("judge {}/MANIFEST.md", bundle.display()));
        let mut records = crate::measure::model_trial::records_of(&tr);
        records[0]["cwd"] = json!("/karo/.worktrees/coordinator");
        lines(&tr, &records);
        let got = prepare(&t, &tr, &top.join(name), &[]);
        assert_eq!(got.code, code, "{}", got.stdout);
    }
    assert_eq!(
        meta(&top.join("there"))["commit"].as_str().unwrap(),
        git(&work, &["rev-parse", "HEAD^"])
    );
    assert!(meta(&top.join("gone"))["change"].is_null());
}

// Asserts CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial.
#[test]
fn the_catalog_lists_a_headless_run_and_no_trial_s_own() {
    let (top, t) = world("mt-headless");
    let tr = transcript(&top, "judge it headless");
    let mut records = crate::measure::model_trial::records_of(&tr);
    records.insert(
        0,
        json!({"type": "agent-setting", "agentSetting": "rule-check"}),
    );
    // a trial's under either name of the project, and the run's copy under the old
    for (project, name) in [
        ("-karo-x", "s1"),
        ("-diagram-x", "s1"),
        ("-karo--git-karo-tmp-kept-builders-trial", "s2"),
        ("-diagram--git-l7r-tmp-kept-builders-trial", "s3"),
    ] {
        let dir = t.projects.join(project);
        std::fs::create_dir_all(&dir).unwrap();
        lines(&dir.join(format!("{name}.jsonl")), &records);
    }
    let got = cli(&words(&["catalog", "rule-check"]), &t);
    assert_eq!(
        got.stdout.matches("judge it headless").count(),
        1,
        "{}",
        got.stdout
    );
    let run = crate::measure::model_trial::read(&t.projects.join("-karo-x/s1.jsonl"));
    assert_eq!(run.agent, "rule-check");
}
