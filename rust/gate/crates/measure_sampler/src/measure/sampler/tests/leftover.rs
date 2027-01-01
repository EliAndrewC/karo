// Searches of the whole disk and the commands of ended calls, their `/proc` files the fixture's: one that is to be ended is a process of the
// test's own, and any other a pid past the largest Linux gives, so that a signal goes to no other's process.

use std::os::unix::fs::symlink;
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Child, Command};

use karo_os::signal::{SIGKILL, SIGTERM};
use serde_json::json;

use super::{lines, looped, put, world};
use crate::measure::sampler::{leftover::Leftover, Env, DIR};

// The fixture's machine is up this many seconds.
const UP: u64 = 10_000;
// A pid that no process can have: the largest is 4,194,304.
const NOBODY: u32 = 5_000_000;
// A search as a session's shell runs it.
const SEARCH: &str = "bfs -S dfs -regextype findutils-default / -name karo-gate";
const SHELL: &str =
    "/bin/bash -c source\u{a0}/h/.claude/shell-snapshots/a.sh\u{a0}&&\u{a0}eval\u{a0}'make\u{a0}x'";
const PIPE: &str = "pipe:[7]";

// It ends by itself, and with no signal, where the sampler sends it none.
fn sleeper() -> Child {
    Command::new("sleep").arg("20").spawn().unwrap()
}

// `pid` shown `age` seconds old with its parent and its session, its command split at each space (`\u{a0}` one within a word), its standard
// output `out`, started under a Claude Code, in `/work`.
fn shown(env: &Env, pid: u32, (parent, session): (u32, u32), age: u64, cmd: &str, out: &str) {
    let dir = env.proc.join(pid.to_string());
    let start = (UP - age) * 100;
    put(
        &dir.join("stat"),
        &format!("1 (a) b) S {parent} 1 {session} 0 -1 0 0 0 0 0 1 1 0 0 20 0 1 0 {start} 0"),
    );
    let words = format!("{}\0", cmd.replace(' ', "\0").replace('\u{a0}', " "));
    put(&dir.join("cmdline"), &words);
    put(&dir.join("environ"), "A=1\0CLAUDE_PID=9\0");
    put(&env.proc.join("uptime"), &format!("{UP}.00 1.00\n"));
    std::fs::create_dir_all(dir.join("fd")).unwrap();
    symlink(out, dir.join("fd/1")).unwrap();
    symlink("/work", dir.join("cwd")).unwrap();
}

// How many searches and left commands a first look at `env` counts.
fn counted(env: &Env) -> (u64, u64) {
    let mut row = json!({});
    Leftover::default().after(env, &mut row, 0);
    let of = |name: &str| row[name].as_u64().unwrap();
    (of("disk_searches"), of("left_commands"))
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
// Would catch a search by an agent without hooks left running, and the sampler's loop never asking.
#[test]
fn the_sampler_s_loop_ends_a_search_of_the_whole_disk() {
    let (_dir, mut env) = world("leftover-loop");
    env.max_s = 20;
    let mut search = sleeper();
    shown(&env, search.id(), (NOBODY, NOBODY), 60, SEARCH, PIPE);
    looped(&env, &mut |_| ());
    assert!(search.wait().unwrap().signal().is_some());
    let log = lines(&env.common.join(DIR).join("sampler.log"));
    let said = format!("a search of the whole disk ended, 60 s old, in /work: {SEARCH}");
    assert!(log.iter().any(|l| l.ends_with(&said)), "{log:?}");
    assert!(lines(&env.samples())[0].contains("\"disk_searches\":1,\"left_commands\":0"));
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
// Would catch a young search, one of a folder or one let through by the guard's escape ended, and the escape read in an agent's prompt.
#[test]
fn a_search_is_judged_by_its_age_its_place_and_the_escape_of_its_call() {
    let allowed = format!("{SHELL}\u{a0}#\u{a0}SHELL_CHECK_OK:\u{a0}it\u{a0}is\u{a0}meant");
    let prompt = "claude -p never\u{a0}type\u{a0}SHELL_CHECK_OK:";
    for (cmd, age, call, searches) in [
        (SEARCH, 60, SHELL, 1),
        (SEARCH, 60, prompt, 1),
        ("/usr/bin/find / -name x", 60, SHELL, 1),
        ("ugrep -G --hidden -rn x /", 60, SHELL, 1),
        (SEARCH, 59, SHELL, 0),
        (SEARCH, 60, allowed.as_str(), 0),
        ("find /karo -name x", 60, SHELL, 0),
        // it searches where it stands, which is no root
        ("find . -name x", 60, SHELL, 0),
    ] {
        let (_dir, env) = world("leftover-judged");
        shown(&env, NOBODY, (1, NOBODY), 90, call, PIPE);
        shown(&env, NOBODY + 1, (NOBODY, NOBODY), 90, "timeout 900", PIPE);
        shown(&env, NOBODY + 2, (NOBODY + 1, NOBODY), age, cmd, PIPE);
        assert_eq!(counted(&env), (searches, 0), "{cmd} {age} {call}");
    }
    // the escape of an outer call, whose agent typed the search in a call of its own
    let (_dir, env) = world("leftover-nested");
    shown(&env, NOBODY, (9, NOBODY), 90, &allowed, PIPE);
    shown(&env, NOBODY + 1, (NOBODY, NOBODY), 90, "claude -p x", PIPE);
    shown(&env, NOBODY + 2, (NOBODY + 1, NOBODY + 2), 90, SHELL, PIPE);
    shown(&env, NOBODY + 3, (NOBODY + 2, NOBODY + 2), 60, SEARCH, PIPE);
    assert_eq!(counted(&env), (1, 0));
    let (_dir, env) = world("leftover-root");
    shown(&env, NOBODY, (1, NOBODY), 60, "find . -name x", PIPE);
    let cwd = env.proc.join(format!("{NOBODY}/cwd"));
    std::fs::remove_file(&cwd).unwrap();
    symlink("/", &cwd).unwrap();
    assert_eq!(counted(&env), (1, 0));
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.ended_call.
// Would catch what an ended call left running on, and the end of what was detached on purpose, serves others or belongs to a live call.
#[test]
fn a_command_is_left_behind_once_its_call_has_ended_and_it_still_writes_to_it() {
    let (me, gone, task) = (NOBODY, NOBODY + 9, "/tmp/claude-1/p/tasks/b1.output");
    for (cmd, at, age, out, left) in [
        ("make x", (1, gone), 600, PIPE, 1),
        ("make x", (1, gone), 600, "socket:[7]", 1),
        ("make x", (1, gone), 600, task, 1),
        // the call's own shell, its Claude Code ended
        (SHELL, (1, me), 600, "/dev/null", 1),
        ("make x", (1, gone), 599, PIPE, 0),
        ("make x", (gone, gone), 600, PIPE, 0),
        // a compiler cache, a run with a log of its own, one detached into a session of its own
        ("sccache", (1, gone), 600, "/dev/null", 0),
        ("make x", (1, gone), 600, "/karo/.git/run.log", 0),
        ("make x", (1, me), 600, task, 0),
        // its call lives
        ("make x", (1, me + 1), 600, PIPE, 0),
    ] {
        let (_dir, env) = world("leftover-left");
        shown(&env, me, at, age, cmd, out);
        shown(&env, me + 1, (9, me + 1), 600, SHELL, PIPE);
        assert_eq!(counted(&env), (0, left), "{cmd} {at:?} {age} {out}");
    }
    // started by no Claude Code
    let (_dir, env) = world("leftover-other");
    shown(&env, me, (1, gone), 600, "make x", PIPE);
    put(&env.proc.join(format!("{me}/environ")), "A=1\0");
    assert_eq!(counted(&env), (0, 0));
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.ended_call.
// Would catch a program that the left command started running on, a detached one ended with it, and one deaf to TERM left or said twice.
#[test]
fn what_it_started_ends_with_it_and_a_deaf_one_is_killed() {
    let (_dir, env) = world("leftover-family");
    let mut deaf = Command::new("sh")
        .args(["-c", "trap '' TERM; echo set; exec sleep 20"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut set = [0u8; 4];
    std::io::Read::read_exact(deaf.stdout.as_mut().unwrap(), &mut set).unwrap();
    let (mut child, mut detached) = (sleeper(), sleeper());
    let shell = deaf.id();
    shown(&env, shell, (1, shell), 700, SHELL, PIPE);
    shown(&env, child.id(), (shell, shell), 700, "sleep 20", PIPE);
    let own = detached.id();
    shown(&env, own, (shell, own), 700, "sleep 20", PIPE);
    let mut leftover = Leftover::default();
    assert_eq!(
        leftover.after(&env, &mut json!({}), 0),
        ["1970-01-01T00:00:00Z what an ended call left running ended, 700 s old, in /work: make x'"]
    );
    assert_eq!(child.wait().unwrap().signal(), Some(SIGTERM));
    std::fs::remove_dir_all(env.proc.join(child.id().to_string())).unwrap();
    assert!(deaf.try_wait().unwrap().is_none());
    assert!(leftover.after(&env, &mut json!({}), 10).is_empty());
    assert_eq!(deaf.wait().unwrap().signal(), Some(SIGKILL));
    assert!(detached.try_wait().unwrap().is_none());
    detached.kill().unwrap();
    detached.wait().unwrap();
}
