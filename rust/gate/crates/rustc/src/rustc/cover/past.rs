// The coverage builds of a group past a crate that does not compile. `cargo test` stops at the first crate that fails and has no
// `--keep-going`, so on a red group cargo is asked once more, by `cargo build`, which has: it builds every test binary that can be built,
// what stands is not compiled again, and its messages name each crate that failed. A crate left without a binary is red by its own errors
// or by those of the crates it is built on; one that neither explains (a compiler killed, say) is left to be asked alone,
// and so is one whose link failed on the mixed state of a killed build, which that ask heals (`stale.rs`).
//
// NOT AT ONCE, in place of `cargo test`: `cargo build --tests` has no word for the libraries' tests alone, so on every green run it would
// link the programs' test binaries as well.
//
// WHY: a group asked again a crate at a time took a minute and more each time, in which nobody was told the error (S3409).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::kept::depended;
use super::super::{crates, own, phase, run_in, shown, stale, Ran, World};
use super::{canon, package_name, test_binaries, Built};

// The words of a build of every test binary that can be built. The profile is `cargo test`'s own: under `cargo build`'s, a setting of
// `[profile.test]` would have cargo compile again what a test build made.
pub(in crate::rustc) const WORDS: [&str; 6] = [
    "build",
    "--tests",
    "--profile",
    "test",
    "--keep-going",
    "--quiet",
];

// The errors the compiler names in cargo's JSON messages, each with its crate's manifest.
fn named(stdout: &str) -> impl Iterator<Item = (PathBuf, String)> + '_ {
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["reason"] == "compiler-message")
        .filter(|v| {
            let level = v["message"]["level"].as_str();
            level.is_some_and(|l| l.starts_with("error"))
        })
        .map(|v| {
            let at = v["manifest_path"].as_str().unwrap_or_default();
            let words = v["message"]["rendered"].as_str().unwrap_or_default();
            (canon(Path::new(at)), words.to_owned())
        })
}

// Each crate that did not compile, by its manifest, with its errors. A link that failed on a killed build's mixed state is none.
pub(in crate::rustc) fn errors(stdout: &str) -> BTreeMap<PathBuf, String> {
    let mut found: BTreeMap<PathBuf, String> = BTreeMap::new();
    for (at, words) in named(stdout).filter(|(_, w)| !w.contains(stale::SIGN)) {
        let had = found.entry(at).or_default();
        // a library's error is met again in its tests' build
        if !had.contains(&words) {
            had.push_str(&words);
        }
    }
    found
}

// A crate of the group once the rest is built: its binary or why it has none, or that it is to be asked alone, with whether its link failed
// on a killed build's mixed state, which that ask is then to heal.
pub(super) type Past = Result<Built, bool>;

// Every crate of a red `group` built that can be, under the slot its first build took: each crate's binary, or why it has none, or that
// cargo does not say. The errors are said on the run's output at once, before any test, so that a run stopped early has told them.
pub(super) fn built(
    world: &World,
    env: &BTreeMap<String, String>,
    group: &[&PathBuf],
    first: &Ran,
) -> Vec<(PathBuf, Past)> {
    (world.at_once)(failing(group.len(), first).trim_end());
    let mut args = own(&WORDS);
    args.extend(own(&["--message-format=json", "--manifest-path"]));
    args.push(group[0].display().to_string());
    for name in group.iter().filter_map(|m| package_name(m)) {
        args.extend(["-p".to_owned(), name]);
    }
    let at = karo_event_log::guards::event_log_hooks::began();
    let held = phase::opened(world, "cover-build", group, at);
    let ran = run_in(Some(&world.root), &world.cargo, &args, env);
    drop(held);
    let red = errors(&ran.stdout);
    // the line names the crates that failed, by which the lane charges the red (`lane_base`'s `attribute.rs`); the group where none is ours
    let mut failed = crates(&world.root, &[]);
    failed.retain(|m| red.contains_key(&canon(m)));
    if failed.is_empty() {
        failed = group.iter().map(|m| (*m).clone()).collect();
    }
    let count = phase::Compiled::of(&ran);
    phase::wrote_compiled(world, "cover-build", &failed, (at, ran.code), &count);
    if !red.is_empty() {
        (world.at_once)(told(world, &red, &first.stderr).trim_end());
    }
    let binaries = test_binaries(&ran.stdout);
    let links = named(&ran.stdout).filter(|(_, w)| w.contains(stale::SIGN));
    let mixed: BTreeSet<PathBuf> = links.map(|(m, _)| m).collect();
    let one = |m: &&PathBuf| {
        let why = || {
            why(world, m, &red).map(|stderr| {
                Err(Ran {
                    code: 1,
                    stdout: String::new(),
                    stderr,
                })
            })
        };
        let exe = binaries.get(&canon(m)).cloned();
        let one = exe.map(Ok).or_else(why);
        ((*m).clone(), one.ok_or_else(|| mixed.contains(&canon(m))))
    };
    group.iter().map(one).collect()
}

// What the run says as the group's first build fails, in cargo's words, before it goes on.
fn failing(count: usize, first: &Ran) -> String {
    format!("rust-checks: the coverage build of {count} crates failed; those not built on the failed one go on:\n{}", first.stderr)
}

// What the run says of the crates `red` once the rest are built, but for the errors `before` told already.
fn told(world: &World, red: &BTreeMap<PathBuf, String>, before: &str) -> String {
    red.iter()
        .map(|(m, words)| {
            let words = if before.contains(words) { "" } else { words };
            let dir = dir_of(world, m);
            format!("rust-checks: the coverage build: {dir} does not compile\n{words}")
        })
        .collect()
}

// A canonical manifest's directory, from the tree's root.
fn dir_of(world: &World, manifest: &Path) -> String {
    let at = canon(&world.root);
    let within = manifest.strip_prefix(&at).unwrap_or(manifest);
    shown(world, &world.root.join(within))
}

// Why the crate `manifest` has no binary: its own errors, or those of the crates it is built on; none where neither has any.
fn why(world: &World, manifest: &Path, red: &BTreeMap<PathBuf, String>) -> Option<String> {
    if let Some(words) = red.get(&canon(manifest)) {
        return Some(words.clone());
    }
    let all = crates(&world.root, &[]);
    let below = depended(&world.root, manifest, &all);
    let below: BTreeSet<PathBuf> = below.into_iter().map(|m| canon(m)).collect();
    let said: String = red
        .iter()
        .filter(|(m, _)| below.contains(*m))
        .map(|(m, words)| {
            let dir = dir_of(world, m);
            format!("not built, since {dir}, which it is built on, does not compile:\n{words}")
        })
        .collect();
    (!said.is_empty()).then_some(said)
}
