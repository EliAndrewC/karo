// PROCESS: `POOL_TREES_KEPT_BUSY.overlap_by_crate`
// THE HELD TREES' PATHS: every piece of work but a lane repair and an unlisted blocking or detection task (both below) is checked
// against EVERY held builder's tree, by the module's overlap rule ([`super::super::overlap`]), and passed over where it overlaps
// one: else builders edit one crate in parallel and break each other's work.
//
// WHOSE PATHS: a task has the paths its box line names ([`named`]) - a path to a package's code, to its marker or to anything in its `src/` or
// `tests/` widened to the package's directory, since what two builders break for each other there is package-wide (a format, a lint, a
// compile break), any other repository path as written up to a glob. What marks a package and what is code, the clone's `build.toml` says
// ([`karo_project::build`]); "crate" below is a package of any language, and one at the tree's top is `.`, which meets itself alone. A held
// tree's paths are its tasks' lines', else the crates its brief named (`make builder-brief CRATE=`, kept on its registry entry,
// `builder_pool::crates_of`). Work whose paths are none (a line naming no path, a tree briefed with no `CRATE=`) overlaps nothing. A task
// not yet briefed has no brief, so its line is all there is.
//
// A LINE'S RUST NAMES: a line often names a crate's code by no repository path - `karo_tree_walk::tree's`, `tree/quoted.rs`,
// `bind.rs`. [`Crates`] reads the clone's packages once, and [`named_in`] widens a module path (`karo_tree_walk::tree`: a crate
// by its directory's or package's name, else its segments as a file, `policy::held` is `policy/held.rs`) and a relative path
// to code (`tree/quoted.rs`, `bind.rs`: every crate holding a file so ending) to the crates they name, or to none where they name
// more than [`MOST`]. A trailing `'s` or `:<line>` is no part of a path. A line's bracketed labels (`[kind: docs/tooling]`) name
// no path ([`unlabeled`]). The shared code stands in several crates, and a line's `shared::<m>` or `karo_shared::<m>` names the
// one that holds `<m>.rs`.
//
// A FOLDER OF CRATES NAMED BARE (`rust/gate`, `rust/guard/shared`) is evidence, where a search ran, and names no path, in a line or in
// a task file's `touches`: read as a path to edit, `git grep over rust/gate` waits behind every tree that works under it. `rust/gate`
// and `rust/guard` are crates as well, so a file of such a crate's own (`rust/gate/src/main.rs`) stands for its `src` alone
// ([`Crates::alone`]), not for the crates beside it.
//
// THE DECISION A TASK'S `rule` NAMES ([`ruled`]) is a path of it too, beside those of its line: a task that serves, changes or adds a rule
// writes that decision's card, history or triggers, so two at once meet there, whatever code each names. Two that only serve it wait too: they
// work on the same code, which neither says, and 61 of 166 such pairs stopped a hand-in, where 2 in 100 of the other pairs did (S3683).
// PROCESS: `POOL_TREES_KEPT_BUSY.overlap_by_decision`
//
// WHAT A HELD TREE HAS CHANGED SO FAR ([`changed`]) counts beside what its task's file says: in 116 of the 118 stopped hand-ins that
// no file foretold, the waiting task said where it works and the other's file named none of it.
//
// A lane repair is never held back: it is the lane's own entry, answered by the task's own builder.
//
// NOR IS A BLOCKING OR DETECTION TASK: its paths are read out of its line's prose, a guess, and a clash
// guessed wrong costs it hours where one guessed right costs a hand-in's merge. A line can name a file as evidence only, such as
// the test that refused something.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::super::facts::git_ok;
use super::super::lasting::{self, Lasting};
use super::super::{overlap, Entry};
use super::unpromoted::file_at;
use super::{dir_of, open_boxes, Source, Tree, Work};
use karo_project::build::{Build, Kind};
use karo_records::features::{lookup, task_view};
use karo_text::builder_pool::crates_of;
use karo_text::measurements;

mod changed;

// The repository's top directories a path in a line starts with, beside those that hold code ([`Crates::at_code`]).
static TOPS: karo_project::Kept<[&str; 12]> = karo_project::Kept::new(|| {
    [
        "rust/",
        "scripts/",
        "tests/",
        "dev/",
        "docs/",
        "specs/",
        karo_text::data_dir::path(""),
        karo_project::text("{folders.made}/"),
        karo_project::text("{folders.facts}/"),
        ".claude/",
        ".tooling/",
        ".settings/",
    ]
});

// Does `word` name a dated measurement, written once and cited from then on? A line that names one names no file to edit. 25 tasks of
// feature 491 citing one census were held back by the one of them in a tree (2026-12-24).
fn cited(word: &str) -> bool {
    // a feature's is named by its number (`F451/measurements/...`)
    let whole = match word.strip_prefix('F') {
        Some(rest) => format!("specs/{}", rest.replacen('/', "-x/", 1)),
        None => word.to_owned(),
    };
    measurements::unit(&whole).is_some()
        || word.starts_with(measurements::OLD.trim_end_matches('/'))
}

// The most crates a Rust name may widen to (a GUESS, a knob): a file name such as `lib.rs` or `tests.rs` stands in dozens of
// crates and says nothing of where the work is, so it names none.
pub const MOST: usize = 3;

// What frees a task held back by a path of its own line where it edits nothing: a line can name a path as evidence alone.
pub const EVIDENCE: &str = ", a path its line names (there as evidence, not a file to edit: rewording the line to name no held path frees it)";

// The same for a decision, which the tasks' `rule` names.
const DECISION: &str = ", a decision both change or serve: it waits till that task is handed in";

// The same for a file the held tree has changed already, and for a page of the decision its `rule` names, which no rewording frees.
const CHANGED: &str = ", which that tree has changed already: it waits till that task is handed in (rewording its line to name no such file frees it)";
const PAGE: &str = ", a page of its rule's decision that that tree has changed already: it waits till that task is handed in";

// Where the decisions stand.
const DECISIONS: &str = "docs/process/";

// Where the shared crates stand, each a directory of it.
const PIECES: &str = "rust/guard/shared/";

// The package at the tree's top, as `karo_project::build` names it.
const TOP: &str = ".";

// THE CLONE'S PACKAGES (the module's doc): each one's directory with the names a line may call it by, and every file of code.
#[derive(Debug)]
pub struct Crates {
    // Each crate's directory (`rust/gate/crates/task`) and its names (`task`, `karo_gate_task`).
    names: Vec<(String, Vec<String>)>,
    // Every file of code, by its repository path.
    files: Vec<String>,
    // The first part of each such path.
    tops: BTreeSet<String>,
    build: Build,
}

// No package and no file, read by what this process's own project calls code.
impl Default for Crates {
    fn default() -> Self {
        Self {
            names: Vec::new(),
            files: Vec::new(),
            tops: BTreeSet::new(),
            build: karo_project::build::here().clone(),
        }
    }
}

impl Crates {
    // The packages and the code of `clone`, read once, as its `build.toml` tells them.
    #[must_use]
    pub fn read(clone: &Path) -> Self {
        let build = karo_project::build::of(clone);
        let mut rels = Vec::new();
        let mut todo: Vec<PathBuf> = vec![clone.to_path_buf()];
        while let Some(dir) = todo.pop() {
            let Ok(read) = std::fs::read_dir(&dir) else {
                continue;
            };
            for path in read.flatten().map(|e| e.path()) {
                let rel = from_top(clone, &path);
                if !path.is_dir() {
                    rels.push(rel);
                } else if walked(&build, clone, &path) {
                    todo.push(path);
                }
            }
        }
        Self::of(build, rels, &|rel| {
            std::fs::read_to_string(clone.join(rel)).ok()
        })
    }

    // [`Crates::read`] of what `staging` holds, where `clone` has one: the clone's own tree may stand at an old commit.
    // PROCESS: TASK_TICK_BRANCH.waits_read_develop
    #[must_use]
    pub fn newest(clone: &Path) -> Self {
        let rev = newest_rev(clone);
        let staged = rev != HEAD;
        let _one_git = karo_os::ref_tips::Reading::joined();
        let rev = &karo_os::ref_tips::pinned(clone, rev);
        let text = |rel: &str| file_at(clone, rev, rel);
        let told = || text(karo_project::build::FILE).and_then(|t| Build::read(&t, clone).ok());
        let told = staged.then(told).flatten();
        let build = told.unwrap_or_else(|| karo_project::build::of(clone));
        // the folders at the top that may hold code, and the files there: git goes into no other, where most of the tree's files stand (S3579)
        let listed = staged.then(|| top(clone, rev)).flatten().and_then(|top| {
            let goes = |(d, is_dir): &(&str, bool)| !is_dir || holds_code(&build, d);
            let tops = rows(&top).filter(goes).map(|(d, _)| d);
            let list = ["ls-tree", "-r", "-z", "--name-only", rev];
            git_ok(clone, &list.into_iter().chain(tops).collect::<Vec<_>>())
        });
        let Some(listed) = listed else {
            return Self::read(clone);
        };
        // each folder's answer, kept: many files share one
        let mut into: HashMap<&str, bool> = HashMap::new();
        let mut rels = Vec::new();
        for path in listed.split('\0').filter(|p| !p.is_empty()) {
            let ends = path.match_indices('/').map(|(at, _)| &path[..at]);
            let mut dirs = ends.map(|d| *into.entry(d).or_insert_with(|| holds_code(&build, d)));
            if dirs.all(|w| w) {
                rels.push(path.to_owned());
            }
        }
        Self::of(build, rels, &text)
    }

    // The packages and the code among the files `rels`, each by its path from the top, `text` giving a package's marker.
    fn of(build: Build, rels: Vec<String>, text: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut out = Self {
            build,
            ..Self::default()
        };
        for rel in rels {
            let (dir, name) = rel.rsplit_once('/').unwrap_or((TOP, &rel));
            if name == out.build.package.marker {
                let marker = text(&rel).filter(|t| out.build.package.marks(t));
                if let Some(marker) = marker {
                    out.names.push((dir.to_owned(), crate_names(dir, &marker)));
                }
            } else if out.build.kind(&rel) == Some(Kind::Code) {
                let top = rel.split('/').next().unwrap_or(&rel).to_owned();
                out.tops.insert(top);
                out.files.push(rel);
            }
        }
        out.names.sort();
        out.files.sort();
        out
    }

    // Whether `word` stands under a top folder that holds code, or is code or a package's marker at the top itself.
    fn at_code(&self, word: &str) -> bool {
        let top = word.split('/').next().unwrap_or(word);
        word == self.build.package.marker || self.tops.contains(top)
    }

    // Whether `at` is a package.
    fn is_package(&self, at: &str) -> bool {
        self.names.iter().any(|(d, _)| d == at)
    }

    // THE PATH THAT `word`, a repository path, STANDS FOR (the module's doc): the package that holds it, or itself.
    fn stands_for(&self, word: &str) -> String {
        let kind = self.build.kind(word);
        let mut above = Path::new(word).ancestors().map(|d| match d.to_str() {
            Some("") | None => TOP,
            Some(dir) => dir,
        });
        let Some(at) = above.find(|d| self.is_package(d)) else {
            // a package not made yet, known by its `src/` or `tests/` alone: under a folder, or at the top beside none
            let one = |p: &&str| p.contains('/') || kind == Some(Kind::Code) && !self.at_code(p);
            let made = before_src(word).filter(|p| one(p) && kind != Some(Kind::Other));
            return made.unwrap_or(word).to_owned();
        };
        let rest = if at == TOP {
            word
        } else {
            word[at.len()..].trim_start_matches('/')
        };
        let in_src = matches!(rest.split('/').next(), Some("src" | "tests"));
        let holds = self.holds_crates(at) || at == TOP && self.names.len() > 1;
        let made = before_src(rest);
        let counts = match kind {
            _ if rest.is_empty() || rest == self.build.package.marker => true,
            _ if no_code(&self.build, word) => false,
            Some(Kind::Code) => true,
            Some(Kind::Other) => in_src || holds && made.is_some(),
            None => in_src || self.at_code(word),
        };
        if !counts {
            return word.to_owned();
        }
        // beside the packages that `at` holds, a folder with no code yet is a new one's, not a part of `at`
        if holds && !rest.is_empty() && !in_src {
            let begun = |p: &str| self.files.iter().any(|f| f.starts_with(p));
            let new = match made {
                Some(p) => Some(&word[..word.len() - rest.len() + p.len()])
                    .filter(|p| !begun(&format!("{p}/src/")) && !begun(&format!("{p}/tests/"))),
                // a folder of packages, or the start of several's names
                None => Some(word).filter(|w| {
                    kind.is_none()
                        && (!begun(w) || self.names.iter().any(|(d, _)| d.starts_with(w)))
                }),
            };
            if let Some(new) = new {
                return new.to_owned();
            }
        }
        at.to_owned()
    }

    // Whether `dir` is a folder of crates: another crate stands somewhere under it, whether or not it is a crate itself.
    fn holds_crates(&self, dir: &str) -> bool {
        self.names.iter().any(|(at, _)| {
            at.strip_prefix(dir)
                .is_some_and(|rest| rest.starts_with('/'))
        })
    }

    // The path that stands for the crate at `at` and no other: its `src` where it holds other crates (`rust/guard`), which its bare
    // directory would name too.
    fn alone(&self, at: String) -> String {
        if self.holds_crates(&at) {
            format!("{at}/src")
        } else {
            at
        }
    }

    // The crates whose files are `<tail>` or end with `/<tail>`, or none past [`MOST`].
    fn holding(&self, tail: &str) -> Vec<String> {
        let end = format!("/{tail}");
        let mut out: Vec<String> = Vec::new();
        for f in self
            .files
            .iter()
            .filter(|f| *f == tail || f.ends_with(&end))
        {
            let c = self.stands_for(f);
            if !out.contains(&c) {
                out.push(c);
            }
            if out.len() > MOST {
                return Vec::new();
            }
        }
        out
    }

    // The shared crates holding the module `first`, or a guard's by the segment `under` it, `guards::<g>`.
    fn pieces(&self, first: &str, under: Option<&&str>) -> Vec<String> {
        let module = match under {
            Some(guard) if first == "guards" => format!("guards/{guard}"),
            _ => first.to_owned(),
        };
        let mut out: Vec<String> = self
            .files
            .iter()
            .filter_map(|f| {
                let (piece, file) = f.strip_prefix(PIECES)?.split_once("/src/")?;
                (file == format!("{module}.rs")).then(|| format!("{PIECES}{piece}"))
            })
            .collect();
        out.dedup();
        out
    }

    // The crates a module path names: a crate by its first segment, else its segments as a file or a module's directory file.
    fn of_module(&self, word: &str) -> Vec<String> {
        let segs: Vec<&str> = word
            .split("::")
            .filter(|s| !s.is_empty() && !matches!(*s, "crate" | "self" | "super" | "Self"))
            .collect();
        let Some((first, rest)) = segs.split_first() else {
            return Vec::new();
        };
        let by_name: Vec<String> = self
            .names
            .iter()
            .filter(|(_, n)| n.iter().any(|n| n == first))
            .map(|(d, _)| d.clone())
            .collect();
        if !by_name.is_empty() && by_name.len() <= MOST {
            return by_name;
        }
        let Some(module) = rest.first() else {
            return Vec::new();
        };
        if matches!(*first, "shared" | "karo_shared") {
            return self.pieces(module, rest.get(1));
        }
        self.holding(&format!("{}.rs", segs.join("/")))
    }
}

// The names a line may call the crate at `at` by: its directory's last part and its package's name, with and without the
// `karo_` and `karo_gate_` prefixes - a shared crate by its package's name alone, its directory's `lane` being a gate crate's too.
fn crate_names(at: &str, text: &str) -> Vec<String> {
    let piece = at.starts_with(PIECES);
    let mut out = Vec::new();
    if !piece {
        out.push(at.rsplit('/').next().unwrap_or(at).to_owned());
    }
    let package = text
        .split("\n[")
        .find(|s| s.starts_with("package]") || s.starts_with("[package]"))
        .unwrap_or_default();
    let name = package.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == "name").then(|| v.trim().trim_matches('"').replace('-', "_"))
    });
    if let Some(name) = name {
        if piece {
            return vec![name];
        }
        for n in [
            name.as_str(),
            name.trim_start_matches("karo_gate_"),
            name.trim_start_matches("karo_"),
        ] {
            if !out.iter().any(|o| o == n) {
                out.push(n.to_owned());
            }
        }
    }
    out
}

// A word with its edge punctuation, a possessive `'s` and a `:<line>` suffix taken off, so `docs/process/container.md's` and
// `tests/gate/test_map_vocabulary.py:44` name their files.
// The one dot that opens a hidden folder's name stays (`.tooling/logs/x.tsv`, `.claude/agents/y.md`).
fn bare(whole: &str) -> &str {
    let edge = |c: char| {
        matches!(
            c,
            '(' | ')' | '`' | '\'' | '"' | ',' | ';' | ':' | '.' | '[' | ']'
        )
    };
    let mut word = whole.trim_matches(edge);
    loop {
        let before = word;
        word = word
            .strip_suffix("'s")
            .or_else(|| word.strip_suffix("\u{2019}s"))
            .unwrap_or(word)
            .trim_matches(edge);
        if let Some((head, line)) = word.rsplit_once(':') {
            if !line.is_empty() && line.bytes().all(|b| b.is_ascii_digit()) {
                word = head.trim_matches(edge);
            }
        }
        if word == before {
            // the edges trimmed off the front, whose last may be that dot
            let front = whole.len() - whole.trim_start_matches(edge).len();
            let hidden = whole[..front].ends_with('.') && !whole[..front].ends_with("..");
            return if hidden && !word.is_empty() {
                &whole[front - 1..front + word.len()]
            } else {
                word
            };
        }
    }
}

// `line` without its bracketed labels, `[<word>: <value>]`: a kind (`docs/tooling`), a procedure's name or the record an estimate
// cites is no file the task edits, and two tasks of one kind would else overlap by it. A label opens at no letter or digit before
// it, its word lowercase letters and hyphens; any other bracket (`[docs/a.md]`) stands, and so does one never closed.
fn unlabeled(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('[') {
        out.push_str(before);
        let label = after.split_once(']').filter(|(inside, _)| {
            !out.ends_with(char::is_alphanumeric)
                && inside.split_once(": ").is_some_and(|(word, _)| {
                    !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
                })
        });
        if let Some((_, past)) = label {
            rest = past;
        } else {
            out.push('[');
            rest = after;
        }
    }
    out + rest
}

// THE PATHS A BOX LINE NAMES (the module's doc), in the line's order, each once - its repository paths alone.
#[must_use]
pub fn named(line: &str) -> Vec<String> {
    named_in(line, &Crates::default())
}

// The page of the procedure `line` is tagged with (`[procedure: close-out]`): the task follows it and does not edit it, so its line
// naming it names no file to edit. Seven close-outs, each line citing its page, ran one at a time by it (2026-12-24).
fn followed(line: &str) -> Option<String> {
    let name = karo_records::procedure::of(line)?.ok()?;
    Some(format!("{}/{name}.md", karo_records::procedure::DIR))
}

// THE PATHS A BOX LINE NAMES with `crates` read (the module's doc): its repository paths, and the crates its Rust names name.
#[must_use]
pub fn named_in(line: &str, crates: &Crates) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let named = each_named(line, crates);
    add(&mut out, named.into_iter().flat_map(|(_, at)| at));
    out
}

// The paths the words of `line` name as a task's file may say it touches them: a repository path that `clone` holds as written, any
// other word by the packages it stands for ([`named_in`]).
#[must_use]
pub fn written_in(line: &str, clone: &Path, crates: &Crates) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (word, at) in each_named(line, crates) {
        let as_is = clone.join(&word).exists();
        add(&mut out, if as_is { vec![word] } else { at });
    }
    out
}

// Each of `paths` that `out` lacks, put at its end.
fn add(out: &mut Vec<String>, paths: impl IntoIterator<Item = String>) {
    for path in paths {
        if !out.contains(&path) {
            out.push(path);
        }
    }
}

// THE DECISIONS THAT THE `rule` OF A BOX LINE NAMES, each by its directory; none for `none: <why>`, whose reason may cite a rule.
#[must_use]
pub fn ruled(line: &str) -> Vec<String> {
    let Some(said) = (line.split_once("[rule: ")).and_then(|(_, rest)| rest.split_once(']')) else {
        return Vec::new();
    };
    let said = said.0.trim_start_matches(['"', '\'']);
    let mut out: Vec<String> = Vec::new();
    // the sentence of a rule that is added may cite others: its own part alone, up to the colon, names what the task writes
    for part in said.split(';') {
        let part = part.trim_start();
        if !["serves ", "changes ", "adds "]
            .iter()
            .any(|w| part.starts_with(w))
        {
            continue;
        }
        let cited = part.split_once(':').map_or(part, |(cited, _)| cited);
        let idents = cited.split([' ', ',']).filter_map(|w| w.split_once('.'));
        add(&mut out, idents.map(|(i, _)| format!("{DECISIONS}{i}")));
    }
    out
}

// Each word of `line` that names a path, without its edges, and the paths it stands for, by the rules of [`named_in`].
fn each_named(line: &str, crates: &Crates) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    // a task that is a file of its own says what it touches, so its prose, which may give a file name as an example, names
    // nothing
    let touches = task_view::touches_of(line).map(|said| said.replace(',', " "));
    let said = touches
        .as_deref()
        .map_or_else(|| unlabeled(line), Into::into);
    let followed = followed(line);
    for word in said.split_whitespace() {
        // the package at the tree's top, as a task's file says it touches it
        if word == TOP && touches.is_some() && crates.is_package(TOP) {
            out.push((TOP.to_owned(), vec![TOP.to_owned()]));
            continue;
        }
        let word = bare(word);
        // a folder's bare name is a word like any other in prose
        let path = word.contains('/') || touches.is_some();
        let word = word.split('*').next().unwrap_or_default();
        let word = word.trim_end_matches('/');
        // a setting by its one name, so two tasks that name it by its two still meet
        let word = &*karo_text::settings_dir::named(word);
        if cited(word) || followed.as_deref() == Some(word) {
            continue;
        }
        let found = if TOPS
            .iter()
            .any(|t| word.len() > t.len() && word.starts_with(t))
            || path && crates.at_code(word)
        {
            let at = crates.stands_for(word);
            // the bare folder of crates is where a search ran, not what the task edits (the module's doc)
            if at == word && crates.holds_crates(word) {
                continue;
            }
            vec![at]
        } else if lookup::in_numbered(word).is_some() {
            // a feature's file by its number, `F498/plan.md`, the form it has wherever the feature stands (498 FR-009)
            vec![word.to_owned()]
        } else if word.contains("::") {
            crates.of_module(word)
        } else if crates.build.kind(word) == Some(Kind::Code) && !word.starts_with('/') {
            match crates.holding(word) {
                // code in a top folder not made yet, as a task's file says it touches it
                none if none.is_empty() && touches.is_some() && word.contains('/') => {
                    vec![crates.stands_for(word)]
                }
                found => found,
            }
        } else {
            Vec::new()
        };
        if !found.is_empty() {
            let at = found.into_iter().map(|p| crates.alone(p)).collect();
            out.push((word.to_owned(), at));
        }
    }
    out
}

// `path` from the top of `clone`, "" for the top itself.
fn from_top(clone: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(clone).unwrap_or(path);
    rel.to_string_lossy().into_owned()
}

// Whether `path` stands in a folder that the project says holds no code (`docs/`).
fn no_code(build: &Build, path: &str) -> bool {
    build.kind(&format!("{path}/")) == Some(Kind::Other)
}

// Whether the walk for packages and code goes into the folder `dir` of `clone`: one that may hold code ([`holds_code`]) and is no link,
// which can lead back up.
pub(super) fn walked(build: &Build, clone: &Path, dir: &Path) -> bool {
    !dir.is_symlink() && holds_code(build, &from_top(clone, dir))
}

// Whether the folder `dir`, a path from the top, may hold code: not a build's `target/`, a hidden one, or one that the project says holds none.
fn holds_code(build: &Build, dir: &str) -> bool {
    let leaf = dir.rsplit('/').next().unwrap_or(dir);
    leaf != "target" && !leaf.starts_with('.') && !no_code(build, dir)
}

// What stands before the first `src` or `tests` folder of `path`, none where it has none or opens with it.
fn before_src(path: &str) -> Option<&str> {
    let mut end = 0;
    for part in path.split('/') {
        if matches!(part, "src" | "tests") {
            return (end > 0).then(|| &path[..end - 1]);
        }
        end += part.len() + 1;
    }
    None
}

// The open box lines of each feature asked, by key, read once.
pub(super) struct Lines<'a> {
    clone: &'a Path,
    reads: &'a super::super::Reads,
    by_key: BTreeMap<String, Vec<(String, String)>>,
    // The clone's crates, read at the first line asked.
    crates: Option<Arc<Crates>>,
}

impl<'a> Lines<'a> {
    pub(super) fn new(clone: &'a Path, reads: &'a super::super::Reads) -> Self {
        Self {
            clone,
            reads,
            by_key: BTreeMap::new(),
            crates: None,
        }
    }

    // What `w` takes, as [`overlap`] reads it: its paths and its decisions.
    pub(super) fn entry(&mut self, w: &Work) -> Entry {
        let (named, rules, _) = self.of(&w.key, &w.tasks);
        as_entry([named, rules].concat())
    }

    // The paths the box lines of `tasks` in the feature keyed `key` name, the decisions their `rule` names, and the words that named the
    // paths, as the lines have them.
    fn of(&mut self, key: &str, tasks: &[String]) -> (Vec<String>, Vec<String>, Vec<String>) {
        let (clone, reads) = (self.clone, self.reads);
        let open = self.by_key.entry(key.to_owned()).or_insert_with(|| {
            dir_of(clone, key)
                .as_deref()
                .map(|d| open_boxes(d, reads))
                .unwrap_or_default()
        });
        let (mut out, mut rules, mut words) = (Vec::new(), Vec::new(), Vec::new());
        for (id, title) in open.iter().filter(|(id, _)| tasks.contains(id)) {
            let crates = self.crates.get_or_insert_with(|| crates(clone));
            let line = format!("- [ ] {id} {title}");
            for (word, at) in each_named(&line, crates) {
                words.push(word);
                add(&mut out, at);
            }
            rules.extend(ruled(&line));
        }
        (out, rules, words)
    }
}

// A held tree's paths: its tasks' lines', else the crates its brief named ([`crates_of`]); and its tasks' decisions.
fn of_tree(lines: &mut Lines<'_>, common: &Path, t: &Tree) -> Vec<String> {
    let (named, rules, _) = lines.of(&t.feature, &t.tasks);
    let named = if named.is_empty() {
        crates_of(common, &t.tree)
    } else {
        named
    };
    [named, rules].concat()
}

// `paths` as an entry, so [`overlap`] reads them.
fn as_entry(paths: Vec<String>) -> Entry {
    Entry {
        paths,
        ..Entry::default()
    }
}

const HEAD: &str = "HEAD";

// The commit whose packages are read: `staging`'s, else the clone's own.
fn newest_rev(clone: &Path) -> &'static str {
    if karo_os::work_base::tiered(clone) {
        *karo_text::names::STAGING
    } else {
        HEAD
    }
}

// What stands at the top of `rev`, as `git ls-tree` lists it: asked in the same words by both its readers, so that one program answers both.
fn top(clone: &Path, rev: &str) -> Option<String> {
    git_ok(clone, &["ls-tree", rev])
}

// The name of each row of [`top`], and whether it is a folder.
fn rows(top: &str) -> impl Iterator<Item = (&str, bool)> {
    let rows = top.lines().filter_map(|l| l.split_once('\t'));
    rows.map(|(head, name)| (name, head.contains(" tree ")))
}

// [`Crates::newest`] of `clone`, kept in the lane's runner while [`newest_rev`] stands: a package or a file of code new to it comes with a
// commit, and the walk goes through every folder.
pub(super) fn crates(clone: &Path) -> Arc<Crates> {
    static CRATES: Lasting<Arc<Crates>> = Lasting::new();
    static TOPS: lasting::Stamped<Option<String>> = lasting::Stamped::new();
    // what stands at the top but the folders that hold no code, each by its object's id: a hand-in that files a task moves none (S3558)
    // PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
    let tip = || karo_os::ref_tips::id(clone, newest_rev(clone));
    let tops = || {
        let build = karo_project::build::of(clone);
        let all = top(clone, &tip()?)?;
        let of = |l: &&str| l.split_once('\t').is_some_and(|(_, d)| !no_code(&build, d));
        Some(all.lines().filter(of).map(|l| format!("{l}\n")).collect())
    };
    let print = || (*TOPS.get(clone, tip, tops)).clone();
    CRATES.get((clone, lasting::held()), print, || {
        Arc::new(Crates::newest(clone))
    })
}

// Whether [`unclash`] asks the paths of `w`: of no lane repair's, and of no `[blocking]` or detection work.
pub(super) fn asked(w: &Work) -> bool {
    matches!(w.source, Source::Unlisted(_)) && !w.blocking && !w.detection
}

// THE WORK NO HELD TREE OVERLAPS: `work` less each piece that overlaps a held builder's tree of `held` (the module's doc says
// which pieces are asked), `clone` the clone whose features' lines are read, through the ranking's
// `reads`.
pub fn unclash(
    work: &mut Vec<Work>,
    clone: &Path,
    reads: &super::super::Reads,
    held: &[Tree],
    passed: &mut Vec<super::Passed>,
) {
    let mut lines = Lines::new(clone, reads);
    let common = super::super::common_of(clone);
    let trees: Vec<(&Tree, Entry)> = held
        .iter()
        .filter(|t| !t.free() && !t.reserved())
        .map(|t| {
            let e = as_entry(of_tree(&mut lines, &common, t));
            (t, e)
        })
        .collect();
    if trees.is_empty() {
        return;
    }
    let mut edits = changed::Edits::of(clone);
    work.retain(|w| {
        if !asked(w) {
            return true;
        }
        let (named, rules, words) = lines.of(&w.key, &w.tasks);
        let files = changed::files(&words, &rules);
        let mine = as_entry([named, rules.clone()].concat());
        // a tree held for this very work is no clash: its own task is never offered beside it anyway
        let other = |t: &&(&Tree, Entry)| {
            !(t.0.feature == w.key && t.0.tasks.iter().any(|x| w.tasks.contains(x)))
        };
        // the tree it overlaps is named, so a pool with no pick says why
        let said = (trees.iter().filter(other))
            .find_map(|(t, e)| overlap(&mine, e).map(|at| (t, at, None)))
            .or_else(|| {
                let mut met = |t: &Tree| files.iter().find(|f| edits.holds(t, f)).cloned();
                let of = |at: &str| rules.iter().any(|r| Path::new(at).starts_with(r));
                let said = |at: String| (if of(&at) { PAGE } else { CHANGED }, at);
                (trees.iter().filter(other))
                    .find_map(|(t, _)| met(t).map(said).map(|(why, at)| (t, at, Some(why))))
            });
        let Some((t, at, done)) = said else {
            return true;
        };
        // a path named as evidence holds the task back too, so the way to free it is said
        let decision = at.strip_prefix(DECISIONS);
        let freed = done.unwrap_or(if decision.is_some_and(|d| !d.contains('/')) {
            DECISION
        } else {
            EVIDENCE
        });
        let why = format!(
            "overlaps {} {}'s held tree at {at}{freed}",
            t.feature,
            t.tasks.join(",")
        );
        for task in &w.tasks {
            passed.push(super::Passed {
                name: format!("{} {task}", w.key),
                why: why.clone(),
            });
        }
        false
    });
}
