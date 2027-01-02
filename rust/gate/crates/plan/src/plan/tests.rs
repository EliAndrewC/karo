// The plan gate's command line, and what the other test modules share.

use karo_gate_core::ci::fixtures::{plan_files, task_files};
use std::path::{Path, PathBuf};

use karo_os::tempdir::Held;
use serde_json::{json, Value};

use super::answer;
use super::sections::digest;
use crate::checks::scratch;

pub(super) const PLAN: &str = "# plan\n\n**P1 - a decision.**\n";
pub(super) const TASKS: &str = "# Tasks\n\n- [ ] T01 plan review\n- [ ] T02 build it\n";
pub(super) const PLAN_TASKS: &str = "# plan\n\n**D1 - a decision.** Each tub by a door.\n\n## T05 the bath (amendment 1)\n\n- the bath 10 x 8 ft (GUESS)\n\n## T06 the wells\n\n- a well by the kitchen\n";

pub(super) fn narrow_bad() -> Value {
    json!({"id": "P1", "summary": "a cutoff", "class": "narrowing", "ruling": "NOT LEGITIMATE", "why": "w", "harm": "a wrong map ships"})
}

pub(super) fn narrow_ok() -> Value {
    json!({"id": "P1", "summary": "a cutoff", "class": "narrowing", "ruling": "LEGITIMATE", "why": "w"})
}

pub(super) fn within() -> Value {
    json!({"id": "P2", "summary": "a module", "class": "within", "why": "w"})
}

// The guard census of these tests, never the live one: the test process's own guard log.
pub(super) fn quiet_census() -> PathBuf {
    karo_os::log::quiet();
    karo_os::log::dir()
}

pub(super) fn feature_at(
    root: &Path,
    plan: Option<&str>,
    review: Option<&Value>,
    name: &str,
) -> PathBuf {
    quiet_census();
    let dir = root.join("specs/open/features").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    task_files(&dir, TASKS);
    std::fs::write(
        dir.join("request.md"),
        "# the request\n\n> the GM's words\n",
    )
    .unwrap();
    if let Some(text) = plan {
        plan_files(&dir, text);
    }
    if let Some(value) = review {
        karo_records::features::testkit::review(&dir, value.to_string());
    }
    dir
}

pub(super) fn feature(plan: Option<&str>, review: Option<&Value>) -> Held<PathBuf> {
    let root = scratch("plan");
    let dir = feature_at(&root, plan, review, "243-x");
    root.hold(dir)
}

pub(super) fn current(decisions: &[Value], verdict: &str, plan: &str) -> Value {
    json!({"plan_sha256": digest(plan.as_bytes()), "decisions": decisions, "verdict": verdict})
}

// `git -C root <args>` asked of the git in memory (`karo_os::testkit::git`), `init` making the repository: no process is started for a
// fixture, nor for what the code under test asks of it through `karo_os::spawn`.
pub(super) fn git(root: &Path, args: &[&str]) -> String {
    let said = karo_os::testkit::git::run(&root.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}: {}", said.err);
    said.out.trim().to_owned()
}

// The file at `path` and its folder made read-only, or writable again.
pub(super) fn read_only(path: &Path, on: bool) {
    use std::os::unix::fs::PermissionsExt;
    let set = |p: &Path, mode: u32| {
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let (file, folder) = if on { (0o444, 0o555) } else { (0o644, 0o755) };
    set(path, file);
    set(path.parent().unwrap(), folder);
}

pub(super) fn repo() -> karo_os::tempdir::TempDir {
    let root = scratch("plan-repo");
    git(&root, &["init", "-q", "-b", "main"]);
    // every rule judged, whatever a test's tasks are numbered
    let record = serde_json::json!({"rule-judged-one-in": {"state": "1"}});
    karo_os::testkit::knobs::write(&root, &record.to_string());
    root
}

pub(super) fn run(root: &Path, words: &[&str]) -> crate::Reply {
    quiet_census();
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    answer(&owned, root, &root.join("bundles"), &|_| None)
}

// `run` with `DEFER_FORM_OK` set to `why` in the environment the command reads; no process variable is set, since the tests share one
// process.
pub(super) fn run_deferred(root: &Path, words: &[&str], why: &str) -> crate::Reply {
    quiet_census();
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    let why = why.to_owned();
    answer(&owned, root, &root.join("bundles"), &move |k| {
        (k == "DEFER_FORM_OK").then(|| why.clone())
    })
}

pub(super) fn write_json(dir: &Path, name: &str, value: &Value) -> String {
    let path = dir.join(name);
    std::fs::write(&path, value.to_string()).unwrap();
    path.display().to_string()
}

mod bundle;
mod checklist;
mod cited;
mod decide;
mod mention;
mod parse;
mod parts;
mod questions;
mod shared;
mod show;
mod stub;
mod withdrawn;

#[test]
fn the_record_verbs_resolve_a_feature_and_report() {
    let dir = feature(Some(PLAN), None);
    let root = dir.parent().unwrap().parent().unwrap().to_owned();
    let src = write_json(&root, "review.json", &current(&[within()], "CLEAR", PLAN));
    let spec = dir.display().to_string();
    let declined = run(&root, &["record", &spec, &src, "--as", "main"]);
    assert_eq!(declined.code, 2);
    assert!(declined.stderr.contains("declined"));
    assert_eq!(
        run(
            &root,
            &["record", "specs/nope", &src, "--as", "spec-fidelity"]
        )
        .code,
        2
    );
    assert_eq!(
        run(
            &root,
            &["record", &spec, "/no/such.json", "--as", "spec-fidelity"]
        )
        .code,
        1
    );
    let done = run(&root, &["record", &spec, &src, "--as", "spec-fidelity"]);
    assert_eq!(done.code, 0);
    assert!(done.stdout.contains("CLEAR recorded"));
    assert_eq!(run(&root, &["owed", &spec]).code, 0);
    let other = feature(Some(PLAN), None);
    assert_eq!(run(&root, &["owed", &other.display().to_string()]).code, 1);
    assert_eq!(run(&root, &["what"]).code, 2);
    assert_eq!(run(&root, &["record", &spec, &src, "--bad", "x"]).code, 2);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_task_and_block_verdict_verbs() {
    let root = repo();
    feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let sha = run(&root, &["section-sha", "375", "T05"])
        .stdout
        .trim()
        .to_owned();
    assert_eq!(sha.len(), 64);
    let src = write_json(
        &root,
        "v.json",
        &json!({"section_sha256": sha, "decisions": []}),
    );
    assert_eq!(
        run(&root, &["record-task", "375", "T05", &src, "--as", "main"]).code,
        2
    );
    assert_eq!(
        run(
            &root,
            &["record-task", "999", "T05", &src, "--as", "spec-fidelity"]
        )
        .code,
        2
    );
    assert!(run(
        &root,
        &["record-task", "375", "T05", &src, "--as", "spec-fidelity"]
    )
    .stdout
    .contains("CLEAR recorded for 375-x T05 (0 decision(s))"));
    let empty = write_json(&root, "e.json", &json!({}));
    assert_eq!(
        run(
            &root,
            &["record-task", "375", "T05", &empty, "--as", "spec-fidelity"]
        )
        .code,
        1
    );
    let key = "## T06 the wells";
    let block = super::sections::block_digest("## T06 the wells\n\n- a well by the kitchen\n");
    let src = write_json(
        &root,
        "b.json",
        &json!({"blocks": {key: block}, "decisions": []}),
    );
    assert!(run(
        &root,
        &["record-blocks", "375", &src, "--as", "spec-fidelity"]
    )
    .stdout
    .contains("for 1 block(s)"));
    let slimmed = run(&root, &["slim", "375"]);
    assert!(
        slimmed.stdout.contains("its verdicts kept"),
        "{}",
        slimmed.stderr
    );
    assert_eq!(run(&root, &["slim", "999"]).code, 2);
    // a record that cannot be written is said
    let kept = karo_records::features::review_record::path(&root.join("specs/open/features/375-x"));
    read_only(&kept, true);
    let refused = run(&root, &["slim", "375"]);
    read_only(&kept, false);
    assert!(refused.stderr.starts_with("slim: "), "{}", refused.stderr);
    let without = feature_at(&root, Some("# x\n"), None, "376-y");
    assert_eq!(run(&root, &["slim", "376"]).stdout, "");
    assert!(without.is_dir());
}

#[test]
fn archive_and_accept_verbs() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    assert!(run(&root, &["archive", "375"])
        .stdout
        .contains("0 task section(s) moved"));
    task_files(&dir, "- [x] T05 the bath\n- [ ] T06 the wells\n");
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    let said = run(&root, &["archive", "375"]).stdout;
    assert!(said.contains("1 task section(s) moved to 375-x/plan-done.md: T05"));
    // ...and the ticked line stays where it is: no list is archived beside the plan
    assert!(!dir.join("tasks-done.md").exists());
    std::fs::write(dir.join("tasks-done.md"), "- [x] T07 x\n").unwrap();
    // a split feature's archive folded into its parts, and a fold that cannot write is the verb's failure
    std::fs::create_dir_all(dir.join("archive")).unwrap();
    std::fs::write(dir.join("archive/tasks-done"), "in the way").unwrap();
    let fold = run(&root, &["archive", "375"]);
    assert_eq!(fold.code, 1);
    assert!(
        fold.stderr.starts_with("plan-archive: ") && fold.stderr.contains("archive/tasks-done"),
        "{}",
        fold.stderr
    );
    std::fs::remove_dir_all(dir.join("archive")).unwrap();
    std::fs::remove_file(dir.join("tasks-done.md")).unwrap();
    task_files(&dir, "- [ ] T06 the wells\n");
    assert_eq!(run(&root, &["arbiter-accept", "999", "x"]).code, 2);
    let trigger = "round:spec-fidelity|plan:375-x#T06@3";
    assert_eq!(run(&root, &["arbiter-accept", "375", trigger]).code, 2);
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!("{}\n", json!({"trigger": trigger, "ruling": "accept"})),
    )
    .unwrap();
    assert!(run(&root, &["arbiter-accept", "375", trigger])
        .stdout
        .contains("recorded CLEAR on"));
    assert_eq!(run(&root, &["arbiter-accept", "375", "no-such"]).code, 1);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn the_push_verb_lists_what_it_owes() {
    let root = repo();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let dir = feature_at(&root, Some(PLAN), None, "001-a");
    task_files(&dir, TASKS.replace("- [ ] T01", "- [x] T01"));
    plan_files(&dir, PLAN);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let owed = run(&root, &["push"]);
    assert_eq!(owed.code, 1);
    assert!(owed
        .stdout
        .starts_with("specs/open/features/001-a\tplan-review-missing\t"));
    assert_eq!(run(&root, &["push", "HEAD..HEAD"]).code, 0);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_tick_is_refused_then_escaped_only_with_a_reason_and_recorded() {
    let dir = feature(Some(PLAN), None);
    let root = dir.parent().unwrap().parent().unwrap().to_owned();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let spec = dir.display().to_string();
    let ask = |escaped: Option<&str>| super::tick_gate(&dir, &root, escaped, "T01");
    let (ok, refused) = ask(None);
    assert!(
        !ok && refused.contains("no current CLEAR review") && refused.contains("make plan-verdict")
    );
    assert!(ask(Some("x")).1.contains("needs a REASON"));
    let (ok, passed) = ask(Some("a superseded plan nobody implements"));
    assert!(ok && passed.contains("BYPASSED"));
    let month = std::fs::read_dir(karo_records::records::log_dir(&root, "bypass-log"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let entries: Vec<_> = std::fs::read_dir(month).unwrap().flatten().collect();
    assert_eq!(entries.len(), 1);
    assert!(std::fs::read_to_string(entries[0].path())
        .unwrap()
        .contains("a superseded plan"));
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN));
    assert_eq!(
        run(&root, &["record", &spec, &src, "--as", "spec-fidelity"]).code,
        0
    );
    assert_eq!(ask(None), (true, String::new()));
}

// The bypass records of `root`, oldest first.
fn bypass_records(root: &Path) -> Vec<Value> {
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(karo_records::records::log_dir(root, "bypass-log"))
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|month| std::fs::read_dir(month.path()).unwrap().flatten())
            .map(|e| e.path())
            .collect();
    files.sort();
    files
        .iter()
        .map(|f| serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap())
        .collect()
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.escape_when_held.
#[test]
fn an_escape_is_dropped_where_the_gate_owes_nothing_and_its_record_carries_what_was_held() {
    // a standing reason is carried on where the gate owes nothing, and its record would then name a cause the gate never had: so a clean
    // gate honors no escape, and an honored one records what was held
    let root = repo();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let top = root.display().to_string();
    let spec = dir.display().to_string();
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    assert_eq!(
        run(&root, &["record", &spec, &src, "--as", "spec-fidelity"]).code,
        0
    );
    task_files(
        &dir,
        "- [x] T05 the bath
",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "reviewed"]);
    let range = format!("{base}..HEAD");
    let ask = |escaped: &str| super::tick_gate(&dir, &root, Some(escaped), "T05");
    // clean: a standing reason and a bare token alike are told to go, the tick proceeds and nothing is recorded
    for carried in ["unfilled template sections of tasks not started", "x"] {
        assert_eq!(
            ask(carried),
            (
                true,
                "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK".to_owned()
            )
        );
    }
    assert_eq!(
        super::tick_gate(&dir, &root, Some(""), "T05"),
        (true, String::new())
    );
    assert_eq!(bypass_records(&root), Vec::<Value>::new());
    // held: the bath's section changed after its review, at the tick and at the push
    plan_files(
        &dir,
        PLAN_TASKS.replace("10 x 8 ft", "30 x 20 ft with a second tub"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "edited"]);
    assert!(ask("the bath is superseded by 380").1.contains("BYPASSED"));
    assert_eq!(
        run(
            &root,
            &[
                "door",
                "bypass-record",
                &top,
                "push",
                "the bath is superseded",
                &range
            ]
        )
        .code,
        0
    );
    let held = json!([{"feature": "specs/open/features/375-x", "rule": "plan-review-stale", "blocks": ["## T05 the bath (amendment 1)"]}]);
    let records = bypass_records(&root);
    assert_eq!(records.len(), 2);
    for record in &records {
        assert_eq!(record["held"], held, "{record}");
    }
    // the tick's record names the task asked for, so `make audit` can count its escapes by task; a push asks none
    for record in &records {
        let task = (record["target"] == "plan-gate tick 375-x").then(|| json!("T05"));
        assert_eq!(record.get("task"), task.as_ref(), "{record}");
    }
    // a feature held on no block of its own (no record of a review) lists none
    std::fs::remove_file(karo_records::features::review_record::path(&dir)).unwrap();
    assert!(ask("the record is rebuilt next").1.contains("BYPASSED"));
    assert!(bypass_records(&root).iter().any(|r| r["held"]
        == json!([{"feature": "specs/open/features/375-x", "rule": "plan-review-missing", "blocks": []}])));
}

#[test]
fn the_door_keeps_only_the_push_s_bypass_record_and_the_tick_s_asks_are_public() {
    // the door's two verbs are `plan-gate.sh`'s bypass record and the review-round guard's active task; what the tick asks of the plan it
    // asks in process
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let top = root.display().to_string();
    assert_eq!(
        run(
            &root,
            &["door", "bypass-record", &top, "push", "a reason given"]
        )
        .code,
        0
    );
    assert_eq!(run(&root, &["door", "task-sections"]).code, 2);
    // the review-round guard's question
    assert_eq!(
        run(&root, &["door", "active-task", &top]).stdout,
        "[null,\"\"]\n"
    );
    assert_eq!(
        super::approach_refusal(&dir, &root, "T05", None, true),
        None
    );
    assert_eq!(super::archive_finished(&dir), Vec::<String>::new());
    assert!(!super::section_wording_only("x"));
}

#[test]
fn the_approach_verbs_record_their_run() {
    let root = repo();
    let dir = feature_at(&root, Some("## T05 x\n"), None, "375-x");
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "## A. x\n\n1. one\n",
    )
    .unwrap();
    let refused = run(&root, &["approach", "owed", "375", "T05"]);
    assert_eq!(refused.code, 1);
    assert!(refused.stdout.contains("no `### T05 Approach`"));
    plan_files(&dir, "## T05 x\n\n### T05 Approach\n\n1. **a** b\n");
    assert_eq!(run(&root, &["approach", "owed", "375", "T05"]).stdout, "");
    assert_eq!(run(&root, &["approach", "ruled", "x"]).stdout, "");
    assert_eq!(
        run(&root, &["approach", "owe-in-flight", "x", "B"]).stdout,
        ""
    );
    assert_eq!(run(&root, &["approach", "nonsense"]).code, 2);
    let usage = std::fs::read_to_string(root.join(".git/tool-usage.jsonl")).unwrap();
    assert!(
        usage.contains("\"tool\": \"approach_gate\"") && usage.contains("\"outcome\": \"refused\"")
    );
}

#[test]
fn the_records_are_written_with_one_space_and_a_newline() {
    assert_eq!(
        super::pretty(&json!({"a": [1], "é": {}})),
        "{\n \"a\": [\n  1\n ],\n \"é\": {}\n}\n"
    );
    assert_eq!(super::today().len(), 10);
    assert_eq!(super::now_utc().len(), 20);
}

#[test]
fn a_tree_with_no_dev_directory_records_no_bypass() {
    let root = scratch("nodev");
    super::bypass_record(&root, "push", "a reason given", None, None);
    assert!(!root.join("dev").exists() && !root.join(".git").exists());
}

// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn the_verbs_report_what_is_owed_after_and_read_the_active_feature() {
    let root = repo();
    let dir = feature_at(
        &root,
        Some("# p\n\n### T05 Decisions\n\n**D1 - x.** first\n"),
        None,
        "375-x",
    );
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "## A. x\n\n1. one\n\n## B. y\n\n1. two\n",
    )
    .unwrap();
    let key = "### T05 Decisions";
    let first = super::sections::block_digest("### T05 Decisions\n\n**D1 - x.** first\n");
    let src = write_json(
        &root,
        "a.json",
        &json!({"blocks": {key: first}, "decisions": []}),
    );
    assert_eq!(
        run(
            &root,
            &["record-blocks", "375", &src, "--as", "spec-fidelity"]
        )
        .code,
        0
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "reviewed"]);
    let changed = "### T05 Decisions\n\n**D1 - x.** a wholly different rule stated here\n";
    plan_files(&dir, format!("# p\n\n{changed}"));
    let src = write_json(
        &root,
        "b.json",
        &json!({"blocks": {key: super::sections::block_digest(changed)}, "decisions": []}),
    );
    assert!(run(
        &root,
        &["record-blocks", "375", &src, "--as", "spec-fidelity"]
    )
    .stdout
    .contains("approach owed: re-decided:"));
    std::fs::write(&src, "not json").unwrap();
    assert_eq!(
        run(
            &root,
            &["record-blocks", "375", &src, "--as", "spec-fidelity"]
        )
        .code,
        1
    );
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/open/features/375-x\"}",
    )
    .unwrap();
    assert!(super::active_feature(&root).is_some_and(|d| d.ends_with("375-x")));
    // the review-round guard's door question names it too
    let top = root.display().to_string();
    assert!(run(&root, &["door", "active-task", &top])
        .stdout
        .contains("375-x"));
    assert!(run(&root, &["approach", "ruled", "red-gate@1"])
        .stdout
        .contains("approach owed: red-gate@1"));
    assert_eq!(super::cli(&["no-such-verb".to_owned()], &root).code, 2);
}

#[test]
fn what_the_other_tools_ask_of_the_plan_answers_nothing_on_an_empty_tree() {
    let root = crate::checks::scratch("plan-asked");
    assert_eq!(super::owe_in_flight(&root, "t", "B"), None);
    assert_eq!(super::active_feature(&root), None);
    assert_eq!(super::resolve_feature("999", &root), None);
    assert_eq!(super::approach_ruled(&root, "t"), None);
    assert!(super::arbiter_accept_listed(&root, "t").blocks.is_empty());
}

// A TICK ASKS ITS OWN TASK'S SECTION AND WHAT IT CITES, and no other block: not a ticked task's section, one outside every task's
// section, or an open task's, which its own tick asks. A tick that asked the whole feature would be refused on other tasks'
// work.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_tick_answers_for_its_own_section_the_ticked_ones_and_the_shared_blocks() {
    let root = repo();
    let template = PLAN_TASKS.replace(
        "## T05 the bath (amendment 1)",
        "## T05 (<why: the finding>)",
    );
    let dir = feature_at(&root, Some(&template), None, "375-x");
    let boxes = "# Tasks\n\n- [ ] T05 the bath\n- [ ] T06 the wells\n";
    task_files(&dir, boxes);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &template));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    // T05's builder fills its template - heading and body - and its section is reviewed; T06's is edited, nobody's tick yet
    let plan = PLAN_TASKS
        .replace(
            "- the bath 10 x 8 ft (GUESS)",
            "- the bath 10 x 8 ft (GUESS), measured from the plan",
        )
        .replace(
            "- a well by the kitchen\n",
            "- a well by the kitchen, its depth to be measured\n",
        );
    plan_files(&dir, &plan);
    let sha = run(&root, &["section-sha", "375", "T05"])
        .stdout
        .trim()
        .to_owned();
    let v = write_json(
        &root,
        "t.json",
        &json!({"section_sha256": sha, "decisions": []}),
    );
    assert_eq!(
        run(
            &root,
            &["record-task", "375", "T05", &v, "--as", "spec-fidelity"]
        )
        .code,
        0
    );
    let ask = |t: &str| super::tick_gate(&dir, &root, None, t);
    // neither an open task's section nor T05's own old heading holds T05's tick
    assert_eq!(ask("T05"), (true, String::new()));
    // the builder-stop guard's question: T05 may stop, T06 not; a feature or task with no section, or an unread root, passes
    let top = root.display().to_string();
    assert_eq!(
        run(&root, &["decided", &top, "375", "T05"]),
        crate::Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0
        }
    );
    let held = run(&root, &["decided", &top, "375", "T06"]);
    assert_eq!(held.code, 1);
    assert!(held.stdout.contains("375-x T06: its plan section carries no current CLEAR verdict - run `make decide F=375 T=T06`"), "{}", held.stdout);
    for (f, t) in [("999", "T05"), ("375", "T09")] {
        assert_eq!(run(&root, &["decided", &top, f, t]).code, 0);
    }
    // a deferral that names no filed task holds the stop, whatever the verdict
    let deferred = format!("{plan}\n**Found and left?**\n- a leak in the drain, which floods the bath. Not fixed here: it needs a new pipe.\n");
    plan_files(&dir, &deferred);
    let held = run(&root, &["decided", &top, "375", "T06"]);
    assert!(held.stdout.contains("; and a found-and-left deferral names no filed open task - file it (`make task-add F=375 KIND=<kind>/<domain> TITLE="), "{}", held.stdout);
    plan_files(&dir, &plan);
    // T06's own tick still owes its review
    let (ok, why) = ask("T06");
    assert!(!ok && why.contains("T06 the wells"), "{why}");
    // T06 ticked: its section answers to the push, and a later tick that cites none of it is asked nothing
    task_files(&dir, boxes.replace("- [ ] T06", "- [x] T06"));
    assert_eq!(ask("T05"), (true, String::new()));
    task_files(&dir, boxes);
    // a block outside every task's section, changed: asked of no tick that does not cite it
    plan_files(
        &dir,
        plan.replace(
            "Each tub by a door.",
            "Each tub by a door, and a drain beside it.",
        ),
    );
    assert_eq!(ask("T05"), (true, String::new()));
}

// The steps a walk of `go` is told, in order.
fn walked(go: impl FnOnce()) -> Vec<String> {
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let to = std::sync::Arc::clone(&told);
    let write = move |e: &karo_os::steps::Ended| to.lock().unwrap().push(e.step.clone());
    let first = ("first", std::time::SystemTime::now());
    karo_os::steps::walk(first, std::sync::Arc::new(write), go, |()| 0);
    let told = told.lock().unwrap().clone();
    told
}

// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
// Would catch a step of `make decide` that names none of its time, in the event log one span from its start to its end.
#[test]
fn decide_names_each_of_its_steps() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [ ] T05 the bath\n- [ ] T06 the wells\n");
    plan_files(&dir, PLAN_TASKS);
    let steps = walked(|| assert_eq!(run(&root, &["decide", "375", "T05"]).code, 0));
    let own = [
        "first",
        "decide:lint",
        "decide:approach",
        "decide:questions",
        "decide:change",
        "decide:cited",
        "decide:checklist",
        "decide:rule",
        "decide:bundle",
        "decide:told",
    ];
    assert_eq!(steps, own);
    feature_at(
        &root,
        Some("## T05 x\n\nthe GM said \"not in the request at all\".\n"),
        None,
        "376-y",
    );
    let refused = walked(|| assert_eq!(run(&root, &["decide", "376", "T05"]).code, 2));
    assert_eq!(refused.last().unwrap(), "decide:size");
}

// Catches a verb `answer` takes and the usage line does not name.
#[test]
fn the_usage_line_names_request_split() {
    assert!(super::USAGE.contains("| request-split <feature> |"));
}

// Catches a nit of a task with no record voiding something, and a plan's section told where there is only its stub or none.
#[test]
fn a_feature_with_nothing_recorded_voids_and_shows_nothing() {
    let root = repo();
    let dir = feature_at(
        &root,
        Some("# Plan\n\n### T01 x\n\nthe way\n"),
        None,
        "999-x",
    );
    assert_eq!(super::arbiter_nit_listed(&dir, "T01", "a", "b"), Ok(vec![]));
    let shown = super::show::task_section(&dir, "T01").unwrap();
    assert!(shown.0 == "plan.md" && shown.1.contains("the way"));
    assert_eq!(super::show::task_section(&dir, "T02"), None);
    assert!(!super::filed::unchanged(&dir, "T01"));
}
