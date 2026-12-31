// Busy loops, their `/proc` files the fixture's: one that is to be ended is a process of the test's own, and any other a pid past the
// largest Linux gives, so that a signal goes to no other's process.

use std::os::unix::fs::symlink;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Child, Command};

use karo_lane_facts::busy_loops;
use karo_os::signal::SIGKILL;
use serde_json::{json, Value};

use super::{lines, looped, put, world};
use crate::measure::sampler::{busy::Busy, Env, DIR};

// The fixture's machine is up this many seconds.
const UP: u64 = 10_000;

// A pid that no process can have: the largest is 4,194,304.
const NOBODY: u32 = 5_000_000;

// It ends by itself, and with no signal, where the sampler sends it none.
fn sleeper() -> Child {
    Command::new("sleep").arg("20").spawn().unwrap()
}

// `pid` shown under `proc` as a script run directly by the program `exe`, working in `cwd` for `age` seconds with `used` of its own processor time.
fn shown(env: &Env, pid: u32, cwd: &Path, exe: &str, (age, used): (u64, u64)) {
    let dir = env.proc.join(pid.to_string());
    put(&dir.join("comm"), "measure.sh\n");
    symlink(Path::new("/usr/bin").join(exe), dir.join("exe")).unwrap();
    // its children's time, 9000 s, is not its own
    let stat = format!(
        "1 (a) b) R 1 1 1 0 -1 0 0 0 0 0 {} 100 900000 0 20 0 1 0 {} 0",
        used * 100 - 100,
        (UP - age) * 100
    );
    put(&dir.join("stat"), &stat);
    symlink(cwd, dir.join("cwd")).unwrap();
    put(&env.proc.join("uptime"), &format!("{UP}.00 1.00\n"));
}

fn compiles_in(env: &Env, cwd: &Path) {
    let _ = std::fs::remove_file(env.proc.join("11/cwd"));
    symlink(cwd, env.proc.join("11/cwd")).unwrap();
}

fn word(env: &Env, holder: &str) -> Value {
    let text = std::fs::read_to_string(busy_loops::file(&env.common, holder)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

// Asserts COMPILER_RUNS_SUPERVISED.load_bounded.
// Would catch loops left beside other trees' compiles, those of a script run directly unseen by its name, the kept ones ended, an honest process ended, and a builder not told.
#[test]
fn the_loops_past_four_are_ended_while_another_tree_compiles_and_not_beside_their_own() {
    let (dir, env) = world("busy");
    let b1 = dir.join("b1");
    let mut gone = [sleeper(), sleeper()];
    let ids = [0, 1, 2, 3].map(|i| NOBODY + i);
    // the four oldest, and the two to be ended
    for (age, pid) in (90..).zip([gone[0].id(), gone[1].id()].into_iter().chain(ids)) {
        shown(&env, pid, &b1.join("rust"), "sh", (age, 60));
    }
    // none of these is a loop: too little time, too small a share, a program that works, a copy of `make under-load`
    for (i, exe, times) in [
        (4, "sh", (80, 9)),
        (5, "bash", (5000, 46)),
        (6, "rustc", (80, 60)),
        (7, "yes", (80, 60)),
    ] {
        shown(&env, NOBODY + i, &b1, exe, times);
    }
    put(
        &env.proc.join("5000007/environ"),
        "A=1\0KARO_UNDER_LOAD_COPY=2\0",
    );
    let mut busy = Busy::default();
    let mut row = json!({});
    // their own tree's compile alone
    compiles_in(&env, &b1.join("rust"));
    assert!(busy.after(&env, &mut row, 0).is_empty());
    assert_eq!(row, json!({"busy_loops": 6}));
    // another's, a word from before still unread
    let before = busy_loops::file(&env.common, "451 T274");
    put(&before, &json!({"ended": 1}).to_string());
    compiles_in(&env, &dir.join("b3/rust"));
    assert_eq!(
        busy.after(&env, &mut row, 10),
        ["1970-01-01T00:00:10Z 2 busy loops of 451 T274 ended: 4 may run on the machine while other trees compile"]
    );
    let why = "4 may run on the machine while other trees compile";
    assert_eq!(
        word(&env, "451 T274"),
        json!({"utc": "1970-01-01T00:00:10Z", "ended": 3, "why": why})
    );
    // one still there is said no second time
    assert!(busy.after(&env, &mut row, 20).is_empty());
    // the youngest, each
    for child in &mut gone {
        assert!(child.wait().unwrap().signal().is_some());
    }
}

// Asserts COMPILER_RUNS_SUPERVISED.load_bounded.
// Would catch a loop deaf to TERM left running, and one asked again with TERM for ever.
#[test]
fn a_loop_deaf_to_term_is_killed_at_the_next_sample() {
    let (dir, env) = world("busy-deaf");
    let mut deaf = Command::new("sh")
        .args(["-c", "trap '' TERM; echo set; exec sleep 20"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut set = [0u8; 4];
    std::io::Read::read_exact(deaf.stdout.as_mut().unwrap(), &mut set).unwrap();
    // older than any loop may be
    let old = (3700, 3000);
    shown(&env, deaf.id(), &dir.join("elsewhere"), "bash", old);
    let mut busy = Busy::default();
    let line = busy.after(&env, &mut json!({}), 0);
    assert_eq!(
        line,
        ["1970-01-01T00:00:00Z 1 busy loops of no builder ended: a busy loop may run an hour at most"]
    );
    assert!(deaf.try_wait().unwrap().is_none());
    assert!(busy.after(&env, &mut json!({}), 10).is_empty());
    assert_eq!(deaf.wait().unwrap().signal(), Some(SIGKILL));
}

// Asserts COMPILER_RUNS_SUPERVISED.load_bounded.
// Would catch the sampler's loop never asking, and a sample that does not count them.
#[test]
fn the_sampler_s_loop_ends_them_and_its_sample_counts_them() {
    let (dir, mut env) = world("busy-loop");
    env.max_s = 20;
    let mut old = sleeper();
    shown(&env, old.id(), &dir.join("b1"), "sh", (3700, 3000));
    looped(&env, &mut |_| ());
    // sent TERM, then KILL, its own end not yet taken in
    assert!(old.wait().unwrap().signal().is_some());
    let log = lines(&env.common.join(DIR).join("sampler.log"));
    assert!(log.iter().any(|l| l.contains("1 busy loops of 451 T274")));
    assert!(lines(&env.samples())[0].contains("\"busy_loops\":1"));
}
