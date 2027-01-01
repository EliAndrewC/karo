// The runner's own dispatch: an agent is started detached with its marker, its prompt cache's flags and its row's effort.

use std::path::Path;

use serde_json::json;

use super::{cache_flags, program, stand, start, PROGRAM, TEST};
use crate::log;

// An environment that names no knob.
pub(crate) fn no_env(_: &str) -> Option<String> {
    None
}

// The argv a stand-in `claude` was started with, one argument a line.
fn argv_of(log: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(log).unwrap();
    text.lines().map(str::to_owned).collect()
}

// Asserts AGENT_SHARED_PROMPT_IN_FILE.unchanging_first.
#[test]
fn the_cache_s_flags_trim_always_and_move_the_user_claude_md_only_where_it_is() {
    let trim = ["--disable-slash-commands", "--strict-mcp-config"];
    let (t, _) = stand::repo("t109-flags");
    let tree = t.path();
    assert_eq!(cache_flags(None, tree, true), trim);
    let home = t.path().join("home");
    let home_s = home.to_string_lossy().into_owned();
    assert_eq!(cache_flags(Some(&home_s), tree, true), trim);
    let user = home.join(".claude/CLAUDE.md");
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    std::fs::write(&user, "x\n").unwrap();
    let flags = cache_flags(Some(&home_s), tree, true);
    assert_eq!(flags[..2], trim);
    assert_eq!(flags[2], "--settings");
    let settings: serde_json::Value = serde_json::from_str(&flags[3]).unwrap();
    // the tree is its own main checkout here: named once
    let want = [user.clone(), tree.join("CLAUDE.md")].map(|p| p.to_string_lossy().into_owned());
    assert_eq!(settings, json!({"claudeMdExcludes": want}));
    assert_eq!(
        flags[4..],
        [
            "--append-system-prompt-file".to_owned(),
            user.to_string_lossy().into_owned()
        ]
    );
    // with no append, the user's file is excluded alone
    let bare = cache_flags(Some(&home_s), tree, false);
    assert_eq!(bare[..], flags[..4]);
    // a pool tree under the main checkout: the main checkout's own CLAUDE.md excluded too
    let pool = tree.join(".worktrees/b1");
    std::fs::create_dir_all(&pool).unwrap();
    let flags = cache_flags(Some(&home_s), &pool, true);
    let settings: serde_json::Value = serde_json::from_str(&flags[3]).unwrap();
    assert_eq!(
        settings["claudeMdExcludes"].as_array().map(Vec::len),
        Some(3)
    );
    assert_eq!(
        settings["claudeMdExcludes"][2],
        tree.join("CLAUDE.md").to_string_lossy().as_ref()
    );
}

// Catches an agent whose cache is written for an hour, its launcher's own variable inherited.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed.
#[test]
fn every_agent_s_cache_is_kept_five_minutes() {
    let mut c = std::process::Command::new("sh");
    c.args(["-c", "echo $FORCE_PROMPT_CACHING_5M"])
        .env(super::SHORT_CACHE, "inherited");
    super::keep_cache(&mut c);
    assert_eq!(c.output().unwrap().stdout, b"1\n");
    // and the launch itself sets it
    let (t, common) = stand::repo("s2556-start");
    let stub = t.path().join("stub");
    stand::script(
        &stub,
        "#!/bin/sh\necho \"kept $FORCE_PROMPT_CACHING_5M $CARGO_BUILD_RUSTC_WRAPPER\"\n",
    );
    // Catches a session whose cargo, called by its full path, compiles outside the places.
    // Asserts COMPILER_PLACES_SHARED.every_cargo_joins.
    let wrapper = common
        .parent()
        .unwrap()
        .join("scripts/gates/rustc-placed.sh");
    std::fs::create_dir_all(wrapper.parent().unwrap()).unwrap();
    std::fs::write(&wrapper, "").unwrap();
    let argv = [&stub.to_string_lossy(), "--agent", "pace-look"].map(str::to_owned);
    let sent = start(&common, "pace-look", &argv).unwrap();
    assert_eq!(
        argv_of(&sent.log),
        [format!("kept 1 {}", wrapper.display())]
    );
}

#[test]
fn the_program_is_the_named_one_else_claude_but_never_claude_under_a_test() {
    let named = |k: &str| (k == PROGRAM).then(|| "/stub".to_owned());
    let marked = |k: &str| (k == TEST).then(|| "1".to_owned());
    let none = |_: &str| None;
    assert_eq!(program(&named, true).as_deref(), Some("/stub"));
    assert_eq!(program(&named, false).as_deref(), Some("/stub"));
    assert_eq!(program(&none, false).as_deref(), Some("claude"));
    assert_eq!(program(&none, true), None);
    assert_eq!(program(&marked, false), None);
}

// A start that fails says why: an output file it cannot make (a name past the file system's 255 bytes), or a program that does
// not start.
#[test]
fn a_failed_start_says_why() {
    let (t, common) = stand::repo("lane-dispatch-start-said");
    let long = "x".repeat(300);
    let made = super::start_said(&common, t.path(), &long, &["true".to_owned()]).unwrap_err();
    assert!(made.starts_with("its output file "), "{made}");
    assert!(made.contains("could not be made: "), "{made}");
    let gone = super::start_said(&common, t.path(), "lane-1", &["/no/such/claude".to_owned()])
        .unwrap_err();
    let started = gone.starts_with("/no/such/claude could not start: ");
    assert!(started, "{gone}");
    assert_eq!(
        super::start_said(&common, t.path(), "lane-1", &[]).unwrap_err(),
        "no program to start"
    );
}

// A prompt file that cannot be written starts nothing and says why. Here its name is past the file system's 255 bytes where the
// output's and the stderr's fit (`<batch>-<stamp>.log`, its stamp 18 bytes: 227 + 23 = 250, `.err` 254, `.prompt` 257).
#[test]
fn a_prompt_file_that_cannot_be_written_says_why() {
    let (t, common) = stand::repo("lane-dispatch-prompt-unwritten");
    let batch = "x".repeat(227);
    let said = super::start_fed(
        &common,
        t.path(),
        &batch,
        &["true".to_owned()],
        ("P", &super::account::Chosen::inherit()),
    )
    .unwrap_err();
    assert!(said.starts_with("its prompt file "), "{said}");
    assert!(said.contains("could not be written: "), "{said}");
}

// A builder is started without the words of the `make` that its starter ran under. This test runs itself again under one,
// `PROCEDURE`; the child, which holds it, starts the stand-in builder and reads what reached it.
#[test]
fn a_word_of_the_caller_s_make_reaches_no_builder() {
    if std::env::var_os("PROCEDURE").is_none() {
        let name = "dispatch::tests::a_word_of_the_caller_s_make_reaches_no_builder";
        let (passed, said) = karo_os::testkit::passes_in_time(name, "PROCEDURE", 60);
        assert!(passed && said.contains("1 passed"), "{said}");
        return;
    }
    let t = karo_os::tempdir::TempDir::new("dispatch-words");
    let common = t.path().join(".git");
    let script = "echo \"[$PROCEDURE] [$KARO_LANE_AGENT]\"".to_owned();
    let sh = ["sh".to_owned(), "-c".to_owned(), script];
    let s = super::start_in(&common, t.path(), "lane-1", &sh).unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut read = String::new();
    while !read.ends_with('\n') && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(1));
        read = std::fs::read_to_string(&s.log).unwrap();
    }
    assert_eq!(read, "[] [lane-1]\n");
}

// the programs really started
mod e2e;

// Catches a launch of an agent started without its row's effort, which Claude Code then runs at the user's own (S3057), and one that names
// an effort given a second.
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn every_launch_of_an_agent_is_told_its_rows_effort() {
    let (t, common) = stand::repo("s3057-effort");
    std::fs::create_dir_all(t.path().join(".settings")).unwrap();
    let rows = r#"{"pace-look": {"effort": "low"}, "builder": {"effort": "session"}}"#;
    std::fs::write(t.path().join(karo_lane_facts::row_effort::ROWS), rows).unwrap();
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\necho \"$*\"\n");
    let program = stub.to_string_lossy().into_owned();
    let said = |batch: &str, cmd: &[String]| {
        let sent = start(&common, batch, cmd).unwrap();
        std::fs::read_to_string(sent.log).unwrap()
    };
    let cycle = said(
        "lane-1",
        &[&program, "--agent", "pace-look"].map(str::to_owned),
    );
    assert_eq!(cycle.matches("--effort low").count(), 1, "{cycle}");
    let builder = said("lane-2", &super::builder::command(&program));
    assert!(!builder.contains("--effort"), "{builder}");
}
