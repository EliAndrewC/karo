// The Rust crates' checks (`rust/gate/crates/checks/rust-tooling.md`: "lint", "format", "function cap"). Lint is clippy with
// `-D warnings` over each crate alone (`--no-deps`), the crates' `[lints.clippy]` denying `all` and `pedantic`; format is rustfmt;
// test is `cargo test`; cover is 100% of a crate's lines by its own tests, `cargo llvm-cov`. With no crate there is no work.
//
// The build goes outside the tree, into one directory for each tree. Cargo keys a path package's build by its name, so trees that
// shared a directory would share one test binary, and `make rust-test` could pass on another tree's code.

#![expect(
    clippy::format_collect,
    reason = "a listing's lines are short, and the map reads as the text it writes"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::Reply;
use fancy_regex::Regex;
use karo_gate_core::measure::time_kind;
use karo_project::answer::{self, End};

mod across;
mod again;
mod alive;
mod assertline;
mod cache_servers;
mod changed;
mod comments;
mod cover;
mod dead;
mod drain;
mod drive;
mod failed;
mod fill;
mod fmtfile;
mod fn_length;
mod formats;
mod git_starts;
mod given_back;
mod held_crates;
mod kept;
mod laid_over;
mod left;
mod light;
mod lint;
mod listed;
mod lone;
mod manifests;
mod named;
mod names;
mod new_slow;
mod nice;
mod once;
mod only;
mod own_writes;
mod phase;
mod reaching;
mod run;
mod runlock;
mod said;
mod shared;
mod side;
mod slot;
mod spent;
mod stale;
mod standing;
mod start;
mod target_lock;
mod times;
mod tmpfs;
mod uncounted;
mod under_load;
mod untested;
mod unwired;
mod waiting;
mod words;
use cover::{covered_each, uncovered_each};
use dead::dead_public;
use karo_gate_rustc_base::{crates, rust_sources, rust_text, unit_tests_only};
#[cfg(test)]
use kept::{content_ids, relative, verdict_key};
use kept::{kept_reads, undeclared, undeclared_refusal, Kept, Reads, Told, Verdict};
use manifests::{family, features, features_but, names_itself};
use once::{Built, Part};
use run::{
    cargo, cargo_call, cargo_current, cargo_in, cargo_small, leak_checked, run, run_in, run_seen,
    tested, tests_tmp, Ran,
};
use said::{step, Said};
use words::{fix_for, parse, COMMANDS};

// The name each run is recorded under for `make tool-yield` (`usage_log`).
const USAGE_LOG_TOOL: &str = "rust_checks";
fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// Where everything runs, read once from the environment.
pub struct World {
    // The tree, and the environment the checks read their variables from: the process's own in a run; in a test the one the test gives,
    // so that nothing a session exports reaches it.
    root: karo_text::env::Rooted,
    target: PathBuf,
    cargo: String,
    path_dir: PathBuf,
    target_override: Option<String>,
    no_reuse: bool,
    run_features: String,
    run_bin: String,
    run_dev: bool,
    run_args: String,
    run_spec: String,
    cover_work: Option<PathBuf>,
    // The run's make target, which each step's phase line names (`phase.rs`).
    make: String,
    // The span from which a step that only reads or waits has a phase line (`phase.rs`'s `UNSAID`).
    unsaid: std::time::Duration,
    // when the program began, for a step whose line spans all it did
    began: std::time::SystemTime,
    // Says a line at once on the run's own output, and not at its end (`again.rs`).
    at_once: Box<dyn Fn(&str) + Send + Sync>,
    // How busy the machine is this moment, by a loop timed now (`lone.rs`).
    beat: lone::Beat,
    // The machine's build slots, one held around each cargo call that compiles (`slot.rs`).
    slots: slot::Slots,
    // The small lane beside them, for a test build of one crate alone (`slot.rs`, `kept/alone.rs`).
    small: slot::Slots,
    // The critical slots beside them, for a build on the critical path alone (`slot/critical.rs`): none for a run not marked
    // `KARO_BUILD_CRITICAL`.
    critical: slot::Slots,
    // A `test` run's filter words (`--only`, `make rust-test ONLY=`, `only.rs`), handed to each test binary. Such a run is kept as no
    // crate's green and its `test` Phase line is marked. Empty for every other run.
    only: Vec<String>,
    // Each crate's own filter words, by manifest, in place of `only` in a `test --reaching` run (`only.rs`'s `only_of`).
    each: BTreeMap<PathBuf, Vec<String>>,
    // The fault planted on purpose that a `test` run shows caught (`--planted`, `only.rs`); empty for every other run.
    planted: String,
    // The crates a `test --reaching` run only compiles (`check`) beside the ones it tests, in the same wait (`once.rs`).
    beside: Vec<String>,
    // The place kept from one of the run's builds to the next (`slot/stay.rs`).
    stay: slot::stay::Stay,
    // What the run's joined builds named, for a crate's own build after one (`kept/twice.rs`).
    together: kept::twice::Together,
    // The libraries that did not compile, whose crates above are not built (`waiting.rs`).
    broken: waiting::Broken,
    // A `test` or `lint` run's revision (`--own`, `make rust-test RUST_OWN=`, `make static LINT_OWN=`, `changed.rs`): only the crates
    // whose own files changed since its merge base with HEAD are tested or linted. None for every other run.
    own: Option<String>,
    // Whether a coverage run over the same crates follows a `test` run (`--cover-next`, `kept/part.rs`).
    cover_next: bool,
    // What a `test --reaching` run read of the tree to pick its tests (`reaching.rs`), so that it reads it no second time.
    read: Option<Kept>,
    // The files that no `mod` line names, where such a run looked for them before its build (`unwired.rs`).
    unnamed: Option<Vec<PathBuf>>,
    // Whether the test runs' TMPDIR is a tmpfs in namespaces of their own (`tmpfs.rs`; `KARO_TESTS_TMPFS=0` turns it off).
    tmpfs: tmpfs::Tmpfs,
    // The compiler cache the trees share (`shared.rs`).
    shared: shared::Shared,
    // Each start of the formatter that no phase line bears yet (`formats.rs`).
    formats: formats::Formats,
}

fn own(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
// Each file's lines that no test ran, and the first line of each function that no test called: the one reader of the coverage floor. A
// closure never called counts though its line runs, as it does in llvm-cov's own `--fail-under-lines` summary. A generic function
// is listed only where no build of it ran (`names.rs`). Of two runs' reports in one text, a line that either ran is reached (`cover.rs`).
fn lcov_missed(text: &str) -> BTreeMap<String, Vec<u32>> {
    lcov_read(text).0
}

// [`lcov_missed`], and each file's lines that ran themselves while a closure or function opening on them was never called.
fn lcov_read(text: &str) -> (cover::Missed, BTreeMap<String, BTreeSet<u32>>) {
    let mut lines: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    let mut ran: BTreeSet<(String, u32)> = BTreeSet::new();
    let mut calls: BTreeMap<(String, u32, String), u64> = BTreeMap::new();
    let mut path = String::new();
    let mut starts: BTreeMap<String, u32> = BTreeMap::new();
    for line in text.lines() {
        if let Some(p) = line.strip_prefix("SF:") {
            p.clone_into(&mut path);
            starts.clear();
        } else if let Some((at, name)) = line.strip_prefix("FN:").and_then(|r| r.split_once(',')) {
            starts.insert(name.to_owned(), at.parse().unwrap_or(0));
        } else if let Some((n, name)) = line.strip_prefix("FNDA:").and_then(|r| r.split_once(',')) {
            if let Some(at) = starts.get(name) {
                let slot = calls
                    .entry((path.clone(), *at, names::function_of(name)))
                    .or_default();
                *slot = (*slot).max(n.parse().unwrap_or(0));
            }
        } else if let Some((at, n)) = line.strip_prefix("DA:").and_then(|r| r.split_once(',')) {
            let at = at.parse().unwrap_or(0);
            if n.split(',').next() == Some("0") {
                lines.entry(path.clone()).or_default().insert(at);
            } else {
                ran.insert((path.clone(), at));
            }
        }
    }
    for (p, at) in &ran {
        if let Some(left) = lines.get_mut(p) {
            left.remove(at);
        }
    }
    lines.retain(|_, left| !left.is_empty());
    let mut never: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    for ((p, at, _), n) in &calls {
        if *n == 0 && lines.entry(p.clone()).or_default().insert(*at) {
            never.entry(p.clone()).or_default().insert(*at);
        }
    }
    let lines = lines
        .into_iter()
        .map(|(p, v)| (p, v.into_iter().collect()))
        .collect();
    (lines, never)
}

fn tail(text: &str) -> &str {
    let at = text.char_indices().rev().nth(3999).map_or(0, |(i, _)| i);
    &text[at..]
}

fn check(world: &World, cmd: &str, manifest: &Path, formatting_check: bool) -> Ran {
    match cmd {
        // No content ids here, so each pass counts as a wide compile, though it is held in the small lane all the same. A run's own lint
        // goes through `stepped`, which hands the ids on (`lint.rs`).
        "lint" => lint::linted(world, manifest, None).0,
        "test" | "test-counters" | "test-no-counters" => tested(world, cmd, manifest, false).0,
        c if c == words::run_verb() => {
            // `<WORD>_BIN` runs another of the crate's binaries, and `<WORD>_DEV` runs it in the dev profile: the work-budget review counts
            // a building map's work with `l7r-building-maps`, whose dev build shares the test builds' dependencies where a release build would
            // start from nothing.
            let mut args = vec!["run"];
            if !world.run_dev {
                args.push("--release");
            }
            args.push("--quiet");
            if !world.run_features.is_empty() {
                args.extend(["--features", world.run_features.as_str()]);
            }
            args.extend(["--bin", world.run_bin.as_str()]);
            let after: Vec<&str> = if world.run_args.is_empty() {
                vec![world.run_spec.as_str()]
            } else {
                world.run_args.split_whitespace().collect()
            };
            cargo(world, &args, manifest, &after)
        }
        "dead" => {
            let dead = dead_public(&world.root, manifest);
            let why: String = dead
                .iter()
                .flat_map(|n| {
                    [
                        "  pub fn ",
                        n.as_str(),
                        ": nothing in Rust calls it - delete it, or call it\n",
                    ]
                })
                .collect();
            Ran {
                code: i32::from(!dead.is_empty()),
                stdout: String::new(),
                stderr: why,
            }
        }
        "cover" => {
            let (mut got, said) = covered_each(world, &[&manifest.to_path_buf()], None);
            eprint!("{said}");
            cover_ran(&got.remove(manifest).unwrap_or_default())
        }
        _ if formatting_check => cargo(world, &["fmt", "--check"], manifest, &[]),
        // a message the pass put on a line of its own is named here, where it is written, and not first by a landing's coverage run
        _ => assertline::format_crate(world, manifest),
    }
}

// The `cargo test` words of a test run: the counting build has every feature, the counting-free one every feature but `counters`. With
// `no_run`, the words of its build alone, which is the same build, so the run then finds it fresh.
fn test_args(cmd: &str, manifest: &Path, no_run: bool) -> Vec<String> {
    let mut args = own(&["test"]);
    if no_run {
        args.push("--no-run".to_owned());
    }
    args.push("--quiet".to_owned());
    match cmd {
        "test-counters" => args.push("--all-features".to_owned()),
        "test-no-counters" => args.extend(features_but(manifest, "counters")),
        _ => {}
    }
    args
}

// A crate's test build in cargo's own words, in the lane it was `told`, its `build` line written.
fn test_built(world: &World, cmd: &str, manifest: &Path, told: &Told) -> Ran {
    let mut words = test_args(cmd, manifest, true);
    // counted (`phase::counted`): its JSON is read and taken out, so a failure still reads as cargo's
    words.extend(own(&[phase::JSON, run::TESTS]));
    let args: Vec<&str> = words.iter().map(String::as_str).collect();
    let began = karo_event_log::guards::event_log_hooks::began();
    let _held = phase::opened(world, "build", &[manifest], began);
    // a link that fails on the mixed state a killed build left is healed and asked once more (`stale.rs`)
    let (built, count) = phase::counted(stale::built(world, &args, manifest, told));
    phase::wrote_compiled(world, "build", &[manifest], (began, built.code), &count);
    built
}

// `check`, with its phase line written where it is a step of its own (`phase::step_of`). The line is written here, in `answer_wide`'s
// loop, and not inside `check`, whose coverage run writes its own lines (`cover.rs`).
//
// A test run's build is timed apart from its tests. The `cargo test` run here is a fresh run's or `test-no-counters`'s, and would
// compile inside its one call. So its build is asked first, `--no-run` with the run's own words, and booked `build`; the run then finds
// it fresh and is booked `test`. A build that fails is the crate's answer, in cargo's own words, and nothing runs after it.
//
// `built` says that the binary key's build ran and passed but named no binary. It wrote the `build` line already, and the run compiles
// nothing, so no build is asked again. Where that build failed, `once.rs` has asked it again already, and this is not reached.
//
// A lint is told its lane pass by pass (`lint.rs`), from the run's content ids (`inputs`), inside the span of its `lint` line.
fn stepped(
    world: &World,
    cmd: &str,
    manifest: &Path,
    formatting_check: bool,
    (built, told): (bool, &Told),
    inputs: Option<&Kept>,
) -> Ran {
    if phase::step_of(cmd) == Some("test") && !built {
        let built = test_built(world, cmd, manifest, told);
        if built.code != 0 {
            return built;
        }
    }
    let began = karo_event_log::guards::event_log_hooks::began();
    let _held = phase::step_of(cmd).map(|step| phase::opened(world, step, &[manifest], began));
    if cmd == "lint" {
        let (done, count) = lint::linted(world, manifest, inputs);
        // a library's error that its own lint told is not told again, nor by a line that names this crate for it
        if let Some(waits) = world.broken.repeated(world, manifest, &done) {
            return waits;
        }
        // a red lint names its lints on its line (`lint::named`)
        let lints = (done.code != 0).then(|| lint::named(&done.stderr));
        phase::wrote_lint(world, manifest, (began, done.code), &count, lints.as_ref());
        return done;
    }
    if cmd == "check" {
        return reaching::compiled(world, manifest, inputs);
    }
    let (mut done, caught, starts) = match phase::step_of(cmd) {
        // a test run past its bound is recorded alive, and its record named on its line (`alive.rs`)
        Some("test") => {
            let (done, caught, starts) = tested(world, cmd, manifest, true);
            (done, caught, Some(starts))
        }
        _ => (check(world, cmd, manifest, formatting_check), None, None),
    };
    if cmd == "format" {
        phase::wrote_format(world, cmd, &[manifest], (began, done.code));
    } else if let Some(step) = phase::step_of(cmd) {
        // a red test run's output is kept and named (`failed.rs`)
        let failed = (step == "test")
            .then(|| failed::keep(world, manifest, &mut done))
            .flatten();
        phase::wrote_alive(
            world,
            step,
            &[manifest],
            (began, done.code),
            (
                caught.as_deref(),
                failed.as_deref(),
                starts,
                &new_slow::Slow::default(),
            ),
        );
    }
    done
}

// PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full
// A crate's coverage verdict: each file with the lines no test reaches, and what its run says: the step a red one failed at
// (`cover/red.rs`), and the `SLOW` line of tests past their bound, green or red (`alive.rs`). Those words are the crate's own output, so they stand under its `FAILED` line wherever the check's output is kept.
fn cover_ran((got, why): &(cover::Missed, String)) -> Ran {
    let listing: String = got
        .iter()
        .map(|(p, v)| {
            format!(
                "{p} - lines no test reaches: {}\n",
                v.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    Ran {
        code: i32::from(!got.is_empty()),
        stdout: listing,
        stderr: why.clone(),
    }
}

// A crate's directory as the checks name it, from the tree's root.
fn shown(world: &World, manifest: &Path) -> String {
    let dir = manifest.parent().unwrap_or(&world.root);
    dir.strip_prefix(&world.root)
        .unwrap_or(Path::new(""))
        .display()
        .to_string()
}

// A green result kept. Only a check's is: `make format` rewrites the files its key was read from. A coverage pass keeps the crate's
// tests' green too, where those are all its `cargo test` runs and the builder's change writes none of them (`new_slow::owed`).
fn keep_green(
    world: &World,
    cmd: &str,
    manifest: &Path,
    verdict: Verdict,
    inputs: Option<&Kept>,
    formatting_check: bool,
) {
    if cmd == "format" && !formatting_check {
        return;
    }
    // a filtered run is a part of the crate's tests: kept as that part's green, never the crate's (`kept/part.rs`)
    if !world.only_of(manifest).is_empty() {
        return verdict.keep_part(world, manifest, inputs);
    }
    verdict.keep();
    let answers =
        || unit_tests_only(manifest) && !new_slow::owed(&world.root, &shown(world, manifest));
    if let Some(k) = inputs.filter(|_| cmd == "cover" && answers()) {
        Verdict::keep_tests(world, manifest, k);
    }
}

// The runs of every owed crate that go together rather than a crate at a time: the coverage, the tests (`side.rs`), and the lint: where
// `wide` is not 0 and enough crates are owed, `wide` passes at once in one wide slot (`lint/wide.rs`), else on the critical path, in
// turn on one place (`once.rs`). A counting-free run (`test-no-counters`) keeps no result, and goes a crate at a time.
fn owed_together(
    world: &World,
    cmd: &str,
    asked: &[(&PathBuf, (Verdict, bool))],
    (inputs, wide): (Option<&Kept>, usize),
) -> BTreeMap<PathBuf, Ran> {
    match cmd {
        "lint" if wide > 0 && lint::wide::pays(world, owed_of(asked).len()) => {
            lint::wide::linted_side_by_side(world, asked, (wide, inputs))
        }
        "lint" => once::lints(world, asked, inputs),
        "cover" => owed_coverage(world, asked, inputs)
            .into_iter()
            .map(|(m, got)| (m, cover_ran(&got)))
            .collect(),
        "test" | "test-counters" => side::tests_side_by_side(world, asked, (cmd, inputs)),
        _ => BTreeMap::new(),
    }
}

// The coverage of every crate whose kept result does not stand, run together, each kept by its instrumented binary too.
fn owed_coverage(
    world: &World,
    asked: &[(&PathBuf, (Verdict, bool))],
    inputs: Option<&Kept>,
) -> BTreeMap<PathBuf, (cover::Missed, String)> {
    let (got, said) = covered_each(world, &owed_of(asked), inputs);
    eprint!("{said}");
    got
}

// The crates whose kept result does not stand.
fn owed_of<'a>(asked: &[(&'a PathBuf, (Verdict, bool))]) -> Vec<&'a PathBuf> {
    asked
        .iter()
        .filter(|(_, a)| !a.1)
        .map(|(m, _)| *m)
        .collect()
}

// A green test run's line for its crate: the first binary's summary, or a filtered run's count. A filter that ran no test is made its
// crate's failure (`only.rs`).
fn test_line(only: &[String], cmd: &str, shown: &str, done: &mut Ran, stdout: &mut String) {
    if done.code != 0 {
        return;
    }
    if !only.is_empty() {
        only::judge(only, shown, done, stdout);
    } else if cmd.starts_with("test") {
        if let Some(summary) = done.stdout.lines().find(|l| l.starts_with("test result:")) {
            let _ = writeln!(stdout, "rust-checks: {cmd} on {shown}: {summary}");
        }
    }
}

// The crates of `found` that this run takes, and the answers of those a counting run leaves out.
fn counted(world: &World, cmd: &str, found: Vec<PathBuf>) -> (Vec<PathBuf>, Vec<(String, End)>) {
    let has = |m: &PathBuf| cmd != "test-counters" || features(m).iter().any(|f| f == "counters");
    let (taken, left): (Vec<PathBuf>, Vec<PathBuf>) = found.into_iter().partition(has);
    let left = left.iter().map(|m| (shown(world, m), End::NotRun));
    (taken, left.collect())
}

// A counting run with no crate to run: what was said, and the answer.
fn uncounting(mut stdout: String, cmd: &str, ends: &[(String, End)]) -> Reply {
    stdout.push_str(&answer::told(step(cmd), ends));
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

// `answer_wide` with no lint in a wide slot: the tests' form.
#[cfg(test)]
fn answer(world: &World, cmd: &str, named: &[String], formatting_check: bool) -> Reply {
    answer_wide(world, cmd, named, formatting_check, 0)
}

// Each crate of a run with its kept result, asked.
type Asked<'a> = Vec<(&'a PathBuf, (Verdict, bool))>;

// The refusal of a test run over a crate that declares a read of `specs/`, whose sources read the tree undeclared, or whose readers are not all named.
fn unread(world: &World, reads: Option<Reads>, found: &[PathBuf]) -> Option<Reply> {
    if reads != Some(Reads::Tests) {
        return None;
    }
    if let Some(refused) = kept::specs::refused(world, found) {
        return Some(refused);
    }
    let blind = undeclared(found);
    if !blind.is_empty() {
        return Some(undeclared_refusal(world, &blind));
    }
    kept::readers_refused(&world.root, found)
}

// The run's answer. A lint's passes go `wide` at once in one wide slot, where `wide` is not 0 (`lint/wide.rs`).
fn answer_wide(
    world: &World,
    cmd: &str,
    named: &[String],
    formatting_check: bool,
    wide: usize,
) -> Reply {
    let (found, mut stdout) = held_crates::kept(&world.root, crates(&world.root, named));
    // no crate at all, and not for one held back
    let none = found.is_empty() && stdout.is_empty();
    if let Some(refused) = untested::refused(world, cmd, none) {
        return refused;
    }
    if found.is_empty() && world.beside.is_empty() {
        return held_crates::nothing(&stdout, cmd);
    }
    // The counting build is run only where there is one. A crate with no `counters` feature builds the same with `--all-features` as
    // without (a test-only feature such as `testkit` is on in the test build already), so it is left out before any file is read
    // for it, answered as not run, and a run with no other crate ends here (534 T23).
    let (found, uncounted_ends) = counted(world, cmd, found);
    if !uncounted_ends.is_empty() {
        let _ = writeln!(
            stdout,
            "rust-checks: {cmd} passes over {} crate(s) with no counters feature, whose counting build is their default one",
            uncounted_ends.len()
        );
        if found.is_empty() && world.beside.is_empty() {
            return uncounting(stdout, cmd, &uncounted_ends);
        }
    }
    let reads = kept_reads(cmd);
    if let Some(refused) = unread(world, reads, &found) {
        return refused;
    }
    // the crates only compiled beside the tests, read with them: a compile's keys read no file for a test's sake
    let (beside, left_out) = if world.beside.is_empty() {
        (Vec::new(), String::new())
    } else {
        held_crates::kept(&world.root, crates(&world.root, &world.beside))
    };
    let inputs = reads.map(|r| {
        if let Some(read) = &world.read {
            return Kept {
                reads: r,
                ..read.clone()
            };
        }
        phase::stretch(world, "kept-read", &found, || {
            Kept::read(world, cmd, r, &[&found[..], &beside[..]].concat())
        })
    });
    let compiles = inputs.as_ref().filter(|_| !beside.is_empty());
    let compiles = compiles.map(|k| Kept {
        reads: Reads::Source,
        ..k.clone()
    });
    let inputs = inputs.as_ref();
    // under `--own`, only the crates whose own files changed, not those built on them (`changed.rs`)
    let pick = || changed::pick(world, cmd, inputs, found);
    let picked = match &world.own {
        Some(_) => phase::stretch(world, "own-pick", &[], pick),
        None => pick(),
    };
    let (found, stood) = match picked {
        Ok(picked) => {
            stdout.push_str(&picked.line);
            // a crate tested only for a file it reads is tried on the program that stands (`standing.rs`)
            let all = picked.found.clone();
            let (left, said) = standing::passed(world, picked.found, &picked.reading, inputs);
            stdout.push_str(&said);
            let stood = all.iter().filter(|m| !left.contains(m));
            let stood = stood.map(|m| (shown(world, m), End::Passed));
            let stood = stood.chain(uncounted_ends).collect();
            (left, stood)
        }
        Err(why) => {
            return Reply {
                stdout,
                stderr: why,
                code: 1,
            }
        }
    };
    // before anything is built (`unwired.rs`, `uncounted.rs`), and of the crates left to run alone, not of every one the pick was made from
    let asked = || found.iter().chain(&beside);
    let refused = unwired::refused(world, cmd, asked());
    if let Some(refused) = refused.or_else(|| uncounted::refused(world, cmd, asked())) {
        return Reply {
            stdout: stdout + &refused.stdout,
            ..refused
        };
    }
    let escaped = if cmd == "cover" {
        match cover::tries::begin(world, &found, &cover::tries::escape()) {
            Ok(escaped) => escaped,
            Err(held) => return held,
        }
    } else {
        false
    };
    // a coverage task's tests run in the coverage folder, which holds their build (`cover/part.rs`)
    let (served, plain) = cover::part::parted(world, cmd, &found);
    let tests = Part {
        cmd,
        found: &found,
        inputs,
    };
    let compiled = compiles.as_ref().map(|k| Part {
        cmd: "check",
        found: &beside,
        inputs: Some(k),
    });
    // every crate's kept result is asked first, so that what the rest owe is built together and run side by side
    // (a promotion's a family at a time, `side.rs`)
    let owed = Part {
        found: &plain,
        ..tests
    };
    let (built, compiles_built) =
        side::family_by_family(world, owed, compiled).unwrap_or_else(|| {
            let parts: Vec<Part> = std::iter::once(owed).chain(compiled).collect();
            let mut each = once::built(world, &parts, None).into_iter();
            let mut built = each.next().unwrap_or_default();
            let ran = owed_together(world, cmd, &built.asked, (inputs, wide));
            built.done.extend(ran);
            (built, each.next())
        });
    let covered = cover::part::built(world, &served, inputs);
    let mut built = side::placed(&found, vec![built, covered]);
    let clean = clean_of(&built);
    let mut reply = finished(world, tests, &mut built, formatting_check, (stdout, stood));
    if cmd == "cover" {
        let said = cover::tries::ran(world, &found, escaped, &clean);
        reply.stderr.push_str(&said);
    }
    if cmd == "test" && reply.code == 0 {
        reply.stdout.push_str(&fill::filled(world));
    }
    if let Some((part, mut built)) = compiled.zip(compiles_built) {
        let compiled = finished(world, part, &mut built, false, (left_out, Vec::new()));
        reply.stdout.push_str(&compiled.stdout);
        reply.stderr.push_str(&compiled.stderr);
        reply.code = reply.code.max(compiled.code);
    }
    reply
}

// The crates of a part whose kept result stands or whose run was green.
fn clean_of(built: &Built<'_>) -> Vec<PathBuf> {
    let green = |m: &PathBuf| built.done.get(m).is_some_and(|ran| ran.code == 0);
    let asked = built.asked.iter();
    let clean = asked.filter(|(m, (_, stands))| *stands || green(m));
    clean.map(|(m, _)| (*m).clone()).collect()
}

// A part of a run once its builds and the tests run together are done (`built`): each crate's line, what is still to run a crate at a
// time, and the closing lines. `stdout` is what the run has said already, `ends` the crates it has passed already.
fn finished(
    world: &World,
    part: Part<'_, '_>,
    built: &mut Built<'_>,
    formatting_check: bool,
    (stdout, ends): (String, Vec<(String, End)>),
) -> Reply {
    let (cmd, inputs) = (part.cmd, part.inputs);
    let mut said = Said {
        stdout,
        stderr: String::new(),
        ends,
        bad: 0,
        left: 0,
    };
    for (manifest, ask) in std::mem::take(&mut built.asked) {
        let shown = shown(world, manifest);
        let (verdict, stands) = ask;
        let at = (cmd, manifest.as_path(), shown.as_str());
        if let Some(line) = built.across.get(manifest) {
            said.stdout.push_str(line);
            said.ends.push((shown, End::Passed));
            continue;
        }
        if stands {
            said.stood(world, at, &verdict, inputs);
            continue;
        }
        let line = kept::readers_said(world.only_of(manifest), cmd, &shown, &verdict.readers);
        said.stdout.push_str(&line);
        let lane = (verdict.built, &verdict.told);
        let done = built
            .done
            .remove(manifest)
            .unwrap_or_else(|| stepped(world, cmd, manifest, formatting_check, lane, inputs));
        said.ended(world, at, (verdict, done), (inputs, formatting_check));
    }
    let counts = (part.found.len() - said.left, said.bad);
    let ends = said.ends;
    if cmd == "test" {
        cover::tries::passed(world, &ends);
    }
    let mut reply = summed(world, cmd, counts, said.stdout, said.stderr);
    reply.stdout.push_str(&answer::told(step(cmd), &ends));
    reply
}

// The run's closing lines: red with the fix where a crate failed, else the clean count.
fn summed(
    world: &World,
    cmd: &str,
    (found, bad): (usize, usize),
    mut stdout: String,
    mut stderr: String,
) -> Reply {
    if bad > 0 {
        let _ = writeln!(
            stderr,
            "rust-checks: {bad} crate(s) failed {cmd} - {}",
            fix_for(cmd)
        );
        return Reply {
            stdout,
            stderr,
            code: 1,
        };
    }
    let _ = writeln!(stdout, "rust-checks: {cmd} clean on {found} crate(s)");
    stdout.push_str(&only::noted(world));
    Reply {
        stdout,
        stderr,
        code: 0,
    }
}

// `uncovered --crate X`: the crates' unreached lines as JSON, by file.
fn uncovered_json(world: &World, named: &[String]) -> Reply {
    let mut all: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let found = crates(&world.root, named);
    let (got, said) = uncovered_each(world, &found.iter().collect::<Vec<_>>());
    eprint!("{said}");
    all.extend(got.into_values().flatten());
    Reply {
        stdout: serde_json::to_string(&all).unwrap_or_default() + "\n",
        stderr: String::new(),
        code: 0,
    }
}

fn cargo_exe(installed: &Path) -> String {
    if installed.is_file() {
        installed.display().to_string()
    } else {
        "cargo".to_owned()
    }
}

// The run's target directory: the one `CARGO_TARGET_DIR` gives, where it is not empty, else the tree's in the home cache. The run lock
// and its record (`runlock.rs`) and the coverage families' directories are written under it too, so they must stand
// where cargo builds: a run given a scratch target would otherwise write them under the home cache, which it never builds in.
fn target_of(home: &Path, tree: &str, set: Option<&str>) -> PathBuf {
    set.filter(|s| !s.is_empty()).map_or_else(
        || karo_project::builds::or_tools(home).join(tree),
        PathBuf::from,
    )
}

// The target directory of the tree at `tree`, read from the environment without the rest of its world.
fn target_in(tree: &Path) -> PathBuf {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let set = std::env::var("CARGO_TARGET_DIR").ok();
    let name = karo_text::builder_pool::cache_name(tree);
    target_of(&home, &name, set.as_deref())
}

// The world of the tree at `tree`, whichever tree asks.
fn world_in(tree: PathBuf, make: String) -> World {
    let began = karo_event_log::guards::event_log_hooks::began();
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let cargo_bin = home.join(".cargo/bin/cargo");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let word = words::run_verb().to_uppercase().replace('-', "_");
    let run_var = |k: &str| var(&format!("{word}_{k}"));
    let root = karo_text::env::Rooted::process(tree.clone());
    nice::at_start(&root, 0, &nice::to_stderr);
    let [slots, small, critical] = slot::critical::sets(&root, &home);
    let set = std::env::var("CARGO_TARGET_DIR").ok();
    let target = target_in(&tree);
    let shared = shared::Shared::of(&tree, &slots.dir, &home, Path::new("/proc"));
    World {
        shared,
        slots,
        small,
        critical,
        target,
        cargo: cargo_exe(&cargo_bin),
        path_dir: home.join(".cargo/bin"),
        target_override: set,
        // Set by the make escape `FRESH=1 REASON="..."`, which records why, and by `make done FULL=1`, which has a logged path of its
        // own. A person asks for a fresh run through one of those, so that reuse is not turned off without a word.
        no_reuse: !var("KARO_RUST_FRESH").is_empty(),
        run_features: run_var("FEATURES"),
        run_bin: Some(run_var("BIN"))
            .filter(|b| !b.is_empty())
            .unwrap_or_else(|| words::run_verb().to_owned()),
        run_dev: !run_var("DEV").is_empty(),
        run_args: run_var("ARGS"),
        run_spec: run_var("SPEC"),
        cover_work: std::env::var_os("KARO_RUST_COVER_WORK").map(PathBuf::from),
        unsaid: phase::unsaid(&make),
        make,
        began,
        at_once: Box::new(again::to_stdout),
        beat: lone::beat(&root),
        tmpfs: tmpfs::Tmpfs::of(&|k| std::env::var(k).ok()),
        root,
        only: Vec::new(),
        each: BTreeMap::new(),
        planted: String::new(),
        beside: Vec::new(),
        stay: slot::stay::Stay::default(),
        together: kept::twice::Together::default(),
        broken: waiting::Broken::default(),
        own: None,
        cover_next: false,
        read: None,
        unnamed: None,
        formats: formats::Formats::default(),
    }
}

// Each `--crate` word is resolved first (`named.rs`): a bare name that one crate bears is that crate, and any other miss is refused with
// the `CRATE=` to pass. The lines saying what resolved open the reply.
fn dispatch(world: &World, args: &[String]) -> Reply {
    match named::resolve(&world.root, args) {
        Ok((args, said)) => {
            let mut reply = routed(world, &args);
            phase::left_format(world, reply.code);
            reply.stdout.insert_str(0, &said);
            reply
        }
        Err(why) => Reply {
            stdout: String::new(),
            stderr: why,
            code: 2,
        },
    }
}

fn routed(world: &World, args: &[String]) -> Reply {
    // `make format FILE=<path>` (`fmtfile.rs`): the files named, alone
    if args.iter().any(|a| a == "--file") {
        return fmtfile::format_files(world, args);
    }
    if let Some(reply) = times::asked(world, args) {
        return reply;
    }
    let Some((cmd, named, flag)) = parse(args) else {
        return Reply {
            stdout: String::new(),
            stderr: only::uncrated(args).unwrap_or_else(|| format!(
                "usage: karo-gate rust {{{}}} [--crate DIR]... [--check]\n       karo-gate rust lint --fix --crate DIR...\n       karo-gate rust lint [--crate DIR]... [--own REV] --wide\n       karo-gate rust test --crate DIR... --only \"FILTER ...\" [--planted \"FAULT\"]\n       karo-gate rust test [--crate DIR]... --own REV\n       karo-gate rust format --file PATH... [--check]\n       karo-gate rust test-times [--git] --crate DIR...\n       karo-gate rust test-times --list [--crate DIR]... | --counts\n       karo-gate rust fn-length --base REV | --held | --all\n",
                [COMMANDS, &[words::run_verb()]].concat().join(",")
            )),
            code: 2,
        };
    };
    if cmd == "uncovered" {
        uncovered_json(world, &named)
    } else if args.iter().any(|a| a == "--fix") {
        lint::fix::run(world, &named)
    } else {
        answer_wide(world, cmd, &named, flag, lint::wide::width(world, args))
    }
}

// The run's lock (`rustc/runlock.rs`): a check holds every directory it writes for its whole length. The checks of its own run (the
// outermost `make`) share it, and another run's wait for it.
fn locked_dispatch(world: &World, args: &[String], taker: &runlock::Taker) -> Reply {
    let mut words = args.to_vec();
    if let Some(first) = words.first_mut().filter(|w| *w == "test-times") {
        "test".clone_into(first);
        words.retain(|a| !times::FLAGS.contains(&a.as_str()));
    }
    // a usage error writes nothing, nor do a one-file format (`--file`, which `parse` does not read) and the list's counts: none takes the lock
    let counts = args.iter().any(|a| a == times::list::COUNTS);
    if counts || parse(&words).is_none() {
        return dispatch(world, args);
    }
    let held = phase::stretch(world, "lock-wait", &[], || {
        runlock::take(&runlock::dirs_of(world), taker, &args[0], &mut |line| {
            eprint!("{line}");
        })
    });
    match held {
        Ok(_held) => {
            phase::stretch(world, "shared-began", &[], || world.shared.began(world));
            let reply = kept::same_code::around(world, &args[0], &|| dispatch(world, args));
            world.shared.ended(world);
            reply
        }
        Err(why) => Reply {
            stdout: String::new(),
            stderr: why,
            code: 1,
        },
    }
}

// `karo-gate rust <cmd> [--crate DIR]... [--check]`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let tree = || std::env::var_os("KARO_GATE_TREE").map_or_else(crate::top, PathBuf::from);
    cli_in(&tree, args)
}

// [`cli`] for the tree `tree` gives: a test's own, whose pool has no log of 50 MB to read.
fn cli_in(tree: &dyn Fn() -> PathBuf, args: &[String]) -> Reply {
    let cmd = args.first().map_or("", String::as_str);
    // the steps that compile nothing, and a light builder's tree, which compiles nothing (`light.rs`): no lock, no world
    if let Some(said) = light::unbuilt(tree, cmd, args.get(1..).unwrap_or_default()) {
        return said;
    }
    let args = &match fmtfile::by_hand(&tree(), args) {
        Ok(words) => words,
        Err(reply) => return reply,
    };
    // another project's own program for the step, where its settings list one
    if let Some(said) = listed::run(&tree(), args) {
        return said;
    }
    let taker = runlock::Taker::here();
    // a load run (`under_load.rs`) joins no run's lock: its copies' own checks are runs of its make
    if cmd == under_load::STEP {
        let world = world_in(tree(), phase::run_target(&taker.run_what, cmd));
        let warden = std::env::var_os(under_load::WARDEN).is_some();
        let knobs = under_load::Knobs::here();
        return under_load::entry(
            &world,
            &args[1..],
            &knobs,
            warden,
            Box::new(std::io::stdin()),
        );
    }
    // a launcher's own cargo call, which its builder's run may stand beside: no lock
    if cmd == shared::TOOL {
        let mut world = world_in(tree(), phase::run_target(&taker.run_what, cmd));
        let shared = std::mem::take(&mut world.shared);
        return shared::tool(&world, shared, &args[1..]);
    }
    // a set tried on the programs that stand in the correctness tier's tree, which writes no check's directory: no lock
    if let (laid_over::STEP, Some(here)) = (cmd, args.get(1)) {
        let here = Path::new(here);
        let common = karo_text::layout::common_git_dir(here);
        let trees = karo_text::builder_pool::read_all(&common);
        let tier = trees.into_iter().find(karo_text::builder_pool::Tree::check);
        let tier = tier.map(|t| world_in(t.tree, phase::run_target(&taker.run_what, cmd)));
        return laid_over::run(here, tier.as_ref(), &args[2..]);
    }
    let run = || {
        checks(
            args,
            cmd,
            &|| world_in(tree(), phase::run_target(&taker.run_what, cmd)),
            &taker,
        )
    };
    let target = target_in(&tree());
    let own = karo_os::tool::account_home().unwrap_or_default();
    eprint!(
        "{}",
        drive::placed(&tree(), &target, &karo_project::builds::or_tools(&own))
    );
    drive::run(&target, &run, &to_stderr)
}

// A line of the drive watch, said as it comes.
fn to_stderr(line: &str) {
    eprint!("{line}");
}

// A run of the checks over the world `here` reads (`cli`'s, from the environment; a test's, a scratch tree).
fn checks(args: &[String], cmd: &str, here: &dyn Fn() -> World, taker: &runlock::Taker) -> Reply {
    // the filter is read from the arguments alone, never from the environment: make exports `ONLY=` to every recipe, and only
    // `make rust-test` hands it on
    let world = World {
        only: only::of(args),
        planted: only::planted(args),
        own: changed::of(args),
        cover_next: args.iter().any(|a| a == kept::part::FLAG),
        ..here()
    };
    // a run filtered to the tests a change reaches (`reaching.rs`) runs in a world made here, with its own filters and no revision
    let part = |only: Vec<String>| World {
        only,
        own: None,
        ..here()
    };
    let then = |w: &World, a: &[String]| locked_dispatch(w, a, taker);
    let mut reply = reaching::routed(&world, cmd, args, &part, &then)
        .unwrap_or_else(|| locked_dispatch(&world, args, taker));
    // a run that owed nothing answers so, in the one form too
    if reply.code == 0
        && karo_project::build::STEPS.contains(&step(cmd))
        && !reply.stdout.contains("answer: ")
    {
        reply.stdout.push_str(&answer::told(step(cmd), &[]));
    }
    crate::stamp::record_for(
        &world.root,
        USAGE_LOG_TOOL,
        if reply.code == 0 { "passed" } else { "refused" },
    );
    reply
}

#[cfg(test)]
mod tests;
