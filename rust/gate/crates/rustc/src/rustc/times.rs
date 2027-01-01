// `make test-times CRATE=<dir>`: lists the tests of a crate that take a tenth of a second or longer, with the crate's declared
// end-to-end tests marked as such.
//
// Every test is meant to run under that bar, except a crate's one end-to-end test against the real command. The tests are first run once
// all together, which times each beside the others, as `new_slow.rs` screens them. Only those at the bar or over it there, those it gave no
// time for, and the `SHOWN` slowest under it are timed again: alone (`--exact`), best of up to three, with a fresh `TMPDIR` for each run
// and the machine's load taken out (`lone.rs`). NOT SEEN: a test that is fast only because another in the same process did its one-time
// set-up first. This reports and never refuses on
// a time, because time is never a gate here. It exits 0 whatever it measured, 1 where a crate's tests did not build, and 2 on a
// malformed command line. With `LIST=1` the times are written to the list of slow tests (`times/list.rs`).

pub(super) mod list;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_gate_comments::comment_form;
use karo_os::tempdir::TempDir;

use super::kept::test_targets;
use super::lone::{self, Timer, Took};
use super::run::TESTS;
use super::side::cargo_s;
use super::{
    alive, cargo_in, crates, git_starts, only, own, parse, run_in, rust_sources, tests_tmp,
    time_kind,
};
use super::{Ran, World};
use crate::Reply;

// The bar, in seconds: a test that takes this long or longer is listed as over it.
pub(super) const BAR: f64 = 0.1;
// How many of the slowest tests under the bar are listed.
// PROCESS: NONE - a length of the report
const SHOWN: usize = 3;
// The words that open the comment declaring a test to be its crate's one end-to-end test, in any comment form.
pub(super) const END_TO_END: &str = "FR-008's one end-to-end test (ask:449-T167-realtree):";

// The flags of `test-times` alone, which no other command reads.
pub(super) const FLAGS: [&str; 3] = [git_starts::FLAG, list::FLAG, list::COUNTS];

// One test's time: its name, the best of its runs, the machine's load in it, whether its last run passed, and whether it ran alone.
struct Timed {
    name: String,
    best: f64,
    load: String,
    passed: bool,
    alone: bool,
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

// What the run of all says of each test it names: its time there (none for one it gave none), and whether it passed. An ignored test
// is not in it, and is marked so.
enum Together {
    Ran(Option<f64>, bool),
    Ignored,
}

fn together(stdout: &str) -> BTreeMap<String, Together> {
    let (_, lines) = alive::split(stdout);
    let times: BTreeMap<&str, f64> = lone::tests(&lines).map(|(t, n)| (n, t)).collect();
    let said = lines.iter().filter_map(|l| {
        let (name, rest) = l.strip_prefix("test ")?.split_once(" ... ")?;
        let name = name.strip_suffix(" - should panic").unwrap_or(name);
        let found = if rest.starts_with("ignored") {
            Together::Ignored
        } else {
            Together::Ran(times.get(name).copied(), !rest.starts_with("FAILED"))
        };
        Some((name.to_owned(), found))
    });
    said.collect()
}

// A crate's tests, built: its directory, its test programs, what each is given, and the folder that holds what they tell, removed at the end.
struct Built {
    dir: PathBuf,
    exes: Vec<String>,
    env: BTreeMap<String, String>,
    _told: TempDir,
}

// One test program of a crate.
struct Program<'a> {
    world: &'a World,
    built: &'a Built,
    exe: &'a str,
}

impl Program<'_> {
    // The names of its tests, the ignored among them.
    fn tests(&self) -> Vec<String> {
        let words = own(&["--list", "--format", "terse"]);
        let listed = run_in(Some(&self.built.dir), self.exe, &words, &self.built.env);
        let names = listed.stdout.lines();
        let names = names.filter_map(|l| l.strip_suffix(": test"));
        names.map(str::to_owned).collect()
    }

    // It run with `words` in a fresh `TMPDIR`, on a tmpfs where the runs wrap, as every test runner here gives (`tmpfs.rs`), and that
    // directory removed however the run ended.
    fn run(&self, words: &[String]) -> Ran {
        let tmp = TempDir::new("test-times");
        let mut env = self.built.env.clone();
        let at = self.world.tmpfs.dir(&tmp);
        tests_tmp(&self.world.root, &mut env, &at);
        let ran = run_in(Some(&self.built.dir), self.exe, words, &env);
        let _ = super::tmpfs::left(&at);
        ran
    }
}

// Each test of one binary but the ignored: all run once together, then those near the bar timed alone up to `runs` times
// (`lone.rs`), the least kept, and no more once one is under the bar.
fn time_binary(program: &Program, (bar, runs): (f64, usize)) -> Vec<Timed> {
    let listed = program.tests();
    let names: Vec<&str> = listed.iter().map(String::as_str).collect();
    let alone = |words: &[String], _: Option<Duration>| program.run(words);
    let all = together(&alone(&own(&alive::TIMES), None).stdout);
    let first = |name: &str| match all.get(name) {
        Some(Together::Ran(took, _)) => *took,
        _ => None,
    };
    let mut under: Vec<(f64, &str)> = names
        .iter()
        .filter_map(|n| Some((first(n).filter(|t| *t < bar)?, *n)))
        .collect();
    under.sort_by(|a, b| b.0.total_cmp(&a.0));
    let slowest: BTreeSet<&str> = under.iter().take(SHOWN).map(|(_, n)| *n).collect();
    let mut timer = Timer::new(&*program.world.beat);
    let mut one = |name: &str| {
        if let Some(Together::Ran(Some(took), passed)) = all.get(name) {
            if *took < bar && !slowest.contains(name) {
                return Timed {
                    name: name.to_owned(),
                    best: *took,
                    load: "beside the others".to_owned(),
                    passed: *passed,
                    alone: false,
                };
            }
        }
        let mut about = first(name).unwrap_or(0.0);
        let mut least: Option<Took> = None;
        let mut passed = false;
        for _ in 0..runs.max(1) {
            let took = timer.run((name, about), None, &alone);
            passed = took.is_some_and(|t| t.passed);
            let Some(took) = took else { continue };
            about = took.seconds;
            least = least.filter(|l| l.calm() <= took.calm()).or(Some(took));
            if took.calm() < bar {
                break;
            }
        }
        Timed {
            name: name.to_owned(),
            best: least.map_or(0.0, |t| t.calm()),
            load: least.map_or("no time given".to_owned(), |t| t.load()),
            passed,
            alone: true,
        }
    };
    let run = |n: &&&str| !matches!(all.get(**n), Some(Together::Ignored));
    names.iter().filter(run).map(|n| one(n)).collect()
}

// One crate's tests built, the build's failure as a `Ran`.
fn build(world: &World, manifest: &Path) -> Result<Built, Ran> {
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
    let told = TempDir::new("rust-git-starts");
    Ok(Built {
        dir: manifest.parent().unwrap_or(Path::new(".")).to_path_buf(),
        exes: test_targets(&built.stdout),
        env: cargo_s(world, manifest, &told.path().join("git")),
        _told: told,
    })
}

// What is said of a crate whose tests did not build.
fn unbuilt(crate_dir: &str, built: &Ran) -> String {
    format!(
        "test-times: {crate_dir}: the tests did not build, so nothing was timed - fix what cargo names:\n{}{}\n",
        built.stdout, built.stderr
    )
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
        "test-times: {crate_dir}: {} test(s), run once together; those near the bar then alone (--exact), best of up to {runs}, a fresh TMPDIR each run, the machine's load taken out; FR-008's bar {bar:.3} s",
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
    for t in timed.iter().filter(|t| t.alone && t.best < bar).take(SHOWN) {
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
            stderr: "usage: make test-times CRATE=<crate dir> (karo-gate rust test-times --crate DIR...): the tests of the crate near the bar timed alone, best of three\n".to_owned(),
            code: 2,
        };
    }
    let (mut stdout, mut stderr, mut code) = (String::new(), String::new(), 0);
    for manifest in crates(&world.root, named) {
        let crate_dir = shown(&world.root, &manifest);
        match build(world, &manifest) {
            Ok(built) => {
                let of = |exe: &String| {
                    let built = &built;
                    time_binary(&Program { world, built, exe }, (bar, runs))
                };
                let timed = built.exes.iter().flat_map(of).collect();
                let e2e = end_to_end(manifest.parent().unwrap_or(Path::new(".")));
                report(&mut stdout, &crate_dir, timed, &e2e, (bar, runs));
            }
            Err(built) => {
                code = 1;
                stderr += &unbuilt(&crate_dir, &built);
            }
        }
    }
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The answer to `test-times`; none for other words, and for its own where they are not ones it takes. It times tests and keeps no result, so it is
// not one of the checks that `parse` reads.
pub(super) fn asked(world: &World, args: &[String]) -> Option<Reply> {
    args.first().filter(|a| *a == "test-times")?;
    let mut rest = args.to_vec();
    "test".clone_into(&mut rest[0]);
    rest.retain(|a| !FLAGS.contains(&a.as_str()));
    let plain = parse(&rest).filter(|_| only::of(&rest).is_empty());
    let Some((_, named, false)) = plain else {
        return None;
    };
    let has = |flag: &str| args.iter().any(|a| a == flag);
    Some(if has(list::COUNTS) {
        list::counts(world)
    } else if has(list::FLAG) {
        list::write(world, &named, &list::HOW)
    } else if has(git_starts::FLAG) && !named.is_empty() {
        git_starts::rows(world, &named)
    } else {
        let timed = test_times(world, &named, BAR, lone::RUNS);
        time_kind::headed(args, false, timed)
    })
}
