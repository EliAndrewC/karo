// THE CRATES THAT WAIT ON A BROKEN LIBRARY. Where a library does not compile, every crate built on it fails by that one error, and a
// run that built each of them again said it once a crate, for minutes (S3275). So a run keeps the libraries cargo says did not compile,
// and a crate built on one is not built: it is red, and told as waiting on that crate, whose own error stands under its own name or
// was told as the build failed. Only a LIBRARY counts: a crate whose own tests do not compile breaks no crate above it.
//
// A LINT'S RED IS NO BROKEN LIBRARY BY ITSELF (S3693): cargo says `could not compile` of a library that clippy only denied a lint in, and
// each crate above it still compiles and owes its own lint ([`Broken::noted_lint`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use karo_gate_rustc_base::{built::built_from, crates};

use super::cover::package_name;
use super::{shown, Ran, World};

// How cargo's line on a target that did not compile opens.
const COULD_NOT: &str = "error: could not compile `";

// What stands before and after a broken library's name at the end of the words of a lint that showed it. A kept red lint says it again to
// the next run, whose crates above the library then wait as this run's do.
const MARK: &str = "rust-checks: no crate built on `";
const ENDS: &str = "` is linted: its library does not compile";

// How a waiting crate's words open.
const OPENS: &str = "not built: it waits on ";

// The names of the packages whose library did not compile in this run, and of those whose library's error a lint's words have told.
#[derive(Default)]
pub(super) struct Broken(Mutex<BTreeSet<String>>, Mutex<BTreeSet<String>>);

// The libraries that cargo's `words` say did not compile.
fn libraries(words: &str) -> BTreeSet<String> {
    words
        .lines()
        .filter_map(|l| l.strip_prefix(COULD_NOT))
        .filter_map(|l| l.split_once("` (lib) "))
        .map(|(name, _)| name.to_owned())
        .collect()
}

// Whether every error that `words` name is the compiler's own, with its code, and there is one: clippy's lints and the denied ones of
// the compiler carry none.
fn compiler_s_alone(words: &str) -> bool {
    let mut errors = words
        .lines()
        .filter(|l| l.starts_with("error") && !l.starts_with(COULD_NOT))
        .peekable();
    errors.peek().is_some() && errors.all(|l| l.starts_with("error[E"))
}

// The libraries that a lint's `words` mark as broken.
fn marked(words: &str) -> impl Iterator<Item = String> + '_ {
    let lines = words.lines();
    lines.filter_map(|l| Some(l.strip_prefix(MARK)?.strip_suffix(ENDS)?.to_owned()))
}

// Those of them that are not the crate `manifest`'s own.
pub(super) fn others(manifest: &Path, words: &str) -> BTreeSet<String> {
    let own = package_name(manifest);
    marked(words).filter(|n| Some(n) != own.as_ref()).collect()
}

impl Broken {
    // Keeps each library that cargo's `words` say did not compile.
    pub(super) fn noted(&self, words: &str) {
        self.keep(libraries(words));
    }

    fn keep(&self, named: BTreeSet<String>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(named);
    }

    // Keeps each library that the FIRST pass of the lint of the crate `manifest`, which ended as `ran`, shows broken; gives the lines that
    // say so ([`MARK`]), for the end of the crate's words, and whether one is another crate's, which stops this crate's further passes
    // too. Another's is compiled and never linted (`lint.rs`'s `STRICT`), so its red is a broken build. The crate's own counts only where
    // the compiler's coded errors are all there is; else (a lint, or an error of the parser's, which has no code) the first crate above it
    // that is linted shows it. A later pass has other features on, under which alone a library may be broken, so it is not read.
    pub(super) fn noted_lint(&self, manifest: &Path, ran: &Ran) -> (String, bool) {
        let Some(own) = package_name(manifest).filter(|_| ran.code != 0) else {
            return (String::new(), false);
        };
        let mut named = libraries(&ran.stderr);
        let mine = named.remove(&own);
        let others = !named.is_empty();
        if mine {
            self.say([own.clone()]);
            if compiler_s_alone(&ran.stderr) {
                named.insert(own);
            }
        }
        let marks = named.iter().map(|n| format!("{MARK}{n}{ENDS}\n"));
        let marks = marks.collect::<Vec<_>>().concat();
        self.keep(named);
        (marks, others)
    }

    // No longer holds the library of the crate `manifest` broken: a lint fix is about to ask it again, or has put its files back.
    pub(super) fn forget(&self, manifest: &Path) {
        if let Some(own) = package_name(manifest) {
            self.0
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&own);
        }
    }

    // Keeps what the kept red lint of the crate `manifest` says of broken libraries, its own among those told.
    pub(super) fn noted_kept(&self, manifest: &Path, words: &str) {
        self.keep(marked(words).collect());
        let own = package_name(manifest).filter(|n| libraries(words).contains(n));
        self.say(own);
    }

    fn say(&self, named: impl IntoIterator<Item = String>) {
        let mut said = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        said.extend(named);
    }

    // What the crate `manifest`, its lint ended as `ran`, is told in its place: that it waits, where all that stopped it is another
    // crate's library whose error this run has told already. Else its words stand, and the libraries they name are told by them.
    pub(super) fn repeated(&self, world: &World, manifest: &Path, ran: &Ran) -> Option<Ran> {
        let others = others(manifest, &ran.stderr);
        let told = {
            let said = self.1.lock().unwrap_or_else(PoisonError::into_inner);
            !others.is_empty() && others.is_subset(&said)
        };
        if told {
            return self.waits(world, manifest);
        }
        self.say(others);
        None
    }

    // The red of the crate `manifest` where it is built on a broken library, which no build of its own could better.
    // PROCESS: COMPILER_PLACES_SHARED.builds_joined_by_family
    pub(super) fn waits(&self, world: &World, manifest: &Path) -> Option<Ran> {
        let broken = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if broken.is_empty() {
            return None;
        }
        let on: Vec<String> = Graph::of(world)
            .below(manifest)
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

// Which crates each crate names by path: the tree's crates, and what a manifest was found to name, its dev-dependencies left out, so that
// a question asked of every crate of a run reads each manifest once for that.
struct Graph<'a> {
    world: &'a World,
    all: Vec<PathBuf>,
    named: BTreeMap<PathBuf, Vec<PathBuf>>,
}

impl<'a> Graph<'a> {
    fn of(world: &'a World) -> Self {
        Self {
            world,
            all: crates(&world.root, &[]),
            named: BTreeMap::new(),
        }
    }

    // The crates the build of `manifest`'s tests compiles before it: those it names by path, its dev-dependencies' with them, and those
    // they name, theirs left out, which cargo does not build for it.
    fn below(&mut self, manifest: &Path) -> BTreeSet<PathBuf> {
        let (root, all) = (&self.world.root, &self.all);
        let mut found = BTreeSet::new();
        let mut todo = built_from(root, manifest, all, true);
        while let Some(at) = todo.pop() {
            if at != manifest && !found.contains(&at) {
                let named = self.named.entry(at.clone());
                let named = named.or_insert_with_key(|m| built_from(root, m, all, false));
                todo.extend(named.iter().cloned());
                found.insert(at);
            }
        }
        found
    }
}

// `left` with each crate after those of `left` it is built on, so that a library that does not compile is met before what waits on it.
// No other order changes.
pub(super) fn after_those_below<T>(
    world: &World,
    left: Vec<T>,
    of: impl Fn(&T) -> &Path,
) -> Vec<T> {
    if left.len() < 2 {
        return left;
    }
    let mut graph = Graph::of(world);
    let under: Vec<_> = left.iter().map(|one| graph.below(of(one))).collect();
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
