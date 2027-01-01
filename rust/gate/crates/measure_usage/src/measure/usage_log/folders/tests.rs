// The configuration folders of other sessions, on a fixture process directory.

use std::path::Path;

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::tests::{brief_at, every, homes, login, put, reading, tasks, turn_at, NOW};
use super::super::{after, finished};
use super::*;

const WEEK_ENDS: u64 = 1_798_081_200;

// The process `pid`, called `comm`, run in `cwd` with the environment `environ`.
fn process(dir: &Path, pid: u32, (comm, cwd): (&str, &str), environ: &[String]) {
    let at = dir.join("proc").join(pid.to_string());
    put(&at.join("comm"), &format!("{comm}\n"));
    put(&at.join("environ"), &format!("{}\0", environ.join("\0")));
    let _ = std::os::unix::fs::symlink(cwd, at.join("cwd"));
}

fn with(folder: &Path) -> String {
    format!("CLAUDE_CONFIG_DIR={}", folder.display())
}

// A login of `folder` that the hook knows as Eli's.
fn his_login(folder: &Path) {
    let text = json!({"claudeAiOauth": {"accessToken": "x", "refreshToken": "eli-refresh"}});
    put(&folder.join(".credentials.json"), &text.to_string());
}

// Catches a session on another account that no reading and no hour shows, and one that is none of ours counted.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_session_with_a_folder_of_its_own_is_kept_and_its_hour_known_only_where_all_is_read() {
    let dir = TempDir::new("usage-folders");
    let (homes, common) = (homes(&dir), dir.join("git"));
    let own = dir.join("own");
    let hour = utc(NOW);
    let look = |now: u64| look(&common, &homes, &dir.join("proc"), now);
    let kept = || unseen(&common);
    look(NOW);
    assert!(!common.join(FOLDERS).exists());
    // the user's own folder named, another project's session, another program, no folder named in the user's own home, and no home either
    process(&dir, 1, ("claude", "/karo"), &[with(&dir.join(".claude"))]);
    process(&dir, 2, ("claude", "/julie/notes"), &[with(&own)]);
    process(&dir, 3, ("bash", "/karo"), &[with(&own)]);
    let home = format!("HOME={}", dir.display());
    process(&dir, 4, ("claude", "/karo"), &[home]);
    process(&dir, 6, ("claude", "/karo"), &["HOME=".to_owned()]);
    look(NOW);
    assert!(!common.join(FOLDERS).exists());
    // one of ours, whose folder is not there
    process(&dir, 5, ("claude", "/karo/.worktrees/b2"), &[with(&own)]);
    look(NOW);
    assert!(kept()[&hour].ends_with("and its transcripts cannot be read"));
    // it can be read, and nobody knows its login; then the hook does, and never read its week; then an hour and a second ago
    std::fs::create_dir_all(own.join("projects")).unwrap();
    assert!(kept()[&hour].ends_with(NO_WEEK));
    his_login(&own);
    look(NOW);
    assert!(kept()[&hour].ends_with(NO_WEEK));
    reading(&dir, 40, WEEK_ENDS);
    look(NOW + 3600);
    assert!(kept().contains_key(&utc(NOW + 3600)));
    look(NOW);
    assert!(!kept().contains_key(&hour), "{:?}", kept());
    assert_eq!(kept().len(), 1);
    // an API key raises no week
    process(
        &dir,
        5,
        ("claude", "/karo/.worktrees/b2"),
        &[with(&own), "ANTHROPIC_API_KEY=k".to_owned()],
    );
    look(NOW + 3600);
    assert!(kept().is_empty());
    // what is kept names no login, and an hour is dropped in time
    let text = std::fs::read_to_string(common.join(FOLDERS)).unwrap();
    assert!(text.contains(&hour) && !text.contains("eli"));
    look(NOW + 40 * 86_400);
    let text = std::fs::read_to_string(common.join(FOLDERS)).unwrap();
    assert!(!text.contains(&hour));
    // with no home there is nothing to tell another folder from
    super::look(&common, &Homes::default(), &dir.join("proc"), NOW);
    let all = projects(&common, Path::new("/p"));
    assert_eq!(all, [Path::new("/p").to_path_buf(), own.join("projects")]);
}

// Catches a session with another home, and so another login, that no reading and no hour shows; and its folder taken from its home where
// it names one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_session_with_another_home_is_kept_by_the_folder_under_it() {
    let dir = TempDir::new("usage-folders-home");
    let (homes, common) = (homes(&dir), dir.join("git"));
    let other = dir.join("other");
    let home = format!("HOME={}", other.display());
    let look = || look(&common, &homes, &dir.join("proc"), NOW);
    let found = || projects(&common, Path::new("/p"))[1..].to_vec();
    let named = [home.clone(), with(&dir.join(".claude"))];
    process(&dir, 1, ("claude", "/karo"), &named);
    look();
    assert!(found().is_empty());
    process(&dir, 2, ("claude", "/karo/.worktrees/b2"), &[home]);
    look();
    assert_eq!(found(), [other.join(".claude/projects")]);
    let why = &unseen(&common)[&utc(NOW)];
    assert!(why.ends_with("its transcripts cannot be read"), "{why}");
}

// Catches a transcript in another folder left out of its hour and its task, and an hour called known when that folder cannot be read.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn a_transcript_in_another_folder_is_in_its_hour_and_its_task() {
    let dir = TempDir::new("usage-folders-hour");
    let (homes, common) = (homes(&dir), dir.join("git"));
    let own = dir.join("own");
    login(&dir, "julie-access", "y");
    his_login(&own);
    reading(&dir, 40, WEEK_ENDS);
    process(&dir, 5, ("claude", "/karo/.worktrees/b2"), &[with(&own)]);
    let t = NOW - 3000;
    let lines = [
        brief_at(t, "standalone", "S1"),
        turn_at((t, "m1"), (7, 0, 0, 1), &[]),
    ];
    let path = own.join("projects/-karo--worktrees-b2/s.jsonl");
    put(&path, &lines.join("\n"));
    look(&common, &homes, &dir.join("proc"), NOW - 3000);
    finished(&common, ("standalone", &tasks(&["S1"])), &homes, NOW - 60);
    let hour = |rows: &[Value]| {
        let of = |r: &&Value| r["hour"] == json!(utc(NOW - 3600));
        rows.iter().rfind(of).unwrap().clone()
    };
    after::sweep(&common, &homes, NOW + 900);
    let rows = every(&common);
    let line = hour(&rows);
    assert_eq!(line["sources"]["builders"]["m"]["fresh"], 7);
    assert!(line.get("unknown").is_none(), "{line}");
    let task = rows.iter().find(|r| r.get("whole").is_some()).unwrap();
    assert_eq!(task["tokens"]["fresh"], 7);
    // the folder is gone before the hour is written
    std::fs::remove_dir_all(&own).unwrap();
    let again = dir.join("again");
    let held = std::fs::read_to_string(common.join(FOLDERS)).unwrap();
    put(&again.join(FOLDERS), &held);
    after::sweep(&again, &homes, NOW + 900);
    let line = hour(&every(&again));
    let why = line["unknown"].as_str().unwrap();
    assert!(why.contains("cannot be read"), "{why}");
}
