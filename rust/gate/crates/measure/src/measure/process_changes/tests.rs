// The report on a scratch tree of finished changes, their histories, usage lines, verdicts and reviews.

use std::path::Path;

use karo_gate_plan::plan::questions::CHANGE;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{blocks, named_in, report, spoken, tasks, took, End, JUDGED, UNCALLED};

fn put(root: &Path, at: &str, text: &str) {
    let to = root.join(at);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::write(to, text).unwrap();
}

// The task file `id` that names `rule`, with the six answered and `altered` under them; none of it where that is no words.
fn file(id: &str, rule: &str, altered: &str) -> String {
    let head = format!("---\nid: {id}\ntitle: a task\ntype: Lane\nrule: {rule}\n---\n\n");
    if altered.is_empty() {
        return head;
    }
    let page = CHANGE.page();
    format!("{head}### {id} Questions: Process change, any work ({page})\n\n1. **Which rule?**\n   - **Answer**: `A.one`\n\n**Changed what was done**: {altered}\n")
}

fn verdict(task: &str, by: &str, sha: &str, blocked: &[&str]) -> Value {
    json!({"task": task, "by": by, "answers_sha256": sha, "blocked": blocked})
}

// A line of the usage log: all its tokens, and those of the six where they were kept. `after` is the time its writer puts there.
fn line(task: &str, after: Option<&str>, all: u64, six: Option<u64>) -> String {
    let mut row = json!({"feature": "main", "tasks": [task], "tokens": {"total": all}});
    if let Some(at) = after {
        row["after"] = json!(at);
    }
    if let Some(six) = six {
        row["rule_block"] = json!({"turns": 1, "tokens": six});
    }
    row.to_string()
}

// A row of the ledger.
fn pass(of: &str, finding: &str, wall: u64) -> String {
    format!("| 2026-12-26 | spec-fidelity | MODE 4: PLAN REVIEW ({of}, local/tooling) | CLEAR | {finding} | nothing | - | done | {wall} s | 400k in (300k cached) / 100.0k out |\n")
}

// The tree, with its git common directory in it.
fn world() -> TempDir {
    let dir = TempDir::new("process-changes");
    let root = dir.path();
    for (id, rule, altered) in [
        ("S1", "serves A.one", "2, 3"),
        ("S2", "changes A.one", "none"),
        ("S3", "changes B.two", "<not said>"),
        ("S4", "serves B.two", "2"),
        ("S5", "serves A.one", ""),
        ("S6", "none: a file split alone", "none"),
        ("S8", "serves C.one, serves C.two", "none"),
    ] {
        let at = format!("specs/closed/standalone-tasks/{id}.md");
        put(root, &at, &file(id, rule, altered));
    }
    let open = file("S7", "serves A.one", "2");
    put(root, "specs/open/standalone-tasks/S7.md", &open);
    put(root, "docs/process/A/history.md", "# A\n\n## One (2026-12-01, S1)\n\n- **Taken**: `one`.\n\n## Again (2026-12-02, S2)\n\n- **Weighed**: a further attempt after S1, F529.T03, not enough because the rule was\n  too loose: x.\n");
    put(root, "docs/process/B/history/01.md", "# B\n\n## Two (2026-12-03, 483 T46, T47)\n\n- **Weighed**: a further attempt after S9, not enough because other: y.\n- S3 was a further attempt after S9.\n\n## Three (2026-12-03, S8)\n\n- **Weighed**: a further attempt after S4, not enough because left by plan: z.\n\n## Four (2026-12-03, S10)\n\n- **Weighed**: a further attempt after S9, not enough because a case was left: w.\n");
    // S2 and S3 list every case, and S2 is tried again
    for id in ["S2", "S3"] {
        let at = root.join(format!("specs/closed/standalone-tasks/{id}.md"));
        let text = std::fs::read_to_string(&at).unwrap();
        let third =
            "\n3. **Why?**\n   - **Answer**: every case: 2 found by `x`, 1 mended, 1 filed as S12\n\n**Changed";
        std::fs::write(&at, text.replace("\n**Changed", third)).unwrap();
    }
    put(root, "docs/process/C/history.md", "# C\n\n## Five (2026-12-04, S11)\n\n- **Weighed**: a further attempt after S2, not enough because a case was left: v.\n\n## Six (2026-12-04, S12)\n\n- **Weighed**: a further attempt after S2, S3, not enough because a case was left: u.\n");
    let log = [
        line("S1", None, 5, Some(5)),
        line("S1", None, 900, Some(30)),
        line("S1", Some("2026-12-26T21:17:48Z"), 60, Some(0)),
        line("S1", Some("2026-12-26T22:17:48Z"), 40, None),
        line("S2", None, 1000, Some(10)),
        line("S3", None, 1000, None),
        line("T4", None, 7, None),
        json!({"hour": "x"}).to_string(),
    ];
    put(root, "git/karo-events/usage/usage.jsonl", &log.join("\n"));
    let who = "spec-fidelity";
    let mut moved = verdict("T1", who, "a", &[]);
    moved["moved_from"] = json!(["529 T9"]);
    for (name, rows) in [
        (
            "standalone-tasks",
            json!([
                verdict("S1", who, "a", &["Attempts"]),
                verdict("S1", who, "b", &[]),
                verdict("S2", who, "a", &["Reasons"])
            ]),
        ),
        (
            "529-x",
            json!([
                verdict("T4", who, "a", &[]),
                verdict("T9", who, "a", &["Reasons"])
            ]),
        ),
        // T9 moved, its row copied with it
        ("530-y", json!([moved])),
    ] {
        let id = if name == "529-x" { "T4" } else { "S1" };
        let second = json!({id: {"answers_sha256": "a"}});
        let record = json!({"rule_rounds": rows, "second_reads": second}).to_string();
        put(root, &format!("git/karo-plan-reviews/{name}.json"), &record);
    }
    let ledger = [
        // one pass of two findings, then another
        pass("standalone S1", "a", 60),
        pass("standalone S1", "b", 60),
        pass("standalone S1", "c", 120),
        // one pass on two tasks, then the second of them again
        pass(
            "529 T4, docs/tooling); feature x, task S2 (standalone S2",
            "d",
            60,
        ),
        pass("standalone S2", "f", 180),
        pass("standalone S99", "e", 600),
        "| 2026-12-26 | x |\n".to_owned(),
    ];
    put(
        root,
        ".tooling/logs/review-ledger/2026-12.md",
        &ledger.concat(),
    );
    dir
}

// Would catch a finished change left out, or one that never answered the six, or an open one, counted; one whose field is
// in an older form left out; a task that takes up what the earlier page filed as it told as a repeat, or one the page did not name let off for
// another that it did; a repeat or its reason missed; the questions' share taken over tasks whose cost was never kept, or work
// after the hand-in put in the place of the task's own; a block told as the wrong
// end; and a review counted twice, for its findings or its tasks, or another's; and a moved
// task's block counted under its old name too.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted, PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged.
#[test]
fn the_report_counts_the_changes_their_repeats_and_the_reviewer_s_blocks() {
    let dir = world();
    for (at, over) in [("a", true), ("b", false)] {
        let row = json!({"passed_over": over}).to_string();
        put(dir.path(), &format!("git/karo-hand-fixes/{at}.json"), &row);
    }
    let got = report(dir.path(), &dir.path().join("git")).unwrap();
    for want in [
        "their rule judged by nobody: 1\n",
        "It was used: 5 changes answered the six questions (1 more named",
        "It works: 40.0% ± 18.70 of them were tried again by a task their page did not name, 2 (its line: 10%); by one it named alone, no repeat: 1.\n",
        "listed every case, 2, tried again: 50.0% ± 25.00, 1, by a task their page did not name; by one it named alone, no repeat: 1.\n",
        "- a case was left: 3\n",
        "No repeat, a step left by plan: 1\n",
        "the six took 2.0% ± 1.00 of the tokens of the 2 whose cost was kept",
        "| S1 | A.one | 3.0 | 2, 3 | S2: the rule was too loose |",
        "| S2 | A.one | 1.0 | none | S11: a case was left, S12: a case was left, named on its page |",
        "| S3 | B.two | not kept | not said | S12: a case was left, named on its page |",
        "| S8 | C.one, C.two | not kept | none | none |",
        "of the 4 that say: 1: 0; 2: 2; 3: 1; 4: 0;",
        "- the rule was too loose: 1\n",
        "- other: 1\n",
        "found by the reviewer: S1\n",
        "told by a later entry: S3\n",
        "no repeat said: B.two (S3 S4)\n",
        "4 tasks had their rule judged",
        "borne out, the answers then changed: 1\n",
        "no clear verdict yet: 1\n",
        "blocked on: Attempts 1, Reasons 1\n",
        "among them: 4, 7 minutes, 2.0M tokens, the builder's own work",
        "past a task's first: 2, 5 minutes, 1.0M tokens",
        "that Opus read: 529 T4, S1\n",
    ] {
        assert!(got.contains(want), "{want}\n{got}");
    }
}

// Would catch a rest that a feature's page leaves to `T29` of its own told as unforeseen, and another feature's T04 read as its own.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted.
#[test]
fn a_page_names_its_own_features_tasks_by_their_numbers() {
    let text = "11 filed as T28 and T29, beside F529.T04, 530 T05, T06 and S7; RT31 is none";
    let got = |task| Vec::from_iter(named_in(task, text));
    let whole = ["529 T04", "530 T05", "530 T06", "S7"];
    assert_eq!(got("S1"), whole);
    let own = ["537 T28", "537 T29"];
    assert_eq!(got("537 T27"), [&whole[..3], &own, &whole[3..]].concat());
}

// Would catch a bundle's task of another feature kept under its line's feature too, where its tokens are not found.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted.
#[test]
fn a_bundles_tokens_are_kept_by_each_tasks_own_name() {
    let dir = TempDir::new("process-changes-bundle");
    let bundle =
        line("T5", None, 7, None).replace("\"T5\"", "\"T5\",\"490:T94\",\"standalone:S3\"");
    put(dir.path(), "karo-events/usage/usage.jsonl", &bundle);
    let named: Vec<String> = took(dir.path()).into_keys().collect();
    assert_eq!(named, ["490 T94", "S3", "main T5"]);
}

// Would catch no further attempt with its cases listed told as none tried again, which a look would read as a figure within its line.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.every_case_counted.
#[test]
fn no_share_is_given_of_no_further_attempt() {
    let dir = TempDir::new("process-changes-none");
    let got = report(dir.path(), dir.path()).unwrap();
    let held = got.contains("every case, 0, tried again: no share yet, 0, by a task");
    assert!(held, "{got}");
}

// Would catch a block withdrawn on the same answers told as borne out because the answers had changed between, one the arbiter overruled
// told as withdrawn, and a verdict recorded twice counted twice.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted.
#[test]
fn a_block_ends_by_the_clear_verdict_that_follows_it() {
    let who = "spec-fidelity";
    let block = |sha: &str| verdict("T1", who, sha, &["Reasons"]);
    let clear = |sha: &str, by: &str| verdict("T1", by, sha, &[]);
    let ends = |rows: &[Value]| -> Vec<End> { blocks(rows).into_iter().map(|(e, _)| e).collect() };
    assert_eq!(
        ends(&[block("a"), block("a"), block("b"), clear("a", who)]),
        [End::Withdrawn, End::BorneOut]
    );
    assert_eq!(
        ends(&[block("a"), clear("a", "round-arbiter")]),
        [End::Overruled]
    );
    assert_eq!(ends(&[clear("a", who), block("a")]), [End::Open]);
    let named: Vec<String> = tasks("483 T46, T47 and S12, RN-1").into_iter().collect();
    assert_eq!(named, ["483 T46", "483 T47", "S12"]);
}

// Would catch a task named by its whole id, `F529.T04`, counted as none, or as another than `529 T04`.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted.
#[test]
fn a_whole_id_is_the_task_its_spaced_form_names() {
    let of = |t: &str| tasks(t).into_iter().collect::<Vec<_>>();
    assert_eq!(
        of("F529.T04, 529 T04, F483.T46, T47"),
        ["483 T46", "483 T47", "529 T04"]
    );
    let first = |r: &fancy_regex::Regex, t: &str| spoken(&r.captures(t).unwrap().unwrap()[1]);
    assert_eq!(
        first(&UNCALLED, "F529.T04 was a further attempt after"),
        "529 T04"
    );
    assert_eq!(first(&JUDGED, "a pass (F529.T04, the rule)"), "529 T04");
    assert_eq!(first(&JUDGED, "a pass (standalone S7, the rule)"), "S7");
}

// Would catch: a rule named in a field that is not in the form lost, or the command answering outside a repository or with words.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.changes_counted.
#[test]
fn a_loose_field_still_names_its_rules_and_the_command_says_what_it_cannot_do() {
    assert_eq!(
        super::cited("about A_B.c_d, loosely (E.f)"),
        ["A_B.c_d", "E.f"]
    );
    let dir = world();
    assert_eq!(super::cli(&["x".to_owned()], dir.path()).code, 2);
    assert_eq!(super::cli(&[], dir.path()).code, 0);
    // what cannot be read is said, never counted as holding none
    let got = super::answered(Err("no specs".to_owned()));
    assert_eq!(
        (got.code, got.stderr.as_str()),
        (1, "process-changes: no specs\n")
    );
}
