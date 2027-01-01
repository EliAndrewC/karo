// `make test-times CRATE=<dir>`: times every test of a crate by itself and lists those that take a tenth of a second or longer, with the
// crate's declared end-to-end tests marked as such.
//
// Every test is meant to run under that bar, except a crate's one end-to-end test against the real command. Each is measured the same
// way: alone (`--exact`), best of three, with a fresh `TMPDIR` for each run and the machine's load taken out (`lone.rs`). This reports and never refuses on
// a time, because time is never a gate here. It exits 0 whatever it measured, 1 where a crate's tests did not build, and 2 on a
// malformed command line.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use karo_gate_comments::comment_form;
use karo_os::tempdir::TempDir;

use super::kept::test_targets;
use super::lone::{Timer, Took};
use super::run::TESTS;
use super::side::cargo_s;
use super::{cargo_in, crates, own, run_in, rust_sources, tests_tmp, Ran, World};
use crate::Reply;

// The bar, in seconds: a test that takes this long or longer is listed as over it.
pub(super) const BAR: f64 = 0.1;
// The words that open the comment declaring a test to be its crate's one end-to-end test, in any comment form.
pub(super) const END_TO_END: &str = "FR-008's one end-to-end test (ask:449-T167-realtree):";

// One test's time: its name, the best of its runs, the machine's load in it, whether its last run passed.
struct Timed {
    name: String,
    best: f64,
    load: String,
    passed: bool,
}

// The names of the functions the crate's sources declare end-to-end: the first `fn` after each marker line.
fn end_to_end(dir: &Path) -> BTreeSet<String> {
    let mut files = Vec::new();
    rust_sources(&dir.join("src"), &mut files);
    rust_sources(&dir.join("tests"), &mut files);
    let mut out = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let mut marked = false;
        for line in text.lines().map(str::trim) {
            if comment_form::text(line).is_some_and(|t| t.starts_with(END_TO_END)) {
                marked = true;
            } else if let Some(rest) = line.strip_prefix("fn ").filter(|_| marked) {
                out.insert(rest.split(['(', '<']).next().unwrap_or_default().to_owned());
                marked = false;
            }
        }
    }
    out
}

// Each test of one binary, timed alone `runs` times (`lone.rs`), the least kept, each run with a fresh `TMPDIR`, on a tmpfs where the runs wrap,
// as every test runner here gives (`tmpfs.rs`), and that directory removed however the run ended.
fn time_binary(
    world: &World,
    dir: &Path,
    exe: &str,
    env: &BTreeMap<String, String>,
    runs: usize,
) -> Vec<Timed> {
    let listed = run_in(Some(dir), exe, &own(&["--list", "--format", "terse"]), env);
    let names = listed
        .stdout
        .lines()
        .filter_map(|l| l.strip_suffix(": test"));
    let alone = |words: &[String], _: Option<Duration>| {
        let tmp = TempDir::new("test-times");
        let mut env = env.clone();
        let at = world.tmpfs.dir(&tmp);
        tests_tmp(&world.root, &mut env, &at);
        let ran = run_in(Some(dir), exe, words, &env);
        let _ = super::tmpfs::left(&at);
        ran
    };
    let mut timer = Timer::new(&*world.beat);
    let one = |name: &str| {
        let mut about = 0.0;
        let took = (0..runs.max(1)).map(|_| {
            let took = timer.run((name, about), None, &alone);
            about = took.map_or(about, |t| t.seconds);
            took
        });
        let took: Vec<Option<Took>> = took.collect();
        let least = took.iter().flatten();
        let least = least.min_by(|a, b| a.calm().total_cmp(&b.calm()));
        Timed {
            name: name.to_owned(),
            best: least.map_or(0.0, Took::calm),
            load: least.map_or("no time given".to_owned(), Took::load),
            passed: took.last().copied().flatten().is_some_and(|t| t.passed),
        }
    };
    names.map(one).collect()
}

// One crate: its tests built, listed and timed, the build's failure as a `Ran`.
fn time_crate(world: &World, manifest: &Path, runs: usize) -> Result<Vec<Timed>, Ran> {
    let args = [
        "test",
        "--no-run",
        "--message-format=json",
        "--quiet",
        TESTS,
    ];
    let built = cargo_in(world, &args, manifest, &[], None);
    if built.code != 0 {
        return Err(built);
    }
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let told = TempDir::new("rust-git-starts");
    let env = cargo_s(world, manifest, &told.path().join("git"));
    let timed = test_targets(&built.stdout)
        .iter()
        .flat_map(|exe| time_binary(world, dir, exe, &env, runs))
        .collect();
    Ok(timed)
}

fn shown(root: &Path, manifest: &Path) -> String {
    let dir = manifest.parent().unwrap_or(root);
    dir.strip_prefix(root).unwrap_or(dir).display().to_string()
}

// One crate's report: every test over `bar` (the declared end-to-end ones marked), the slowest under it, and the counts.
fn report(
    out: &mut String,
    crate_dir: &str,
    mut timed: Vec<Timed>,
    e2e: &BTreeSet<String>,
    (bar, runs): (f64, usize),
) {
    // slowest first, a tie in name order (the sort is stable)
    timed.sort_by(|a, b| a.name.cmp(&b.name));
    timed.sort_by(|a, b| b.best.total_cmp(&a.best));
    let is_e2e = |t: &Timed| e2e.contains(t.name.rsplit("::").next().unwrap_or_default());
    let over: Vec<&Timed> = timed.iter().filter(|t| t.best >= bar).collect();
    let _ = writeln!(
        out,
        "test-times: {crate_dir}: {} test(s), each alone (--exact), best of {runs}, a fresh TMPDIR each run, the machine's load taken out; FR-008's bar {bar:.3} s",
        timed.len()
    );
    for t in &over {
        let mark = if is_e2e(t) {
            "  (declared end-to-end, ask:449-T167-realtree - FR-008 exempts it)"
        } else {
            ""
        };
        let _ = writeln!(out, "  OVER {:.3} s  {} ({}){mark}", t.best, t.name, t.load);
    }
    for t in timed.iter().filter(|t| t.best < bar).take(3) {
        let _ = writeln!(out, "       {:.3} s  {} ({})", t.best, t.name, t.load);
    }
    for t in timed.iter().filter(|t| !t.passed) {
        let _ = writeln!(
            out,
            "  FAILED {} - its time is listed; whether it passes is `make rust-test`'s to say",
            t.name
        );
    }
    let declared = over.iter().filter(|t| is_e2e(t)).count();
    let _ = writeln!(
        out,
        "test-times: {crate_dir}: {} over the bar, {declared} of them declared end-to-end; {} under",
        over.len(),
        timed.len() - over.len()
    );
}

// `karo-gate rust test-times --crate DIR...`, timed against `bar` with `runs` runs a test: the report on stdout; exit 0 whatever the
// times, 1 when a crate's tests did not build, 2 with no crate named.
pub(super) fn test_times(world: &World, named: &[String], bar: f64, runs: usize) -> Reply {
    if named.is_empty() {
        return Reply {
            stdout: String::new(),
            stderr: "usage: make test-times CRATE=<crate dir> (karo-gate rust test-times --crate DIR...): each test of the crate timed alone, best of three\n".to_owned(),
            code: 2,
        };
    }
    let (mut stdout, mut stderr, mut code) = (String::new(), String::new(), 0);
    for manifest in crates(&world.root, named) {
        let crate_dir = shown(&world.root, &manifest);
        match time_crate(world, &manifest, runs) {
            Ok(timed) => {
                let e2e = end_to_end(manifest.parent().unwrap_or(Path::new(".")));
                report(&mut stdout, &crate_dir, timed, &e2e, (bar, runs));
            }
            Err(built) => {
                code = 1;
                let _ = writeln!(
                    stderr,
                    "test-times: {crate_dir}: the tests did not build, so nothing was timed - fix what cargo names:\n{}{}",
                    built.stdout, built.stderr
                );
            }
        }
    }
    Reply {
        stdout,
        stderr,
        code,
    }
}
