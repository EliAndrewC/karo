// The decider over a tree on disk and a fixture transcript. `tests/hooks/test-feature-approval-hooks.sh` tests the hook as a
// session runs it.

use std::fmt::Write as _;
use std::path::Path;

use serde_json::json;

use super::{decide, form_problem, is_new, judge, judge_staging, problem, standing, why};
use crate::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::launcher as launcher_says;

mod push;
mod unreached;

const QUOTE: &str = "please file the widget cache";

// The repository is held in memory: no process is started, and the guard's own questions to git are answered from it.
fn git(dir: &str, args: &[&str]) {
    assert!(karo_os::testkit::git::run(dir, args).ok(), "git {args:?}");
}

fn spec(root: &str, feature: &str, text: &str) {
    let d = format!("{root}/specs/open/features/{feature}");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(format!("{d}/spec.md"), text).unwrap();
}

fn line(words: &str) -> String {
    format!("# x\n\n**Approved**: the GM, 2026-11-08, \"{words}\"\n")
}

// A repository holding feature 376 and 377, and a transcript of what the GM typed.
fn repo(tag: &str) -> (karo_os::tempdir::TempDir, String, String) {
    repo_with(tag, &[])
}

// `repo` with more specs in its first commit and `origin/main` at it. One commit rather than two for a push test's base keeps
// each test under the tenth of a second a unit test may take.
fn based(tag: &str, specs: &[(&str, &str)]) -> (karo_os::tempdir::TempDir, String, String) {
    let made = repo_with(tag, specs);
    git(&made.1, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    made
}

fn repo_with(tag: &str, specs: &[(&str, &str)]) -> (karo_os::tempdir::TempDir, String, String) {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-approval-{tag}"));
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    spec(&at, "376-older", "# 376\n");
    spec(&at, "377-held", "# 377\n");
    for (feature, text) in specs {
        spec(&at, feature, text);
    }
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "one"]);
    let transcript = format!("{at}/.git/t.jsonl");
    let typed = json!({"type": "user", "origin": {"kind": "human"}, "promptSource": "typed", "message": {"content": format!("Yes, {QUOTE} now")}});
    std::fs::write(&transcript, typed.to_string()).unwrap();
    (d, at, transcript)
}

fn run(cmd: &str, at: &str, transcript: &str) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "transcript_path": transcript, "tool_input": {"command": cmd}}),
    };
    judge(&e, &Session::from_input(&e.input), at)
}

fn commit(at: &str, message: &str) {
    git(at, &["add", "."]);
    git(at, &["commit", "-q", "-m", message]);
}

// The feature directory `from` moved to `to` in the tree and the index, as `git mv` leaves it.
fn moved(at: &str, from: &str, to: &str) {
    let to = Path::new(at).join(to);
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::rename(Path::new(at).join(from), to).unwrap();
    git(at, &["add", "."]);
}

fn run_push(at: &str, transcript: &str) -> Vec<Answer> {
    run("scripts/sync-with-main.sh done", at, transcript)
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn an_approval_needs_its_line_three_words_and_the_gms_own_message() {
    let said = [format!("yes, {QUOTE} now")];
    assert_eq!(problem("# no line\n", &said), "no-line");
    assert_eq!(problem(&line("ok go"), &said), "short");
    assert_eq!(
        problem(&line("something he never wrote"), &said),
        "not-found"
    );
    assert_eq!(problem(&line(QUOTE), &said), "");
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.hidden_task.
#[test]
fn every_reason_has_its_words() {
    for (kind, words) in [
        ("no-line", "no approval line"),
        ("short", "under three words"),
        ("not-found", "in no message"),
        ("reopened", "closed before"),
        ("reopened-not-found", "reopened and left open"),
        ("hidden-open", "an unticked task added"),
        (
            "hidden-open-not-found",
            "a task added under a closed status",
        ),
        ("other-kind", "other-kind"),
    ] {
        assert!(why(kind, "p").contains(words), "{kind}");
    }
    // a feature closed only because its one open box was the GM review is not the pusher's to close again
    for kind in ["reopened-gm-box", "reopened-gm-box-unasked"] {
        let said = why(kind, "p");
        assert!(said.contains("the GM's to tick") && !said.contains("finish"));
    }
    // an unasked close check is kept in the kind for the guard log, not said
    assert_eq!(
        why("reopened-gm-box-unasked", "p"),
        why("reopened-gm-box", "p")
    );
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn a_new_feature_is_refused_without_an_approval() {
    let (_dir, at, tr) = repo("new");
    spec(&at, "380-widget", "# 380\n");
    let got = run("git add specs/open/features/380-widget/spec.md", &at, &tr);
    assert!(
        refused(
            &got,
            "specs/open/features/380-widget/spec.md: no approval line"
        ) && refused(&got, "There is no escape variable")
    );
    assert!(refused(&got, "This command itself touches a spec.md"));
    spec(&at, "380-widget", &line("something he never wrote"));
    let not_found = run("git add -A", &at, &tr);
    assert!(
        refused(&not_found, "in no message the GM wrote") && refused(&not_found, "standing words")
    );
    spec(&at, "380-widget", &line(QUOTE));
    assert!(run("git add -A", &at, &tr).is_empty());
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn only_a_new_feature_at_or_above_the_first_number_is_judged() {
    let (_dir, at, tr) = repo("old");
    spec(&at, "370-older", "# 370\n");
    assert!(run("git add -A", &at, &tr).is_empty());
    git(&at, &["add", "."]);
    git(&at, &["commit", "-q", "-m", "two"]);
    spec(&at, "377-held", "# changed\n");
    assert!(run("git add -A", &at, &tr).is_empty());
    assert!(run("ls", &at, &tr).is_empty());
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash"}),
    };
    assert!(decide(&none, &Session::from_input(&none.input)).is_empty());
    let no_cmd = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "note": "git add"}),
    };
    assert!(decide(&no_cmd, &Session::from_input(&no_cmd.input)).is_empty());
}

// A commit or push that stages no new feature never reads the transcript, which takes seconds on a long session's. A new spec
// still reads it.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn a_commit_staging_no_new_feature_reads_no_transcript() {
    let (_dir, at, tr) = based("lazy", &[]);
    let judged = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "transcript_path": tr, "tool_input": {"command": cmd}}),
        };
        let session = Session::from_input(&e.input);
        let got = judge(&e, &session, &at);
        (got, session.reads.get())
    };
    assert_eq!(judged("git -C . commit -q -m x").1, 0);
    assert_eq!(judged("scripts/sync-with-main.sh done").1, 0);
    spec(&at, "380-widget", &line(QUOTE));
    let (got, reads) = judged("git add -A");
    assert!(got.is_empty() && reads == 1);
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn a_commit_is_read_from_the_index_unless_it_takes_the_tree() {
    let (_dir, at, _) = repo("index");
    spec(&at, "381-index", &line(QUOTE));
    git(&at, &["add", "."]);
    std::fs::write(
        format!("{at}/specs/open/features/381-index/spec.md"),
        "# no line now\n",
    )
    .unwrap();
    let said = [format!("yes, {QUOTE}")];
    let asked = || &said[..];
    assert!(judge_staging("git commit -m x", &at, asked).is_empty());
    assert_eq!(
        judge_staging("git commit -a -m x", &at, asked)[0].0,
        "no-line"
    );
    assert!(judge_staging("git commit -m x", "/no/such/dir", asked).is_empty());
}

// A commit naming paths takes their copies on disk, whatever is staged, so a line dropped after the staging is seen.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
#[test]
fn a_commit_naming_paths_is_read_from_the_disk() {
    let (_dir, at, _) = repo("named");
    let on_disk = |text: &str| spec(&at, "381-named", text);
    on_disk(&line(QUOTE));
    git(&at, &["add", "."]);
    on_disk("# no line now\n");
    let said = [format!("yes, {QUOTE}")];
    let kinds = |cmd: &str| -> Vec<String> {
        let bad = judge_staging(cmd, &at, || &said[..]);
        bad.into_iter().map(|(kind, _)| kind).collect()
    };
    for named in [
        "git commit -m x -- specs/open/features/381-named/",
        "git commit -m x specs/open/features/381-named/spec.md",
        "git commit -i -m x -- specs/open/features/381-named/spec.md",
        // the staged copy is committed, then the one on disk staged
        "git commit -m x && git add specs",
    ] {
        assert_eq!(kinds(named), ["no-line"], "{named}");
    }
    assert!(kinds("git commit -m 'x -- specs/open/features/381-named/'").is_empty());
    // the other way round: the bad copy is the staged one
    git(&at, &["add", "."]);
    on_disk(&line(QUOTE));
    assert_eq!(kinds("git commit -m x"), ["no-line"]);
    assert_eq!(kinds("git commit -m x && git add specs"), ["no-line"]);
    assert!(kinds("git commit -m x -- specs/open/features/381-named/").is_empty());
    assert!(kinds("git add specs && git commit -m x").is_empty());
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn a_rename_a_renumber_and_a_copy() {
    let (_dir, at, _) = repo("rename");
    assert!(!is_new(&at, "specs/open/features/377-held/spec.md", "held"));
    assert!(is_new(&at, "specs/open/features/390-new/spec.md", "new"));
    assert!(is_new(&at, "specs/open/features/391-held/spec.md", "held"));
    git(
        &at,
        &[
            "rm",
            "-q",
            "--cached",
            "specs/open/features/377-held/spec.md",
        ],
    );
    assert!(!is_new(&at, "specs/open/features/393-held/spec.md", "held"));
    git(&at, &["add", "specs/open/features/377-held/spec.md"]);
    std::fs::rename(
        format!("{at}/specs/open/features/377-held"),
        format!("{at}/specs/open/features/392-held"),
    )
    .unwrap();
    assert!(!is_new(&at, "specs/open/features/392-held/spec.md", "held"));
    git(&at, &["add", "-A"]);
    assert!(!is_new(&at, "specs/open/features/392-held/spec.md", "held"));
}

// Catches the commit of a moved feature refused as a new one when it is run from another repository: the spec's old directory is gone, and
// the session's own repository holds no such spec. One truly new there is still asked for its approval.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
#[test]
fn a_moved_feature_committed_from_another_repository_is_not_new() {
    let (_dir, at, _) = repo("moved-there");
    let (_other, here, _) = repo("moved-here");
    git(
        &here,
        &[
            "mv",
            "specs/open/features/377-held",
            "specs/open/features/300-other",
        ],
    );
    git(&here, &["commit", "-q", "-m", "none of that name"]);
    moved(
        &at,
        "specs/open/features/377-held",
        "specs/open/features/377-held",
    );
    // too little left alike for git to call it a rename
    let to = format!("{at}/specs/open/features/377-held/spec.md");
    std::fs::write(to, "another text of the same feature\n").unwrap();
    git(&at, &["add", "-A"]);
    let cmd = format!("cd {at} && git commit -m x");
    let none: [String; 0] = [];
    assert_eq!(judge_staging(&cmd, &here, || &none[..]), []);
    spec(&at, "390-new", "# new\n");
    git(&at, &["add", "-A"]);
    let new = judge_staging(&cmd, &here, || &none[..]);
    assert_eq!(new.len(), 1);
    assert!(new[0].1.contains("390-new"));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.asked_is_approved.
#[test]
fn an_issue_filed_for_the_gm_is_approved_by_his_standing_words() {
    let std = "you should treat features that I have asked to be filed as automatic approval";
    let req = "# Request: EliAndrewC/karo#7\n\n**[gm-assistant]** the body\n";
    assert!(standing(&line(std), req));
    // the heading quoted further down files nothing
    let later = format!("# Request: my own idea\n\nLike this one:\n\n{req}");
    assert!(!standing(&line(std), &later));
    assert!(
        !standing(&line(std), "# Request: other\n**[gm-assistant]**")
            && !standing(&line("other words here"), req)
    );
    let (_dir, at, tr) = repo("standing");
    spec(&at, "382-issue", &line(std));
    std::fs::write(
        format!("{at}/specs/open/features/382-issue/request.md"),
        req,
    )
    .unwrap();
    assert!(run("git add -A", &at, &tr).is_empty());
}

const OVERFLOW: &str = "# x\n\n**Approved**: overflow of 477 (the GM, 2026-12-18)\n";

// `repo` with a feature 477 of `n` tasks, half of them archived, its spec `spec_477`.
fn overflowed(tag: &str, n: usize, spec_477: &str) -> (karo_os::tempdir::TempDir, String, String) {
    let made = repo_with(tag, &[("477-long", spec_477)]);
    let boxes = |from: usize, to: usize| -> String {
        (from..=to).fold(String::new(), |mut folded, i| {
            let _ = writeln!(folded, "- [x] T{i:02} x");
            folded
        })
    };
    let d = format!("{}/specs/open/features/477-long", made.1);
    karo_os::testkit::tasks::put(std::path::Path::new(&d), boxes(n / 2 + 1, n));
    std::fs::write(format!("{d}/tasks-done.md"), boxes(1, n / 2)).unwrap();
    made
}

fn mapped(at: &str, line: &str) {
    std::fs::write(format!("{at}/specs/task-map.tsv"), line).unwrap();
}

// The successor that `make task-move` claimed is committed on its overflow line, the transcript never read.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
#[test]
fn a_successor_the_move_claimed_needs_no_words_of_the_gm() {
    let (_dir, at, tr) = overflowed("moved", 99, "# 477\n");
    mapped(&at, "477 T9\t492 T01\t2026-12-18\n");
    spec(&at, "492-long-3", OVERFLOW);
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "transcript_path": tr, "tool_input": {"command": "git add -A"}}),
    };
    let session = Session::from_input(&e.input);
    assert!(judge(&e, &session, &at).is_empty());
    assert_eq!(session.reads.get(), 0);
    // a plain commit reads the map and the spec from the index
    git(&at, &["add", "specs/open/features/492-long-3"]);
    assert!(refused(
        &run("git commit -m x", &at, &tr),
        "is no successor"
    ));
    git(&at, &["add", "-A"]);
    assert!(run("git commit -m x", &at, &tr).is_empty());
    // the map names 492 alone: a number beside it, or the line naming another feature, is no successor
    git(&at, &["commit", "-q", "-m", "two"]);
    spec(&at, "493-long-4", OVERFLOW);
    assert!(refused(
        &run("git add -A", &at, &tr),
        "specs/open/features/493-long-4/spec.md: is no successor"
    ));
    spec(&at, "493-long-4", &OVERFLOW.replace("477", "377"));
    assert!(refused(&run("git add -A", &at, &tr), "is no successor"));
}

// A successor claimed at the cap, which its predecessor's **Successors**: line names, is committed on its overflow line too.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
#[test]
fn a_successor_claimed_at_the_task_cap_needs_no_words_of_the_gm() {
    let (_dir, at, tr) = overflowed("cap", 98, "# 477\n\n**Successors**: 489, 492\n");
    spec(&at, "492-long-3", OVERFLOW);
    assert!(refused(
        &run("git add -A", &at, &tr),
        "holds fewer than 99 tasks"
    ));
    // the 99th id handed out to another tree, which the cap counts too
    std::fs::write(
        format!("{at}/.git/task-ids.txt"),
        "477-long T99\n490-other T5\nbad\n",
    )
    .unwrap();
    assert!(run("git add -A", &at, &tr).is_empty());
    // a feature claimed any other way still needs the GM's words, and they still approve one
    spec(&at, "492-long-3", "# x\n");
    assert!(refused(
        &run("git add -A", &at, &tr),
        "**Approved**: overflow of <predecessor's number> (the GM, 2026-12-18)"
    ));
    std::fs::remove_dir_all(format!("{at}/specs/open/features/492-long-3")).unwrap();
    for feature in ["477", "999"] {
        spec(&at, "499-new", &OVERFLOW.replace("477", feature));
        assert!(refused(&run("git add -A", &at, &tr), "is no successor"));
    }
    spec(&at, "499-new", &format!("{}{OVERFLOW}", line(QUOTE)));
    assert!(run("git add -A", &at, &tr).is_empty());
}

// The push's and the lint's reading: the line's form alone, and only as printed.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.overflow_line.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.form_at_push.
#[test]
fn the_overflow_line_is_well_formed_only_as_printed() {
    assert_eq!(form_problem(OVERFLOW), "");
    for bad in [
        "**Approved**: overflow of 477\n",
        "**Approved**: overflow of a long feature (the GM, 2026-12-18)\n",
        "see **Approved**: overflow of 477 (the GM, 2026-12-18)\n",
    ] {
        assert_eq!(form_problem(bad), "no-line", "{bad}");
    }
}

const CLOSED: (&str, &str) = (
    "300-closed",
    "# 300\n\n**Status**: Done 2026-10-01 - measured\n",
);
const OPEN: (&str, &str) = ("301-open", "# 301\n\n**Status**: Filed\n");
