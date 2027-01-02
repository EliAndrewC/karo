// AN UNUSED IMPORT GOES ONLY WHERE EVERY BUILD SETUP THAT COMPILES ITS FILE SAYS SO (534 D1). Clippy judges one setup at a time, so
// its `--fix` over the library takes out an import that the library's tests still use, and the crate's build breaks. So the fix passes
// leave unused imports alone (`fix.rs`, `HELD_BACK`), and where the strict lint after them is red the call asks the lint's own passes,
// changing nothing, what each says, and takes out what all of them name.
//
// HOW EVERY SETUP IS KNOWN: cargo names no setup in a diagnostic (a library and its test build read alike), so they are counted. Each
// compiled unit of the crate is a `compiler-artifact` message, and the dep-info beside its artifact lists the files it read. An import
// goes where it is named unused as many times as its file was compiled, over all the passes. Whatever is not known counts against
// taking it out: a unit whose dep-info cannot be read leaves every import, and an import written by a macro is never counted. A file that
// another crate compiles too, by a `#[path]`, is left ([`elsewhere`]): this crate's passes do not say what the other uses.
//
// WHAT THAT LEAVES, beside such a file: an import under a `#[cfg(test)]` in a file the library compiles too, since the library never says it is unused,
// and one of several in a `use` where no one setup's own suggestion takes out just the ones agreed. The strict lint names them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::unwired::strayed;
use super::super::{crates, Ran, Told, World};
use super::undo::{sources, Files};

// What a gathering pass tells clippy: a crate that denies its lints would stop at the first setup with one.
const TOLD: [&str; 3] = ["--cap-lints", "warn", "--no-deps"];
// Cargo's messages with every diagnostic in them, each setup's own (`phase::JSON` has cargo render them, a repeat dropped).
const JSON: &str = "--message-format=json";

// One imported name: its file and where it stands there, in bytes.
type Name = (PathBuf, usize, usize);

// One setup's suggestion: the names it takes out and the stretches of the file that go with them.
struct Fix {
    names: Vec<Name>,
    cuts: Vec<(usize, usize)>,
}

// What the passes said between them.
#[derive(Default)]
struct Said {
    // how many times each file of the crate was compiled
    compiled: BTreeMap<PathBuf, usize>,
    // how many times each name was called unused
    unused: BTreeMap<Name, usize>,
    fixes: Vec<Fix>,
}

// The stretches of each file of `manifest`'s crate that take out the imports every setup calls unused; none where a pass fails.
pub(super) fn unused(world: &World, manifest: &Path) -> BTreeMap<PathBuf, Vec<(usize, usize)>> {
    let at = manifest.parent().unwrap_or(&world.root);
    let mut said = Said::default();
    for words in super::passes(manifest) {
        let ran = Told::wide().lane_with(world, &[words, &[JSON]].concat(), manifest, &TOLD);
        if ran.code != 0 || said.hear(at, &ran).is_none() {
            return BTreeMap::new();
        }
    }
    let mut out = said.agreed();
    if !out.is_empty() {
        let theirs = elsewhere(world, manifest);
        out.retain(|file, _| !theirs.contains(file));
    }
    out
}

// The files that a `#[path]` of any crate but `manifest`'s leads to.
fn elsewhere(world: &World, manifest: &Path) -> BTreeSet<PathBuf> {
    let others = crates(&world.root, &[]);
    others
        .iter()
        .filter(|m| *m != manifest)
        .filter_map(|m| m.parent())
        .flat_map(sources)
        .flat_map(|(file, text)| strayed(&file, &String::from_utf8_lossy(&text), ""))
        .map(|(file, _)| file)
        .collect()
}

impl Said {
    // One pass's messages, over the crate at `at`; nothing where a unit's files cannot be read.
    fn hear(&mut self, at: &Path, ran: &Ran) -> Option<()> {
        for v in ran
            .stdout
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            if v["reason"] == "compiler-artifact" {
                for file in read(at, &v)? {
                    *self.compiled.entry(file).or_default() += 1;
                }
            } else if v["message"]["code"]["code"] == "unused_imports" {
                let said = fix(at, &v["message"]);
                for name in said.iter().flat_map(|f| &f.names) {
                    *self.unused.entry(name.clone()).or_default() += 1;
                }
                self.fixes.extend(said);
            }
        }
        Some(())
    }

    // The cuts of the suggestions whose every name each setup calls unused, the fullest first and none over another.
    fn agreed(mut self) -> BTreeMap<PathBuf, Vec<(usize, usize)>> {
        let mut out: BTreeMap<PathBuf, Vec<(usize, usize)>> = BTreeMap::new();
        self.fixes.sort_by_key(|f| std::cmp::Reverse(f.names.len()));
        for fix in self.fixes {
            let every = |n: &Name| self.unused.get(n) == self.compiled.get(&n.0);
            if !fix.names.iter().all(every) {
                continue;
            }
            let taken = out.entry(fix.names[0].0.clone()).or_default();
            let over = |c: &(usize, usize)| taken.iter().any(|t| c.0 < t.1 && t.0 < c.1);
            if !fix.cuts.iter().any(over) {
                taken.extend(fix.cuts);
            }
        }
        out
    }
}

// The files of the crate at `at` that the unit of the message `v` read, by the dep-info beside its `lib<unit>.rmeta`: a line `<file>:`
// for each. None of them where the message names no such artifact, a build script's; nothing where the dep-info cannot be read.
fn read(at: &Path, v: &Value) -> Option<Vec<PathBuf>> {
    let mut names = v["filenames"].as_array().into_iter().flatten();
    let Some(made) = names.find_map(|n| n.as_str()?.strip_suffix(".rmeta")) else {
        return Some(Vec::new());
    };
    let made = Path::new(made);
    let unit = made.file_name()?.to_str()?.strip_prefix("lib")?;
    let told = std::fs::read_to_string(made.with_file_name(format!("{unit}.d"))).ok()?;
    let files = told.lines().filter_map(|l| l.strip_suffix(':'));
    Some(
        files
            .filter_map(|f| super::rewrite::file(at, &f.replace("\\ ", " ")))
            .collect(),
    )
}

// The suggestion of one unused import's diagnostic; nothing where a macro wrote the import, or where it lies outside the crate at `at`.
fn fix(at: &Path, message: &Value) -> Option<Fix> {
    let spans = |v: &Value| v["spans"].as_array().cloned().unwrap_or_default();
    let place = |s: &Value| {
        let end = |k: &str| usize::try_from(s[k].as_u64()?).ok();
        Some((end("byte_start")?, end("byte_end")?))
    };
    let names = spans(message).into_iter().map(|s| {
        let written = s["expansion"].is_null();
        let file = super::rewrite::file(at, s["file_name"].as_str()?).filter(|_| written)?;
        place(&s).map(|(from, to)| (file, from, to))
    });
    let names: Vec<Name> = names.collect::<Option<_>>()?;
    let children = message["children"].as_array().cloned().unwrap_or_default();
    let cuts = children.iter().flat_map(spans).map(|s| place(&s));
    let cuts: Vec<(usize, usize)> = cuts.collect::<Option<_>>()?;
    (!names.is_empty() && !cuts.is_empty()).then_some(Fix { names, cuts })
}

// Takes the `cuts` out of their files and returns how many files changed. A file that no longer holds what it did in `found`, before
// the passes, was edited since, so its places are another text's and it is left.
pub(super) fn cut(found: &Files, cuts: BTreeMap<PathBuf, Vec<(usize, usize)>>) -> usize {
    let mut count = 0;
    for (path, mut each) in cuts {
        let Some(mut text) = std::fs::read(&path)
            .ok()
            .filter(|t| found.get(&path) == Some(t))
        else {
            continue;
        };
        // from the file's end, so that an earlier place still holds
        each.sort_unstable();
        for (from, to) in each.into_iter().rev() {
            text.drain(from..to);
        }
        count += usize::from(std::fs::write(&path, text).is_ok());
    }
    count
}

#[cfg(test)]
mod tests;
