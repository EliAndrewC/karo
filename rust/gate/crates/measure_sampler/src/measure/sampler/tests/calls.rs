// What the Bash calls hold together, their `/proc` files the fixture's: a process that is to be ended is the test's own, any other a pid past
// the largest Linux gives, so that a signal goes to no other's process.

use std::os::unix::process::ExitStatusExt as _;
use std::process::{Child, Command};

use karo_lane_facts::ended_calls;
use karo_os::signal::{SIGKILL, SIGTERM};
use serde_json::{json, Value};

use super::{lines, looped, put, world};
use crate::measure::sampler::{calls::Calls, Env, DIR};

// A pid that no process can have: the largest is 4,194,304.
const NOBODY: u32 = 5_000_000;
// The shell of a call (`\u{a0}` a space within a word).
const SHELL: &str = "/bin/bash -c source\u{a0}/h/.claude/shell-snapshots/a.sh\u{a0}&&\u{a0}eval\u{a0}'xargs\u{a0}-P8\u{a0}grep'";
const GREP: &str = "grep -E x f";

fn sleeper() -> Child {
    Command::new("sleep").arg("20").spawn().unwrap()
}

// `pid` shown with its parent and its session, its command, its environment and the MiB it holds.
fn shown(env: &Env, pid: u32, (parent, session): (u32, u32), cmd: &str, vars: &str, mib: u64) {
    let dir = env.proc.join(pid.to_string());
    put(
        &dir.join("stat"),
        &format!("1 (a) S {parent} 1 {session} 0 -1 0 0 0 0 0 1 1 0 0 20 0 1 0 500 0"),
    );
    let words = format!("{}\0", cmd.replace(' ', "\0").replace('\u{a0}', " "));
    let name = cmd.split(' ').next().unwrap();
    put(&dir.join("comm"), &format!("{name}\n"));
    put(&dir.join("cmdline"), &words);
    put(&dir.join("environ"), vars);
    put(
        &dir.join("smaps_rollup"),
        &format!("Rss: 9 kB\nPss: {} kB\n", mib * 1024),
    );
}

// What a first look at `env` says the largest call holds.
fn most(env: &Env) -> u64 {
    let mut row = json!({});
    Calls::default().after(env, &mut row, 0);
    row["call_most"].as_u64().unwrap()
}

// Asserts MEMORY_BOUGHT_WITH_TIME.call_bounded.
// Would catch programs each of them small left to fill the memory together, the sampler's loop never asking, and a call ended with no word.
#[test]
fn the_sampler_s_loop_ends_a_call_whose_programs_together_pass_the_bound() {
    let (_dir, mut env) = world("calls-loop");
    env.max_s = 20;
    let (mut shell, mut grep) = (sleeper(), sleeper());
    let call = shell.id();
    let session = "A=1\0CLAUDE_CODE_SESSION_ID=s1\0";
    shown(&env, call, (NOBODY, call), SHELL, session, 1);
    shown(&env, grep.id(), (call, call), GREP, session, 1100);
    shown(&env, NOBODY + 1, (call, call), GREP, session, 1000);
    looped(&env, &mut |_| ());
    for child in [&mut shell, &mut grep] {
        assert!(child.wait().unwrap().signal().is_some());
    }
    let log = lines(&env.common.join(DIR).join("sampler.log"));
    let said = "a Bash call past 2048 MiB ended, 2101 MiB held, the largest `grep -E x f`: xargs -P8 grep'";
    assert_eq!(log.iter().filter(|l| l.ends_with(said)).count(), 1);
    assert!(lines(&env.samples())[0].contains("\"call_most\":2101"));
    let file = ended_calls::dir(&env.common).join(format!("{call}-500.json"));
    let word: Value = serde_json::from_str(&lines(&file)[0]).unwrap();
    assert_eq!(
        (&word["session"], &word["mib"]),
        (&json!("s1"), &json!(2101))
    );
    assert!(word["command"]
        .as_str()
        .unwrap()
        .ends_with("evalxargs-P8grep"));
    // nobody read it within the hour
    std::fs::remove_dir_all(&env.proc).unwrap();
    Calls::default().after(&env, &mut json!({}), word["at"].as_u64().unwrap() + 3601);
    assert!(!file.exists());
}

// Asserts MEMORY_BOUGHT_WITH_TIME.call_bounded.
// Would catch a check's own compilers, an agent or a saved script with its own bound counted to the call, and a compiler whose places were
// set aside not counted.
#[test]
fn what_the_shared_places_bound_and_what_an_agent_runs_are_not_counted() {
    let pool = |env: &Env| {
        format!(
            "CARGO_MAKEFLAGS=--jobserver-auth=fifo:{}/j\0",
            env.slots.display()
        )
    };
    for (cmd, vars, sum) in [
        (GREP, "A=1\0", 1501),
        ("rustc x", "POOL", 1),
        (
            "rustc x",
            "CARGO_MAKEFLAGS=--jobserver-auth=fifo:/other/j\0",
            1501,
        ),
        ("python3 count.py", "KARO_OWN_SCRIPT_MIB=4096\0", 1),
        // its prompt names what a call's shell reads first
        ("claude -p /.claude/shell-snapshots/", "A=1\0", 1),
    ] {
        let (_dir, env) = world("calls-counted");
        let vars = vars.replace("POOL", &pool(&env));
        shown(&env, NOBODY, (1, NOBODY), SHELL, "A=1\0", 1);
        shown(&env, NOBODY + 1, (NOBODY, NOBODY), cmd, &vars, 1000);
        // what it started: a linker, a hook; the same environment as a child has
        shown(&env, NOBODY + 2, (NOBODY + 1, NOBODY), "ld", &vars, 500);
        assert_eq!(most(&env), sum, "{cmd} {vars}");
    }
    // a call of an agent's is its own, a subshell's command line no call's, and what left the call in no sum
    let (_dir, env) = world("calls-nested");
    shown(&env, NOBODY, (1, NOBODY), SHELL, "", 1);
    shown(&env, NOBODY + 1, (NOBODY, NOBODY), "claude -p x", "", 900);
    shown(&env, NOBODY + 2, (NOBODY + 1, NOBODY + 2), SHELL, "", 2);
    shown(&env, NOBODY + 3, (NOBODY + 2, NOBODY + 2), SHELL, "", 3);
    shown(&env, NOBODY + 4, (1, NOBODY + 4), GREP, "", 900);
    shown(&env, NOBODY + 5, (NOBODY + 5, NOBODY + 9), GREP, "", 900);
    assert_eq!(most(&env), 5);
}

// Asserts MEMORY_BOUGHT_WITH_TIME.call_bounded.
// Would catch one deaf to TERM left, or the same call said twice.
#[test]
fn a_call_deaf_to_term_is_killed_at_the_next_sample() {
    let (_dir, env) = world("calls-deaf");
    let mut deaf = Command::new("sh")
        .args(["-c", "trap '' TERM; echo set; exec sleep 20"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut set = [0u8; 4];
    std::io::Read::read_exact(deaf.stdout.as_mut().unwrap(), &mut set).unwrap();
    let mut grep = sleeper();
    let call = deaf.id();
    shown(&env, call, (NOBODY, call), SHELL, "A=1\0", 1);
    shown(&env, grep.id(), (call, call), GREP, "A=1\0", 2100);
    let mut calls = Calls::default();
    assert_eq!(calls.after(&env, &mut json!({}), 0).len(), 1);
    assert_eq!(grep.wait().unwrap().signal(), Some(SIGTERM));
    std::fs::remove_dir_all(env.proc.join(grep.id().to_string())).unwrap();
    assert!(deaf.try_wait().unwrap().is_none());
    assert!(calls.after(&env, &mut json!({}), 10).is_empty());
    assert_eq!(deaf.wait().unwrap().signal(), Some(SIGKILL));
}
