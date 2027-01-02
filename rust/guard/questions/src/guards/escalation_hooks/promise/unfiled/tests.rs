// The unfiled Stop rule, on a coordinator's tree of the develop branch layout whose `staging` lacks its filings.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::guards::escalation_hooks::judge;
use karo_check_rounds::checks::git_stdout;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_text::builder_pool::{self, Tree, COORDINATOR};

const FEATURE: &str = "specs/open/features/494-x";
const SWITCHES: &str = karo_text::settings_file::SWITCHES;
const KEPT: &str = "refs/worktree/karo-file-staged-kept";

fn git(dir: &Path, args: &[&str]) {
    let ran = karo_os::testkit::git::run(&dir.to_string_lossy(), args);
    assert!(ran.ok(), "{args:?}: {}", ran.err);
}

fn write(d: &Path, rel: &str, text: &str) {
    let at = d.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// The checkout's coordinator's tree, detached at `staging`'s tip.
fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-unfiled-{tag}"));
    let main = d.canonicalize().unwrap().join("karo");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    karo_os::testkit::tasks::put(&main.join(FEATURE), "- [ ] T01 one\n");
    write(&main, SWITCHES, "");
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);
    git(&main, &["branch", "staging"]);
    let tree = main.join(".worktrees/coordinator");
    let at = tree.to_string_lossy().into_owned();
    git(
        &main,
        &["worktree", "add", "-q", "--detach", &at, "staging"],
    );
    let entry = Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&main.join(".git"), &[entry]).unwrap();
    d.hold(tree)
}

fn checkout(d: &Path) -> PathBuf {
    d.ancestors().nth(2).unwrap().to_path_buf()
}

fn commit(d: &Path, text: &str, subject: &str) {
    karo_os::testkit::tasks::put(&d.join(FEATURE), text);
    git(d, &["add", FEATURE]);
    git(d, &["commit", "-q", "-am", subject]);
}

// What the Stop on `last` refuses, the harness listing `tasks` as running, no hold said before it.
fn stop(d: &Path, last: &str, tasks: &Value) -> String {
    crate::guards::escalation_hooks::write_fields(d, &[(super::SAID, String::new())]);
    again(d, last, tasks)
}

// [`stop`], the holds said before it kept in mind.
fn again(d: &Path, last: &str, tasks: &Value) -> String {
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "transcript_path": d.join("none.jsonl"),
            "last_assistant_message": last, "background_tasks": tasks}),
    };
    let got = judge(&e, &Session::from_input(&e.input), d);
    let [Answer::Refuse(text)] = &got[..] else {
        assert!(got.is_empty(), "{got:?}");
        return String::new();
    };
    text.clone()
}

fn idle(d: &Path) -> String {
    stop(d, "Done.", &json!([]))
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_coordinator_s_unfiled_commits_hold_the_stop() {
    let d = world("commits");
    assert_eq!(idle(&d), "");
    commit(&d, "- [ ] T01 one\n- [ ] T02 two\n", "494 T02: its line");
    let got = idle(&d);
    assert!(got.starts_with("FILINGS NOT FILED"), "{got}");
    assert!(got.contains("494 T02: its line"), "{got}");
    assert!(got.contains("make file-staged COMMITTED=1"), "{got}");
    // the same change on `staging` under another commit is filed
    let main = checkout(&d);
    git(&main, &["checkout", "-q", "staging"]);
    write(&main, "other.md", "x\n");
    git(&main, &["add", "other.md"]);
    git(&main, &["commit", "-q", "-m", "another hand-in"]);
    let head = git_stdout(&d, &["rev-parse", "HEAD"]);
    git(&main, &["cherry-pick", &head]);
    assert_eq!(idle(&d), "");
}

// A tracked edit of the files the coordinator keeps holds it; an agent's draft of another file does not.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_coordinator_s_unfiled_edits_hold_the_stop() {
    let d = world("edits");
    write(&d, SWITCHES, "x = 1\n");
    assert_eq!(idle(&d), "");
    karo_os::testkit::tasks::put(&d.join(FEATURE), "- [ ] T01 one, corrected\n");
    let got = idle(&d);
    assert!(got.contains(FEATURE) && !got.contains(SWITCHES), "{got}");
    assert!(got.contains("make file-staged MSG="), "{got}");
    // staged is unfiled all the same
    git(&d, &["add", FEATURE]);
    assert!(idle(&d).contains(FEATURE));
}

// A new file the coordinator keeps, not yet added, holds it too, and the filing names it, since a filing takes a new file under `specs/`
// only by its name: a feature's task, a standalone task, a part of the reviewer notes. A file of a feature HEAD lacks may be a draft, and
// one the coordinator does not keep is an agent's.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_coordinator_s_new_files_hold_the_stop() {
    let d = world("new");
    write(&d, "specs/open/features/495-y/tasks/F495.T01.md", "x\n");
    write(&d, "specs/open/features/494-x/notes.txt", "x\n");
    assert_eq!(idle(&d), "");
    for rel in [
        "specs/open/features/494-x/tasks/F494.T05.md",
        "specs/open/standalone-tasks/S7.md",
        "docs/process/reviewer-notes/part-9.md",
    ] {
        write(&d, rel, "x\n");
        let got = idle(&d);
        let command = format!("make file-staged MSG=\"<subject>\" FILES=\"{rel}\"");
        assert!(got.contains(&command), "{rel}: {got}");
        let draft = ["495-y", "notes.txt"].iter().any(|p| got.contains(p));
        assert!(!draft, "{got}");
        // committed, it is held as a commit; filed, it passes
        git(&d, &["add", rel]);
        git(&d, &["commit", "-q", "-m", "the new file"]);
        assert!(idle(&d).contains("make file-staged COMMITTED=1"));
        git(&d, &["update-ref", "refs/heads/staging", "HEAD"]);
        assert_eq!(idle(&d), "");
    }
}

// A commit a filing held back is kept by ref until what it owes is paid; one made after it is not.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_held_directory_passes() {
    let d = world("held");
    commit(&d, "- [ ] T01 one\n- [ ] T02 two\n", "the held one");
    git(&d, &["update-ref", KEPT, "HEAD"]);
    assert_eq!(idle(&d), "");
    commit(&d, "- [ ] T02 two\n- [ ] T03 three\n", "a later one");
    let got = idle(&d);
    assert!(got.contains("a later one"), "{got}");
    assert!(!got.contains("the held one"), "{got}");
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_running_filing_passes() {
    let d = world("running");
    commit(&d, "- [ ] T02 two\n", "unfiled");
    let shell = |c: &str| json!({"id": "b1", "type": "shell", "command": c});
    for (t, passes) in [
        (shell("cd /d && make file-staged COMMITTED=1"), true),
        (shell("make -s task-add F=494 TITLE=x"), true),
        (shell("make watchdog"), false),
        (
            json!({"id": "a1", "type": "subagent", "description": "a count"}),
            false,
        ),
        (
            json!({"id": "w1", "type": "workflow", "name": "check-wave"}),
            false,
        ),
    ] {
        let got = stop(&d, "Done.", &json!([t]));
        assert_eq!(got.is_empty(), passes, "{t}: {got}");
    }
    // a filing started detached is a make of it standing in the tree
    let proc = d.join("proc");
    std::fs::create_dir_all(proc.join("7")).unwrap();
    std::fs::write(proc.join("7/cmdline"), "make\0-s\0file-staged").unwrap();
    std::os::unix::fs::symlink(&*d, proc.join("7/cwd")).unwrap();
    karo_text::env::set(karo_os::session::PROC_ENV, proc.display().to_string());
    assert_eq!(idle(&d), "");
    // and a shell of the session's that runs a script with one, still at a step before it, though the harness's list names it by a variable
    let script = d.join("../late.sh");
    std::fs::write(&script, "sleep 9\nmake -s file-staged MSG=x\n").unwrap();
    let argv = format!("bash\0{}", script.display());
    std::fs::write(proc.join("7/cmdline"), argv).unwrap();
    std::fs::write(proc.join("7/environ"), "CLAUDE_CODE_SESSION_ID=u").unwrap();
    let named = json!([{"id": "b1", "type": "shell", "command": "bash $J/late.sh"}]);
    assert!(!stop(&d, "Done.", &named).is_empty());
    std::fs::write(proc.join("7/environ"), "CLAUDE_CODE_SESSION_ID=t").unwrap();
    assert_eq!(stop(&d, "Done.", &named), "");
    // so is a quiet job at work, whatever it runs just now; its failure is the session's or a helper's to mend
    let quiet = ["karo-gate", "lane", karo_lane::quiet_job::FLAG, "j"].join("\0");
    std::fs::write(proc.join("7/cmdline"), quiet).unwrap();
    assert!(!idle(&d).is_empty());
    let common = karo_text::layout::common_dir(&d).unwrap();
    karo_lane::quiet_job::write(&common, "j", "file S9", 7).unwrap();
    assert_eq!(idle(&d), "");
    std::fs::remove_dir_all(&proc).unwrap();
    // another process's filing holds the tree's commit lock
    let own = git_stdout(&d, &["rev-parse", "--absolute-git-dir"]);
    let lock = Path::new(&own).join("karo-clone-commit.lock");
    let held = karo_os::tool::flock_within(&lock, 5.0);
    let held = held.unwrap().unwrap();
    assert_eq!(idle(&d), "");
    assert!(karo_os::tool::flock(&held, "-u"));
    assert!(!idle(&d).is_empty());
}

// `make stop-pass` passes the hold over the commits it named; another commit is held again.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_pass_stands_for_the_commits_it_named() {
    let d = world("pass");
    commit(&d, "- [ ] T02 two\n", "unfiled");
    assert!(idle(&d).contains("make stop-pass RULE=unfiled"));
    let words = [
        "stop-pass",
        &d.to_string_lossy(),
        "unfiled",
        "the GM reads it",
    ];
    let said = crate::guards::escalation_hooks::owed::cli(&words.map(str::to_owned));
    assert_eq!(said.unwrap().code, 0);
    assert_eq!(idle(&d), "");
    commit(&d, "- [ ] T02 two\n- [ ] T03 three\n", "a later one");
    assert!(idle(&d).contains("a later one"));
}

// 2026-12-30: at the usage cap, where neither the filing nor `make stop-pass` could run, the same hold was said 21 times. It is said
// once, and again where the commits change or the GM writes: a prompt, or a message sent while the session works.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_hold_is_said_once_until_the_commits_change_or_the_gm_writes() {
    let d = world("once");
    let next = || again(&d, "Waiting on the cap.", &json!([]));
    let wrote = |rec: Value| {
        let at = d.join("none.jsonl");
        let old = std::fs::read_to_string(&at).unwrap_or_default();
        std::fs::write(at, format!("{old}{rec}\n")).unwrap();
    };
    commit(&d, "- [ ] T02 two\n", "533 filed");
    assert!(next().contains("533 filed"));
    assert_eq!([next(), next()].concat(), "");
    // the hook's own echo, a task's end and a tool's result are no words of the GM's
    for rec in [
        json!({"type": "user", "isMeta": true, "timestamp": "2026-12-30T20:26:56Z", "message": {"content": [{"type": "text", "text": "Stop hook feedback"}]}}),
        json!({"type": "user", "origin": {"kind": "task-notification"}, "timestamp": "2026-12-30T20:27:00Z", "message": {"content": "<task-notification>"}}),
        json!({"type": "user", "timestamp": "2026-12-30T20:27:01Z", "message": {"content": [{"type": "tool_result", "tool_use_id": "t", "content": "ok"}]}}),
    ] {
        wrote(rec);
        assert_eq!(next(), "");
    }
    wrote(
        json!({"type": "user", "origin": {"kind": "human"}, "timestamp": "2026-12-30T20:29:13Z", "message": {"content": "file it"}}),
    );
    assert!(next().contains("533 filed"));
    assert_eq!(next(), "");
    wrote(
        json!({"type": "attachment", "timestamp": "2026-12-30T20:29:50Z", "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "prompt": "go on"}}),
    );
    assert!(next().contains("533 filed"));
    assert_eq!(next(), "");
    commit(&d, "- [ ] T02 two\n- [ ] T03 three\n", "a later one");
    assert!(next().contains("a later one"));
    assert_eq!(next(), "");
}

// 2027-01-01T02:17Z to 02:29Z and 05:55Z: helpers of the desk at work in the tree had the session held four times over what they were filing. It
// is told once, at its next call; what stood there before the helper began is held, and what the helper leaves at its end.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn what_a_helper_at_work_makes_passes_till_its_end_and_is_told_once() {
    let d = world("helper");
    let common = karo_text::layout::common_dir(&d).unwrap();
    let old = "specs/open/standalone-tasks/S7.md";
    write(&d, old, "x\n");
    let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000);
    let f = std::fs::File::open(d.join(old)).unwrap();
    f.set_modified(long_ago).unwrap();
    let agent = karo_lane_facts::agent::desk::DESK;
    let proc = d.join("proc");
    std::fs::create_dir_all(proc.join("7")).unwrap();
    std::fs::write(proc.join("7/stat"), "7 (claude) S 1").unwrap();
    let env = format!("{}={agent}\0", karo_lane_facts::agent::ENV);
    std::fs::write(proc.join("7/environ"), env).unwrap();
    karo_text::env::set(karo_os::session::PROC_ENV, proc.display().to_string());
    let desk = karo_text::names::lane_dir(&common).join("desk");
    std::fs::create_dir_all(&desk).unwrap();
    let began = karo_os::iso::now() - 5.0;
    let run = json!({"pid": 7, "agent": agent, "t": began, "asks": "a"});
    std::fs::write(desk.join("1.run"), run.to_string()).unwrap();
    // a commit, a removal and a new file of the helper's
    commit(&d, "- [ ] T02 two\n", "the helper's");
    std::fs::remove_dir_all(d.join("specs/open/features")).unwrap();
    write(&d, "docs/process/reviewer-notes/part-9.md", "x\n");
    let got = idle(&d);
    assert!(got.contains(old), "{got}");
    assert!(!got.contains("the helper's") && !got.contains("features"));
    assert!(!got.contains("part-9"), "{got}");
    std::fs::remove_file(d.join(old)).unwrap();
    assert_eq!(idle(&d), "");
    let told = || karo_lane::quiet_job::untold::taken(&common).join("\n");
    let said = told();
    assert!(said.contains("the helper's") && said.contains("part-9"));
    assert_eq!((idle(&d), told()), (String::new(), String::new()));
    // what the session makes itself after that is told too
    write(&d, "docs/process/reviewer-notes/part-8.md", "x\n");
    assert_eq!(idle(&d), "");
    assert!(told().contains("part-8"));
    std::fs::remove_dir_all(&proc).unwrap();
    assert!(idle(&d).contains("the helper's"));
}

// 2027-01-01T05:25Z and 05:31Z: the same two commits were named twice, the filing between them having stopped. The hold gives its reason, once in the
// hour, and work it did not try is held still.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_filing_that_stopped_is_said_once_with_its_reason() {
    let d = world("stopped");
    let own = PathBuf::from(git_stdout(&d, &["rev-parse", "--absolute-git-dir"]));
    let stops = |why: Option<&str>, at: f64| {
        let head = git_stdout(&d, &["rev-parse", "HEAD"]);
        karo_lane::unfiled::ended(&own, &head, why, at);
    };
    commit(&d, "- [ ] T02 two\n", "a withdrawal");
    stops(Some("file-staged: STOPPED - a conflict"), 1.0);
    let got = idle(&d);
    assert!(got.contains("a withdrawal"), "{got}");
    assert!(got.contains("The last filing stopped: STOPPED - a conflict"));
    assert!(!got.contains("Run it now"), "{got}");
    // another commit, its filing stopped too: nothing new to tell
    commit(&d, "- [ ] T02 two\n- [ ] T03 three\n", "a later one");
    stops(Some("file-staged: STOPPED - a conflict, and one more"), 2.0);
    assert_eq!(idle(&d), "");
    // one that no filing tried
    commit(&d, "- [ ] T03 three\n- [ ] T04 four\n", "untried");
    let got = idle(&d);
    assert!(got.contains("untried") && got.contains("a conflict, and one more"));
    assert!(!got.contains("Run it now"), "{got}");
    assert!(!got.contains("a later one"), "{got}");
    // an hour on
    let fields = [(super::STOP, "1 5".to_owned())];
    crate::guards::escalation_hooks::write_fields(&d, &fields);
    assert!(idle(&d).contains("a withdrawal"));
    // one refused before it committed: its reason over the file
    write(&d, "docs/process/reviewer-notes/part-9.md", "x\n");
    git(&d, &["update-ref", "refs/heads/staging", "HEAD"]);
    stops(None, 0.0);
    stops(Some("file-staged: refused - nothing done: a row"), 3.0);
    let got = idle(&d);
    assert!(got.contains("part-9") && got.contains("stopped: refused"));
    commit(&d, "- [ ] T05 five\n", "a withdrawal");
    // a filing that went well leaves no reason
    stops(None, 4.0);
    let got = idle(&d);
    assert!(got.contains("a withdrawal") && got.contains("Run it now"));
}

// Only the coordinator's tree.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn another_tree_is_not_judged() {
    let d = world("other");
    let main = checkout(&d);
    commit(&main, "- [ ] T02 two\n", "main's own");
    assert_eq!(idle(&main), "");
    // the coordinator's tree is judged wherever its turn ends
    commit(&d, "- [ ] T03 three\n", "unfiled");
    let got = idle(&main);
    assert!(got.contains("unfiled"), "{got}");
    assert!(!got.contains("main's own"), "{got}");
}

// An agent that commits in the tree passes what its own work writes - its feature's directory, the logs under
// `.tooling/logs/` - and nothing beside it.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_running_agent_passes_its_own_work_alone() {
    let d = world("agent");
    // its kind and its feature stand in its meta and its prompt, the entry naming neither
    let of = |id: &str, kind: &str, description: &str, prompt: &str| {
        let at = format!("none/subagents/agent-{id}");
        let meta = json!({"agentType": kind, "description": description});
        write(&d, &format!("{at}.meta.json"), &meta.to_string());
        let first = json!({"type": "user", "message": {"role": "user", "content": prompt}});
        write(&d, &format!("{at}.jsonl"), &format!("{first}\n"));
        json!([{"id": id, "type": "subagent"}])
    };
    let mine = of("a1", "spec-cycle", "494: drop a step", "go");
    let prompted = of(
        "a2",
        "spec-cycle",
        "drop a step",
        "FEATURE: specs/open/features/494-x",
    );
    let other = of("a3", "spec-cycle", "496: drop a step", "go");
    let count = of("a4", "measure-reader", "494: a count", "go");
    commit(&d, "- [ ] T02 two\n", "494 T02: its line");
    assert_eq!(stop(&d, "Done.", &mine), "");
    assert_eq!(stop(&d, "Done.", &prompted), "");
    for tasks in [&other, &count] {
        let got = stop(&d, "Done.", tasks);
        assert!(got.contains("494 T02: its line"), "{tasks}: {got}");
    }
    // its feature's directory named, and its files standing, where open features stand, under `specs/open/features/`
    let new = of(
        "a6",
        "spec-cycle",
        "drop a step",
        "read specs/open/features/494-x/spec.md",
    );
    assert_eq!(stop(&d, "Done.", &new), "");
    write(&d, "specs/open/features/494-x/notes.md", "one\n");
    git(&d, &["add", "specs"]);
    assert_eq!(stop(&d, "Done.", &mine), "");
    git(
        &d,
        &["rm", "-q", "-f", "specs/open/features/494-x/notes.md"],
    );
    // the same for an edit, and the cycle's ledger rows pass
    karo_os::testkit::tasks::put(&d.join(FEATURE), "- [ ] T02 two, corrected\n");
    write(&d, ".tooling/logs/review-ledger/2026-12.md", "| a row |\n");
    git(&d, &["add", ".tooling"]);
    assert_eq!(stop(&d, "Done.", &mine), "");
    assert!(stop(&d, "Done.", &other).contains(FEATURE));
    // and for a new task's file
    let new = "specs/open/features/494-x/tasks/F494.T09.md";
    write(&d, new, "x\n");
    assert_eq!(stop(&d, "Done.", &mine), "");
    assert!(stop(&d, "Done.", &other).contains(new));
    std::fs::remove_file(d.join(new)).unwrap();
    // the coordinator's own filing beside it is held, whole where one commit mixes the two
    karo_os::testkit::tasks::put(&d.join("specs/open/features/495-y"), "- [ ] T01 one\n");
    git(&d, &["add", "specs"]);
    git(&d, &["commit", "-q", "-am", "495 T01: filed"]);
    let got = stop(&d, "Done.", &mine);
    assert!(got.contains("495 T01: filed"), "{got}");
    assert!(!got.contains("494 T02"), "{got}");
    // a decision's directory is no agent's own
    git(&d, &["update-ref", KEPT, "HEAD"]);
    write(&d, "docs/process/SOME_IDENT/why.md", "x\n");
    git(&d, &["add", "docs"]);
    git(&d, &["commit", "-q", "-m", "a decision reworded"]);
    assert!(!stop(&d, "Done.", &mine).is_empty());
}

// Writes `text` at `rel` on `staging` in the checkout `main`, committed as `subject`.
fn on_staging(main: &Path, rel: &str, text: &str, subject: &str) {
    git(main, &["checkout", "-q", "staging"]);
    if rel == FEATURE {
        karo_os::testkit::tasks::put(&main.join(rel), text);
    } else {
        write(main, rel, text);
    }
    git(main, &["add", rel]);
    git(main, &["commit", "-q", "-m", subject]);
}

// `make file-staged` replays the tree's box onto a `staging` that took another box beside it, so the copy's context lines and git's
// patch id differ - the box is filed by content. A line the commit took out that `staging` still holds is not filed.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_commit_replayed_beside_another_box_is_filed_by_content() {
    let d = world("content");
    commit(&d, "- [ ] T01 one\n- [ ] T02 two\n", "494 T02: its line");
    let main = checkout(&d);
    on_staging(
        &main,
        FEATURE,
        "- [ ] T01 one\n- [ ] T09 nine\n",
        "another box",
    );
    assert!(idle(&d).contains("494 T02: its line"));
    let replayed = "- [ ] T01 one\n- [ ] T09 nine\n- [ ] T02 two\n";
    on_staging(&main, FEATURE, replayed, "494 T02: its line, replayed");
    assert_eq!(idle(&d), "");
    // a removal staging does not hold
    commit(&d, "- [ ] T02 two\n", "494 T01 withdrawn");
    let got = idle(&d);
    let named = got.contains("494 T01 withdrawn") && !got.contains("494 T02");
    assert!(named, "{got}");
    // a file the commit removed is filed where staging has none, and a file it wrote filed where staging's is the same
    write(&d, "old.md", "x\n");
    git(&d, &["add", "old.md"]);
    git(&d, &["commit", "-q", "-m", "old.md written"]);
    on_staging(&main, "old.md", "x\n", "old.md written, replayed");
    git(&d, &["rm", "-q", "old.md"]);
    write(&d, "a.md", "x\n");
    git(&d, &["add", "a.md"]);
    git(&d, &["commit", "-q", "-m", "a removal and a new file"]);
    on_staging(
        &main,
        FEATURE,
        "- [ ] T09 nine\n- [ ] T02 two\n",
        "494 T01 withdrawn, replayed",
    );
    assert!(idle(&d).contains("a removal and a new file"));
    git(&main, &["rm", "-q", "old.md"]);
    on_staging(&main, "a.md", "x\n", "a removal and a new file, replayed");
    assert_eq!(idle(&d), "");
}

// A tree whose commits `staging` holds but which its filing could not move, uncommitted files of its own in the way, is held naming
// them and the filing that takes them; with nothing in the way, or a held filing's place kept, it passes.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_tree_left_behind_names_the_files_that_hold_it_and_their_filing() {
    let d = world("behind");
    commit(&d, "- [ ] T01 one\n- [ ] T02 two\n", "494 T02: its line");
    let main = checkout(&d);
    let head = git_stdout(&d, &["rev-parse", "HEAD"]);
    on_staging(&main, "other.md", "x\n", "another hand-in");
    git(&main, &["cherry-pick", &head]);
    on_staging(
        &main,
        "specs/open/features/500-y/request.md",
        "the words\n",
        "a request",
    );
    assert_eq!(idle(&d), "");
    write(&d, "specs/open/features/500-y/request.md", "the words\n");
    let got = idle(&d);
    assert!(got.contains("the tree is behind staging"), "{got}");
    let filing =
        "make file-staged MSG=\"<subject>\" FILES=\"specs/open/features/500-y/request.md\"";
    assert!(got.contains(filing), "{got}");
    git(&d, &["update-ref", KEPT, "HEAD"]);
    assert_eq!(idle(&d), "");
}

// Each branch of each pattern still matches through its word check.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn each_branch_of_an_agent_s_feature_passes_its_word_check() {
    use crate::guards::escalation_hooks::builds::matched;
    matched(
        &super::FEATURE,
        &[
            "496 T3",
            "FEATURE=496",
            "feature 496",
            "specs/open/features/496-x",
        ],
    );
}

// A copy of a commit `staging` holds is not unfiled where the kept ref holds `staging`'s copy (S3540).
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_copy_of_what_staging_holds_passes_beside_a_kept_ref() {
    let d = world("kept-copy");
    let main = checkout(&d);
    git(&main, &["checkout", "-q", "staging"]);
    write(&main, "other.md", "x\n");
    git(&main, &["add", "other.md"]);
    git(&main, &["commit", "-q", "-m", "staging's own"]);
    git(&d, &["update-ref", KEPT, "staging"]);
    write(&d, "other.md", "x\n");
    git(&d, &["add", "other.md"]);
    git(&d, &["commit", "-q", "-m", "the tree's copy"]);
    assert_eq!(idle(&d), "");
}

// Would catch a commit read as filed where `staging` lacks a line it added or still holds one it took out.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions
#[test]
fn a_change_is_held_where_staging_has_its_lines_among_others() {
    let d = world("held-lines");
    let main = checkout(&d);
    let filed = |tree: &Path, text: &str, subject: &str| {
        write(tree, "other.md", text);
        git(tree, &["add", "other.md"]);
        git(tree, &["commit", "-q", "-m", subject]);
    };
    filed(&d, "a\nold\n", "base lines");
    git(&d, &["update-ref", "refs/heads/staging", "HEAD"]);
    filed(&d, "a\nnew\n", "the change");
    let sha = git_stdout(&d, &["rev-parse", "HEAD"]);
    git(&main, &["checkout", "-q", "staging"]);
    filed(&main, "a\nnew\nmore\n", "beside another's line");
    assert!(super::held::held(&d, &sha));
    filed(&main, "a\nold\nnew\n", "the taken line back");
    assert!(!super::held::held(&d, &sha));
}
