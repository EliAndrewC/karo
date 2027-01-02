use std::cell::Cell;
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_text::builder_pool::Tree;

use super::{kind, live, rows, said, Used, World};

// A process of a made `/proc`: its parent, program, arguments and folder, and its ticks and megabytes read.
struct P<'a>(u32, u32, &'a str, &'a str, &'a str);

fn write(proc: &Path, p: &P, ticks: u32, mb: u32, start: u32) {
    let d = proc.join(p.0.to_string());
    std::fs::create_dir_all(&d).unwrap();
    let zeros = "0 ".repeat(9);
    let after = "0 ".repeat(6);
    std::fs::write(
        d.join("stat"),
        format!(
            "{} ({}) S {} {zeros}{ticks} 0 {after}{start} 0\n",
            p.0, p.2, p.1
        ),
    )
    .unwrap();
    std::fs::write(d.join("cmdline"), p.3.replace(' ', "\0")).unwrap();
    std::fs::write(
        d.join("io"),
        format!("rchar: 9\nread_bytes: {mb}000000\nwrite_bytes: 0\n"),
    )
    .unwrap();
    std::fs::write(d.join("status"), "Name:\tx\nRssAnon:\t 1000000 kB\n").unwrap();
    if !d.join("cwd").exists() && std::fs::read_link(d.join("cwd")).is_err() {
        std::os::unix::fs::symlink(p.4, d.join("cwd")).unwrap();
    }
}

fn counts(proc: &Path, cgroup: &Path, busy: u32, idle: u32, own: u64) {
    std::fs::write(
        proc.join("stat"),
        format!("cpu  {busy} 0 0 {idle} 0 0 0 0 7 7\ncpu0 1\n"),
    )
    .unwrap();
    std::fs::write(cgroup.join("cpu.stat"), format!("usage_usec {own}\n")).unwrap();
}

// Catches a child's reading shown twice, as its own and as its parent's; a short program not counted; a process of a folder that tells nothing
// not given to the task above it; a pid given again taken for the old one; and what was not seen left unsaid.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn each_use_is_counted_once_and_told_by_kind_program_and_task() {
    let d = TempDir::new("overload-who");
    let (proc, cgroup) = (d.join("proc"), d.join("cgroup"));
    std::fs::create_dir_all(&proc).unwrap();
    std::fs::create_dir_all(&cgroup).unwrap();
    let agent = P(10, 1, "claude", "claude -p", "/k/.worktrees/b1");
    let make = P(11, 10, "make", "make test", "/tmp/x/y/z/w");
    let rustc = P(12, 11, "rustc", "rustc a", "/tmp/x/y/z/w");
    let git = P(13, 1, "git", "git log", "/ext/builds/scratch/s1/repo");
    let lane = P(
        14,
        1,
        "karo-gate",
        "karo-gate lane",
        "/k/.worktrees/check/rust",
    );
    let odd = P(15, 99, "x y) z", "", "/a/b/c/d/e");
    for p in [&agent, &make, &odd] {
        write(&proc, p, 100, 5, 1);
    }
    write(&proc, &rustc, 100, 50, 1);
    write(&proc, &lane, 100, 0, 1);
    counts(&proc, &cgroup, 1_000, 1_000, 5_000_000);
    let trees = [Tree {
        tree: PathBuf::from("/k/.worktrees/b1"),
        feature: "535".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: String::new(),
    }];
    let step = Cell::new(0);
    let pause = || {
        step.set(step.get() + 1);
        if step.get() == 1 {
            // the compiler read 100 MB more, a git came, and the lane's pid is another process's
            write(&proc, &rustc, 300, 150, 1);
            write(&proc, &git, 100, 0, 1);
            write(&proc, &lane, 50, 0, 2);
        } else {
            // the compiler ended and its parent was given all it had read, 150
            std::fs::remove_dir_all(proc.join("12")).unwrap();
            write(&proc, &make, 100, 155, 1);
            counts(&proc, &cgroup, 1_800, 2_200, 10_000_000);
        }
    };
    let clock = Cell::new(0.0);
    let tick = || {
        clock.set(clock.get() + 1.0);
        clock.get()
    };
    let told = said(&World {
        proc: &proc,
        cgroup: &cgroup,
        trees: &trees,
        pause: &pause,
        clock: &tick,
        looks: 3,
    });
    let [opens, by_kind, by_program, by_place, in_all] =
        <[&str; 5]>::try_from(told.split(". ").collect::<Vec<_>>()).unwrap();
    assert_eq!(opens, "WHO USES IT, over 1 s");
    assert!(by_kind.contains("compilers and linkers 2.0 cores, 0.0 GB, 100 MB/s; git 1.0 cores, 1.0 GB, 0 MB/s; our own tools 0.5 cores"), "{told}");
    let held = by_program.contains("make 0.0 cores, 1.0 GB, 0 MB/s");
    assert!(held, "{told}");
    let held_2 = by_place.contains("535 T1 2.0 cores, 2.0 GB, 100 MB/s; scratch s1 1.0 cores");
    assert!(held_2, "{told}");
    let held_3 =
        by_place.contains("the tree check 0.5 cores") && by_place.contains("in /a/b/c 0.0 cores");
    assert!(held_3, "{told}");
    assert_eq!(in_all, "In all: 8.0 of 20 cores busy, 5.0 of them this container's (ended too soon to be seen: 1.5), 3.0 other containers' and the host's own");
}

// Catches a kind taken for another: a test run for one of our tools, a suite's shell for a plain one.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn a_program_is_told_by_what_it_is_for() {
    for (name, args, cwd, want) in [
        ("clippy-driver", "", "/k", "compilers and linkers"),
        (
            "rustc",
            "",
            "/tmp/karo-hooks-suite-a",
            "compilers and linkers",
        ),
        (
            "karo_gate_lane_",
            "/c/b3/debug/deps/karo_gate_lane-1 -Z",
            "/",
            "test runs",
        ),
        ("bash", "bash /k/tests/hooks/test-a.sh", "/", "guard suites"),
        ("git", "git log", "/tmp/karo-hooks-suite-a", "guard suites"),
        ("git", "git log", "/k", "git"),
        ("exe", "/proc/self/exe lane", "/k", "our own tools"),
        ("2.1.358", "claude bg", "/k", "sessions and agents"),
        ("bash", "bash -c x", "/k", "scripts and shells"),
        ("valgrind", "valgrind x", "/k", "other programs"),
    ] {
        assert_eq!(kind(name, args, cwd), want, "{name} {args}");
    }
}

// Catches the one that fills memory or the disk left off for using little processor.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn the_largest_in_memory_and_on_the_disk_are_shown_too() {
    let used = |cpu, memory, disk| Used { cpu, memory, disk };
    let mut all: std::collections::BTreeMap<String, Used> = (0..6)
        .map(|n| (format!("p{n}"), used(9.0, 1.0, 1.0)))
        .collect();
    all.insert("big".to_owned(), used(0.0, 7e9, 0.0));
    all.insert("reads".to_owned(), used(0.0, 0.0, 8e6));
    let told = rows(&all, 1.0);
    let held = !told.contains("p5")
        && told.ends_with("big 0.0 cores, 7.0 GB, 0 MB/s; reads 0.0 cores, 0.0 GB, 8 MB/s");
    assert!(held, "{told}");
}

// Catches the looks of the command not made, or made of no seconds: a host with no process, and a pause taken between any two.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn this_machine_s_own_table_reads() {
    let d = TempDir::new("overload-live");
    let _host = crate::real::described::host(|_| {});
    assert!(live(d.path()).starts_with("WHO USES IT, over 10 s. By kind: . "));
}

// Would catch a process listed that ended before it was read, or one ended twice, taken for one that used something.
// Asserts COORDINATOR_KEPT_AWAKE.overload_answered.
#[test]
fn a_process_gone_before_it_is_read_is_not_counted() {
    let d = TempDir::new("overload-gone");
    std::fs::create_dir_all(d.join("7")).unwrap();
    let world = World {
        proc: d.path(),
        cgroup: d.path(),
        trees: &[],
        pause: &std::thread::yield_now,
        clock: &crate::real::now,
        looks: 1,
    };
    let mut watch = super::Watch::default();
    watch.look(&world, true);
    watch.end(7);
    assert!(watch.live.is_empty() && watch.ended.is_empty());
}
