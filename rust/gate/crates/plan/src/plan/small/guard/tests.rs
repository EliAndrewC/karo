// What a small change that makes a guard, or gives one a refusal, is asked, and what one that does neither is not.

use std::path::Path;

use karo_gate_core::ci::fixtures::plan_files;
use karo_text::builder_pool::{write as write_pool, Tree};

use super::super::super::tests::{git, run};
use super::super::tests::{held, limit, put, SAID};
use super::{arguments, told};

const BATH: &str = "rust/guard/a/src/guards/bath_hooks.rs";
const DEEP: &str = "rust/guard/a/src/guards/bath_hooks/deep.rs";
// A guard with one refusal it names, one way round, and one rule handed to it by `cold`.
const TEXT: &str = "fn f() {\n    log(\"blocked\", &at(\"a) b\", 1), \"too-hot\");\n    log(\"escaped\", why, \"hot-ok\");\n}\n";
const HANDED: &str = "fn g(rule: &str) {\n    log(\n        \"blocked\",\n        cmd,\n        rule,\n    );\n}\nfn cold() {\n    g(\"too-cold\");\n}\n";
const AIMS: &str =
    "**Aims.** (1) No complaint. (2) No amount. (3) The bound in `rust/a.rs` goes. (4) No limit.\n";

fn committed(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        put(root, path, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the guards"]);
}

// Would catch: a new guard, a rule name new to a refusal, or one handed on by a variable passed over; and a guard moved, split or reworded,
// a new way round it, its tests or its comments, or a file of no guard read as a refusal.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.new_guard_asked_two.
#[test]
fn a_new_guard_and_a_new_refusal_alone_are_told() {
    let cold = "rust/guard/a/src/guards/cold_hooks.rs";
    let changed = |files: &[(&str, &str)]| {
        let was = |path: &str| match path {
            BATH => TEXT,
            _ if path == cold => HANDED,
            _ => "",
        };
        let of = |(p, is): &(&str, &str)| (p.to_string(), was(p).to_owned(), is.to_string());
        let files: Vec<_> = files.iter().map(of).collect();
        told(&files, &|_, name| name == "cold_hooks")
    };
    let gives = |rule: &str| Some(format!("gives a guard the refusal `{rule}`"));
    let more = |line: &str| format!("{TEXT}fn h() {{\n    {line}\n}}\n");
    let refuses = more("log(\"blocked\", why, \"too-deep\");");
    assert_eq!(changed(&[(BATH, &refuses)]), gives("too-deep"));
    assert_eq!(
        changed(&[(DEEP, "fn h() {\n    fire(\"blocked\", \"steam\");\n}\n")]),
        gives("steam")
    );
    let handed = format!(
        "{HANDED}fn h() {{\n    g(\"too-dry\");\n    log(\"passed\", why, \"dry-ok\");\n}}\n"
    );
    assert_eq!(changed(&[(cold, &handed)]), gives("too-dry"));
    let new = "rust/guard/a/src/guards/well_hooks.rs";
    let makes = format!("makes the guard `{new}`");
    assert_eq!(changed(&[(new, "fn f() {}\n")]), Some(makes.clone()));
    let both = format!("{makes} and gives a guard the refusal `dry`");
    assert_eq!(
        changed(&[(new, "fn f() {\n    fire(\"blocked\", \"dry\");\n}\n")]),
        Some(both)
    );

    let tested = format!("{TEXT}// log(\"blocked\", why, \"no-rule\")\n#[cfg(test)]\nmod tests {{\n    log(\"blocked\", why, \"a-test\");\n}}\n");
    let listed = format!("{HANDED}const KNOWN: [&str; 2] = [\n    \"rust-test\",\n    \"rust-recheck\",\n];\nfn h() {{\n    fire(\"rewrote\", \"wrong-agent\".to_owned());\n}}\n");
    for quiet in [
        &[(BATH, tested.as_str())][..],
        &[(BATH, &more("log(\"escaped\", why, \"deep-ok\");"))],
        &[(BATH, &more("say(\"some-word\");"))],
        &[(cold, &listed)],
        &[(BATH, "fn f() {}\n"), (DEEP, TEXT)],
        &[("rust/guard/a/src/guards/bath_hooks/tests.rs", &refuses)],
        &[("rust/a.rs", &refuses), ("docs/guards/a.md", "words\n")],
        // a guard under another name
        &[(BATH, ""), (new, TEXT)],
        &[],
    ] {
        assert_eq!(changed(quiet), None, "{quiet:?}");
    }
}

// Would catch: an argument cut at a comma or a bracket that stands in a string or an inner call, so that a rule's name is missed.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.new_guard_asked_two.
#[test]
fn a_call_s_arguments_are_cut_at_its_own_commas() {
    let given = arguments(r#"f(a, [b]), "x\", )", rule,) + g(1)"#);
    let given: Vec<&str> = given.iter().map(|a| a.trim()).collect();
    assert_eq!(given, ["f(a, [b])", r#""x\", )""#, "rule"]);
}

// Would catch: a small change that makes a refusal taken by `make decide` with no answer, half of one, or one that names no test; the same
// change refused once it is answered, in its own section or in that of a task held beside it; and one with no new refusal asked.
// Asserts QUESTIONS_ANSWERED_IN_PROPORTION.new_guard_asked_two.
// SLOW: it runs the whole command over a repository, since what is read is that repository's diff
#[test]
fn a_small_change_answers_two_questions_on_the_refusal_it_makes() {
    let section = |line: &str| format!("## T05 the bath\n\n{SAID}\n{AIMS}\n{line}");
    let (root, dir) = held(&section(""));
    limit(&root, "50");
    committed(&root, &[(BATH, TEXT)]);
    let decide = || run(&root, &["decide", "375", "T05"]);
    put(&root, BATH, &TEXT.replace("&at(\"a) b\", 1)", "why"));
    assert_eq!(decide().code, 0);
    put(&root, BATH, &TEXT.replace("too-hot", "too-deep"));
    for (line, why) in [
        ("", "its section has no `**Guard.**` line"),
        (
            "**Guard.** (4) 0.01 s. (6) <x>\n",
            "its `**Guard.**` line does not answer (6)",
        ),
        (
            "**Guard.** (4) 0.01 s. (6) They can.\n",
            "(6) of its `**Guard.**` line names nothing that can be looked up",
        ),
    ] {
        plan_files(&dir, &section(line));
        let said = decide();
        assert_ne!(said.code, 0, "{line}");
        let opens = "T05's small change gives a guard the refusal `too-deep`, so it answers questions 4 and 6";
        for part in [opens, why] {
            assert!(said.stderr.contains(part), "{line}: {}", said.stderr);
        }
    }
    let answer = "**Guard.** (4) 0.01 s. (6) Whether to wait: `a_shallow_bath_is_let_go`.\n";
    plan_files(&dir, &section(answer));
    let said = decide();
    assert_eq!(said.code, 0, "{}", said.stderr);

    // a rule handed to the entry is read from the guard's other file, which the change leaves as it is
    plan_files(&dir, &section(""));
    committed(&root, &[(BATH, HANDED)]);
    put(&root, DEEP, "fn h() {\n    g(\"too-dry\");\n}\n");
    assert!(decide().stderr.contains("the refusal `too-dry`"));

    let beside = format!(
        "{}\n## T06 the well\n\n{SAID}\n{AIMS}\n{answer}",
        section("")
    );
    plan_files(&dir, &beside);
    assert_ne!(decide().code, 0);
    let tree = Tree {
        tree: root.to_path_buf(),
        feature: "375".to_owned(),
        tasks: vec!["T05".to_owned(), "T06".to_owned()],
        since: String::new(),
    };
    write_pool(&root.join(".git"), &[tree]).unwrap();
    let said = decide();
    assert_eq!(said.code, 0, "{}", said.stderr);
}
