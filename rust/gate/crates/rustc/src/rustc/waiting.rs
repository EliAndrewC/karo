// THE CRATES THAT WAIT ON A BROKEN LIBRARY. Where a library does not compile, every crate built on it fails by that one error, and a
// run that built each of them again said it once a crate, for minutes (S3275). So a run keeps the libraries cargo says did not compile,
// and a crate built on one is not built: it is red, and told as waiting on that crate, whose own error stands under its own name or
// was told as the build failed. Only a LIBRARY counts: a crate whose own tests do not compile breaks no crate above it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use karo_gate_rustc_base::{built::built_from, crates};

use super::cover::package_name;
use super::{shown, Ran, World};

// How a waiting crate's words open.
const OPENS: &str = "not built: it waits on ";

// The names of the packages whose library did not compile in this run.
#[derive(Default)]
pub(super) struct Broken(Mutex<BTreeSet<String>>);

impl Broken {
    // Keeps each library that cargo's `words` say did not compile.
    pub(super) fn noted(&self, words: &str) {
        let named = words
            .lines()
            .filter_map(|l| l.strip_prefix("error: could not compile `"))
            .filter_map(|l| l.split_once("` (lib) "))
            .map(|(name, _)| name.to_owned());
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .extend(named);
    }

    // The red of the crate `manifest` where it is built on a broken library, which no build of its own could better.
    // PROCESS: COMPILER_PLACES_SHARED.builds_joined_by_family
    pub(super) fn waits(&self, world: &World, manifest: &Path) -> Option<Ran> {
        let broken = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if broken.is_empty() {
            return None;
        }
        let on: Vec<String> = below(world, manifest)
            .iter()
            .filter(|m| package_name(m).is_some_and(|n| broken.contains(&n)))
            .map(|m| shown(world, m))
            .collect();
        (!on.is_empty()).then(|| Ran {
            code: 1,
            stdout: String::new(),
            stderr: format!("{OPENS}{}, which does not compile\n", on.join(", ")),
        })
    }
}

// Whether a red's words are a waiting crate's.
pub(super) fn waiting(words: &str) -> bool {
    words.starts_with(OPENS)
}

// The crates the build of `manifest`'s tests compiles before it: those it names by path, its dev-dependencies' with them, and those they
// name, theirs left out, which cargo does not build for it.
fn below(world: &World, manifest: &Path) -> BTreeSet<PathBuf> {
    let all = crates(&world.root, &[]);
    let mut found = BTreeSet::new();
    let mut todo = built_from(&world.root, manifest, &all, true);
    while let Some(at) = todo.pop() {
        if at != manifest && found.insert(at.clone()) {
            todo.extend(built_from(&world.root, &at, &all, false));
        }
    }
    found
}

// `left` with each crate after those of `left` it is built on, so that a library that does not compile is met before what waits on it.
// No other order changes.
pub(super) fn after_those_below<T>(
    world: &World,
    left: Vec<T>,
    of: impl Fn(&T) -> &Path,
) -> Vec<T> {
    let under: Vec<_> = left.iter().map(|one| below(world, of(one))).collect();
    let mut order = Vec::new();
    let mut met = vec![false; left.len()];
    let mut todo: Vec<(usize, bool)> = (0..left.len()).rev().map(|i| (i, false)).collect();
    while let Some((i, placed)) = todo.pop() {
        if placed {
            order.push(i);
        } else if !std::mem::replace(&mut met[i], true) {
            todo.push((i, true));
            let firsts = (0..left.len())
                .rev()
                .filter(|j| under[i].contains(of(&left[*j])));
            todo.extend(firsts.map(|j| (j, false)));
        }
    }
    let mut left: Vec<Option<T>> = left.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| left[i].take()).collect()
}
