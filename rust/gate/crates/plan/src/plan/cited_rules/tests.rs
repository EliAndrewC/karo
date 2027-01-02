// Which rules a change is asked about, where the question stands and what its answer moves.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{plan_files, task_files};
use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{write as write_pool, Tree};

use super::super::questions::with_later;
use super::super::tests::{feature_at, git, repo, run};
use super::*;

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn file(path: &str, was: &str, now: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        was: was.to_owned(),
        now: now.to_owned(),
    }
}

fn names(files: &[Changed]) -> Vec<String> {
    let all = altered(files).into_iter();
    all.map(|(ident, rule)| format!("{ident}.{rule}")).collect()
}

// `text` with its citations in their real form, which would be read here as this file's own.
fn citing(text: &str) -> String {
    text.replace("CITES", "PROCESS")
}

const CITED: &str = "// CITES: ONE_RULE.first, TWO_RULE.second\nfn a(x: u8) -> u8 {\n    // CITES: `ONE_RULE.inside`\n    b(x, 1)\n}\n\n// CITES: ONE_RULE.other\nfn b(x: u8, y: u8) -> u8 {\n    x + y\n}\n";

// Would catch: a rule cited in the body or in a list missed, the rules of a function left alone asked about, a citation just written asked of
// its own writer, and a new function or a test asked about.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn the_rules_of_an_altered_body_are_found_and_no_others() {
    let was = &citing(CITED);
    let now = was
        .replace("b(x, 1)", "b(x, 2)")
        .replace("ONE_RULE.first", "ONE_RULE.first, ONE_RULE.fresh");
    let found = names(&[file("a.rs", was, &now)]);
    assert_eq!(
        found,
        ["ONE_RULE.first", "ONE_RULE.inside", "TWO_RULE.second"]
    );
    let grown = citing(&format!("{was}\n// CITES: ONE_RULE.new\nfn c() {{\n    b(1, 2);\n}}\n\n#[cfg(test)]\nmod tests {{\n    // CITES: ONE_RULE.tested\n    fn t() {{}}\n}}\n"));
    assert_eq!(names(&[file("a.rs", was, &grown)]), [""; 0]);
    let tested = grown.replace("fn t() {}", "fn t() { b(3, 4); }");
    assert_eq!(names(&[file("a.rs", &grown, &tested)]), [""; 0]);
    let said = was.replace("fn b(", "// Adds.\nfn b(");
    assert_eq!(names(&[file("a.rs", was, &said)]), [""; 0]);
    let paths = [
        "a.rs",
        "a.md",
        "b.sh",
        "c.mk",
        "hook",
        "x/tests/a.rs",
        "x/tests.rs",
    ];
    let read: Vec<String> = looked_at(paths.map(str::to_owned)).into_iter().collect();
    assert_eq!(read, ["a.rs", "b.sh", "c.mk", "hook"]);
}

// Would catch: a shell function's rules passed over, its end mistaken for a line inside it, and its comments or its indent read as code.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn the_functions_of_shell_are_read_too() {
    let was = &citing("#!/bin/sh\n# CITES: ONE_RULE.first\ntake() {\n  if a; then\n    b\n  }\n  c one two\n}\n\n# CITES: ONE_RULE.short\nask() { d; }\n\n# CITES: ONE_RULE.sub\nfunction in-it () (\n  e\n)\n# CITES: ONE_RULE.open\nleft() {\n");
    let of = |now: &str| names(&[file("run", was, now)]);
    assert_eq!(of(&was.replace("one two", "one")), ["ONE_RULE.first"]);
    assert_eq!(of(&was.replace("{ d; }", "{ f; }")), ["ONE_RULE.short"]);
    assert_eq!(of(&was.replace("  e\n", "  g\n")), ["ONE_RULE.sub"]);
    let said = was.replace("  c one two\n", "\n  # why\n    c one  two\n");
    assert_eq!(of(&said), [""; 0]);
    assert_eq!(of(&was.replace("ask()", "tell()")), [""; 0]);
}

// Would catch: formatting, a rename at its callers, or a move read as a change; and a function moved and altered passed over.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn a_move_a_rename_and_formatting_are_no_change() {
    let was = &citing(CITED);
    let wrapped = was.replace("b(x, 1)", "b(\n        x,\n        1,\n    )");
    assert_eq!(names(&[file("a.rs", was, &wrapped)]), [""; 0]);
    let called = was
        .replace("fn b(", "fn sum(")
        .replace("b(x, 1)", "sum(x, 1)");
    assert_eq!(names(&[file("a.rs", was, &called)]), [""; 0]);
    let moved = [file("a.rs", was, ""), file("c.rs", "", was)];
    assert_eq!(names(&moved), [""; 0]);
    let summed = was.replace("x + y", "x - y");
    let both = [file("a.rs", was, ""), file("c.rs", "", &summed)];
    assert_eq!(names(&both), ["ONE_RULE.other"]);
}

// Would catch: a long list printed with its sentences, and a short one without them.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn past_five_rules_the_names_stand_alone() {
    let rules = |n: usize| -> Vec<(String, String)> {
        let of = |i| (format!("ONE_RULE.r{i}"), format!("Sentence {i}."));
        (0..n).map(of).collect()
    };
    let five = question(&rules(WORDED));
    assert!(five.contains("cite 5 rule(s)"), "{five}");
    assert!(five.contains("ONE_RULE.r4: Sentence 4."), "{five}");
    let six = question(&rules(WORDED + 1));
    assert!(six.ends_with("ONE_RULE.r4 | ONE_RULE.r5"), "{six}");
}

const PLAN: &str = "# Plan\n\n### T05 the bath\n\n**Small change.** The bath is wider.\n";

// A builder's tree held for 375 T05, which serves ONE_RULE.first, `a.rs` committed and then altered.
fn held() -> (TempDir, PathBuf) {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN), None, "375-x");
    let boxes = "# Tasks\n\n- [ ] T05 [rule: serves ONE_RULE.first] the bath\n";
    task_files(&dir, boxes);
    let card = "# ONE_RULE\n\n- `first`: The first.\n- `inside`: The one\n  within.\n";
    put(&root, "docs/process/ONE_RULE/CLAUDE.md", card);
    let was = &citing(CITED);
    put(&root, "rust/a.rs", was);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T05: base"]);
    put(&root, "rust/a.rs", &was.replace("b(x, 1)", "b(x, 2)"));
    let tree = Tree {
        tree: root.to_path_buf(),
        feature: "375".to_owned(),
        tasks: vec!["T05".to_owned()],
        since: String::new(),
    };
    write_pool(&root.join(".git"), &[tree]).unwrap();
    (root, dir)
}

// Would catch: the task's own rule, or one on no card, asked about; the question lost from `make decide`; one asked again once it is answered,
// or let go for its form left unfilled; and one asked in a tree that no builder holds.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn a_builder_is_asked_once_and_an_answer_ends_it() {
    let (root, dir) = held();
    let asked = unanswered(&root, &dir, "T05").unwrap();
    assert!(asked.contains("cite 1 rule(s)"), "{asked}");
    let held_2 = asked.ends_with("ONE_RULE.inside: The one within.");
    assert!(held_2, "{asked}");
    let decided = run(&root, &["decide", "375", "T05"]);
    let all = decided.stdout + &decided.stderr;
    assert!(all.contains(&asked), "{all}");
    assert_eq!(unanswered(&root, &dir, "T09"), None);
    let with = |said: &str| {
        plan_files(&dir, format!("{PLAN}\n{LINE} {said}\n"));
        unanswered(&root, &dir, "T05").is_some()
    };
    assert!(with("<none, or the rule>"));
    assert!(with(""));
    assert!(!with("none"));
    plan_files(&dir, PLAN);
    write_pool(&root.join(".git"), &[]).unwrap();
    assert_eq!(unanswered(&root, &dir, "T05"), None);
}

// Would catch: the answer written after a CLEAR verdict voiding it, wherever it stands and whether or not the review read one.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn the_answer_changes_nothing_a_review_read() {
    let line = |said: &str| format!("### T05 x\n\nWide.\n\n{LINE} {said}\n\nDeep.\n");
    let bare = "### T05 x\n\nWide.\n\nDeep.\n";
    assert_eq!(with_later(bare, &line("none")), bare);
    assert_eq!(
        with_later(&line("none"), &line("ONE_RULE.first: reworded")),
        line("none")
    );
    assert_eq!(with_later(&line("none"), bare), bare);
    let last = format!("{bare}\n{LINE} none");
    assert_eq!(with_later(bare, &last), format!("{bare}\n"));
}

// Would catch: a figure that `make cited-rules` miscounts, and the question no longer asked once many have answered that none stopped holding.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn the_figures_are_told_and_many_answers_end_no_question() {
    const MANY: usize = 41;
    assert!(!found("None - ONE_RULE.first still holds"));
    assert!(found("ONE_RULE.first: its card reworded"));
    let (root, dir) = held();
    plan_files(&dir, format!("{PLAN}\n{LINE} ONE_RULE.inside: reworded\n"));
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "375 T05: wider"]);
    git(
        &root,
        &["commit", "-q", "--allow-empty", "-m", "file-staged: x"],
    );
    let told = run(&root, &["cited-rules", "1"]).stdout;
    assert!(told.contains("ANSWERED 1 tasks"), "{told}");
    assert!(told.contains("\nNAMED 1 of them"), "{told}");
    assert!(told.contains("\nASKABLE 1 of the last 1 landed commits of tasks, with the rules of each\n  375 T05: "), "{told}");
    let (root, dir) = held();
    let boxes = (100..100 + MANY).fold("# Tasks\n\n".to_owned(), |all, n| {
        all + &format!("- [ ] T{n} a door\n")
    });
    task_files(&dir, &boxes);
    for file in karo_records::features::task_view::of_dir(&dir).iter() {
        let path = karo_records::features::task_view::on_disk(&dir, file);
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(path, format!("{text}\n{LINE} none\n")).unwrap();
    }
    assert_eq!(answers(&root).len(), MANY);
    assert!(unanswered(&root, &dir, "T05").is_some());
    assert_eq!(run(&root, &["cited-rules", "x"]).code, 2);
    // the answer of the task that wrote the question is no part of it
    let own = format!(
        "---\nid: {AUTHOR}\ntitle: a\ntype: Lane\n---\n\n{LINE} ONE_RULE.first: reworded\n"
    );
    put(
        &root,
        &format!("specs/open/standalone-tasks/{AUTHOR}.md"),
        &own,
    );
    let other = own.replace(AUTHOR, "S9");
    assert_eq!(answers(&root).len(), MANY);
    put(&root, "specs/open/standalone-tasks/S9.md", &other);
    assert_eq!(answers(&root).len(), MANY + 1);
}

// Would catch: a commit of no task counted as a landed one.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn a_landed_task_is_known_by_its_subject() {
    for (line, is) in [
        ("S3197: x", true),
        ("534 T03: x", true),
        ("file-staged: x", false),
        ("S3194 filed from the tree", false),
        ("", false),
    ] {
        assert_eq!(of_task(line), is, "{line}");
    }
}

// Would catch: a closing half asked of its tree alone, so that the rules its build half's committed code cites go unasked; and those of a
// build half of a task this tree is not held for asked.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn a_closing_half_is_asked_of_its_build_half_s_code() {
    let (root, dir) = held();
    git(&root, &["commit", "-qam", "build half"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(unanswered(&root, &dir, "T05"), None);
    let tree = root.display().to_string();
    let logged = |task: &str| {
        let brief = serde_json::json!({"event": "brief", "tree": tree, "detail": task, "kind": "build-half"});
        let done = serde_json::json!({"event": "done", "tree": tree, "detail": task, "commit": sha.trim(), "handed_in": true});
        put(
            &root,
            ".git/builder-pool.log",
            &format!("{brief}\n{done}\n"),
        );
    };
    logged("375 T09");
    assert_eq!(unanswered(&root, &dir, "T05"), None);
    logged("375 T05");
    let asked = unanswered(&root, &dir, "T05").unwrap();
    assert!(asked.contains("ONE_RULE.inside: The one"), "{asked}");
    assert_eq!(checklist::work_paths(&root), ["rust/a.rs"]);
}

// Would catch: an item left as it was cut into its tokens again, which was a tenth of an ask before a hand-in; and the one that took its name,
// or a like one beside it, hiding a change.
// Asserts CONFLICT_ASKED_BEFORE_COMPILE.hand_in_question.
#[test]
fn only_an_item_that_was_touched_is_cut_into_its_tokens() {
    let was = &citing(CITED);
    let now = was.replace("x + y", "x - y");
    UNITS.set(0);
    assert_eq!(names(&[file("a.rs", was, &now)]), ["ONE_RULE.other"]);
    assert_eq!(UNITS.get(), 2);
    let twice = was.replace("x + y", "b(x, 1)");
    let found = names(&[file("a.rs", was, &twice), file("c.rs", was, was)]);
    assert_eq!(found, ["ONE_RULE.other"]);
}

// Would catch a task built inside the section whose own rule is asked about as another's.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked.
#[test]
fn the_rule_of_a_task_built_inside_is_its_own() {
    let (root, dir) = held();
    let boxes =
        "# Tasks\n\n- [ ] T05 the bath\n- [ ] T06 [rule: serves ONE_RULE.first] the wells\n";
    task_files(&dir, boxes);
    assert!(unanswered(&root, &dir, "T05").is_some());
    plan_files(&dir, format!("{PLAN}\nBuilt here: T06 - the wells\n"));
    let asked = unanswered(&root, &dir, "T05");
    assert!(!asked.unwrap_or_default().contains("ONE_RULE.first:"));
}
