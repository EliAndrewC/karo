// `make split-names`: the project's names taken out of the tools' Rust code in the tree INTO=, a call of the settings' reader put in the place
// of each (F532.T48, the plan's D17). It is written for the batches of that overhaul and goes with the last of them. Which names, and what
// stands for each, is `renames.toml`'s to say ([`list`]); what a string stands in is read by [`code`], and [`change`] makes the changes, in
// the constants a string is part of and at their uses too. Tests, examples and comments stay: a test is given the names it was written with
// (`rust/names-in-tests.toml`).
//
// What it cannot do is counted after the change by the reader that `make split-count` has, so nothing is left out: each line, and why. What
// that count excepts, a name of the code's own or a message, is none of these.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_tree::checks::git_z;

use crate::sides::{Lists, Side, DIR};
use crate::source::Source;
use crate::ties::modules::Modules;
use crate::ties::place::{self, Place, Places};
use crate::ties::words::{self, Words};
use crate::ties::{Kind, Reader, Tie};

pub mod change;
pub mod code;
pub mod list;

use change::{made, Change, Files, Planner};
use code::Code;
use list::List;

const USAGE: &str =
    "usage: make split-names INTO=<a clean tree> [PACKAGES=\"<folder> ...\"] [EACH=1]\n";
const READER: &str = "rust/guard/shared/project";

// `<tree> [each] [<package's folder> ...]`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let mut words = args.iter().map(String::as_str).filter(|w| !w.is_empty());
    let Some(tree) = words.next() else {
        return Reply {
            stdout: String::new(),
            stderr: USAGE.to_owned(),
            code: 2,
        };
    };
    let (each, packages): (Vec<&str>, Vec<&str>) = words.partition(|w| *w == "each");
    let root = Path::new(tree);
    let said = clean(root).and_then(|files| taken(root, &files, &packages, !each.is_empty()));
    let (stdout, stderr, code) = match said {
        Ok(said) => (said, String::new(), 0),
        Err(why) => (String::new(), format!("split-names: {why}\n"), 1),
    };
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The files that git tracks in `root`, where all its changes are committed: git can then always undo what is done here.
fn clean(root: &Path) -> Result<Vec<String>, String> {
    let changed = git_z(root, &["status", "--porcelain", "-z"]);
    let files = git_z(root, &["ls-files", "-z"]).filter(|_| changed.is_some_and(|c| c.is_empty()));
    files.ok_or_else(|| {
        let root = root.display();
        format!("{root}: no git tree, or one with changes not committed")
    })
}

// A name left as it is.
struct Kept {
    file: String,
    tie: Tie,
    why: String,
}

// Changes the tree and says what was done, by package.
fn taken(root: &Path, files: &[String], packages: &[&str], each: bool) -> Result<String, String> {
    let lists = Lists::read(root)?;
    let source = Source(root.to_owned());
    let read = |file: &str| {
        let at = format!("{DIR}/{file}");
        let text = source.text(&at);
        text.ok_or_else(|| format!("{at} could not be read"))
    };
    let list = List::of(&read(list::FILE)?, &Words::of(&read(words::FILE)?)?)?;
    let homes = files.iter().filter_map(|f| f.strip_suffix("/Cargo.toml"));
    let homes: Vec<&str> = homes.collect();
    if let Some(none) = packages.iter().find(|p| !homes.contains(p)) {
        return Err(format!("{none} is no package's folder"));
    }
    let home = |file: &str| {
        let above = homes.iter().filter(|h| Path::new(file).starts_with(h));
        above.max_by_key(|h| h.len()).copied().unwrap_or("none")
    };
    let rust = files.iter().map(String::as_str);
    let rust: Vec<&str> = rust.filter(|f| f.ends_with(".rs")).collect();
    let texts = source.texts(&rust);
    let read = rust.iter().copied().zip(texts.iter().map(String::as_str));
    let tests = place::of_tests(&read.collect());
    let codes = rust.iter().zip(&texts);
    let codes: Files = codes.map(|(f, t)| (*f, Code::of(t))).collect();
    let ours = |file: &str| {
        let asked = packages.is_empty() || packages.contains(&home(file));
        asked && lists.side(file) == Some(Side::Factory)
    };
    let runs = |file: &str| {
        let place = Places::of(file, "").next("").at(0);
        place == Place::Code && !tests.contains(file) && home(file) != READER
    };
    let mut wanted = rust.clone();
    wanted.retain(|f| ours(f) && runs(f));
    let mut modules = Modules::of(source.clone(), files);
    let changes = Planner::of(&codes, &mut modules).changes(&wanted, &list);

    let mut asking: BTreeSet<&str> = BTreeSet::new();
    let mut changed: BTreeSet<&str> = BTreeSet::new();
    let mut told: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (file, change) in changes.iter().filter(|(_, c)| !c.edits.is_empty()) {
        let own = &codes[file];
        put(root, file, &made(own.text, &change.edits))?;
        let lines: BTreeSet<usize> = change.edits.iter().map(|e| own.line(e.0)).collect();
        told.entry(home(file)).or_default().0 += lines.len();
        changed.insert(file);
        asking.extend(change.asks.then(|| home(file)));
    }
    for package in asking {
        depend(root, &source, package)?;
    }

    let mut reader = Reader::of(&source, files, &lists)?;
    let mut left = Vec::new();
    for file in files.iter().filter(|f| ours(f)) {
        let found = found(&mut reader, &source, file, changes.get(file.as_str()));
        told.entry(home(file)).or_default().1 += found.len();
        left.extend(found);
    }
    Ok(report(&told, &changed, &left) + &whys(&left, each))
}

// The counts by package, and of all.
fn report(
    told: &BTreeMap<&str, (usize, usize)>,
    changed: &BTreeSet<&str>,
    left: &[Kept],
) -> String {
    let mut out = "changed   left  package\n".to_owned();
    for (package, (changed, left)) in told.iter().filter(|(_, t)| **t != (0, 0)) {
        let _ = writeln!(out, "{changed:>7} {left:>6}  {package}");
    }
    let holding: BTreeSet<&str> = left.iter().map(|k| k.file.as_str()).collect();
    let _ = writeln!(
        out,
        "{:>7} {:>6}  all: {} files changed, {} with a name left, {} of them both",
        told.values().map(|t| t.0).sum::<usize>(),
        left.len(),
        changed.len(),
        holding.len(),
        changed.intersection(&holding).count()
    );
    out
}

// The names left, by why, with one example of each or all.
fn whys(left: &[Kept], each: bool) -> String {
    let mut by: BTreeMap<&str, Vec<&Kept>> = BTreeMap::new();
    for kept in left {
        // where a constant is used is told with each, and makes no reason of its own
        let why = kept.why.split(" at rust/").next().unwrap_or_default();
        by.entry(why).or_default().push(kept);
    }
    let mut out = String::new();
    for (why, all) in by {
        let _ = writeln!(out, "{:>7}  {why}", all.len());
        for Kept { file, tie, why } in all.iter().take(if each { usize::MAX } else { 1 }) {
            let _ = writeln!(out, "         {file}:{}: {} ({why})", tie.line, tie.name);
        }
    }
    out
}

fn put(root: &Path, file: &str, text: &str) -> Result<(), String> {
    std::fs::write(root.join(file), text).map_err(|e| format!("{file}: {e}"))
}

// Has `package` build on the settings' reader, where it does not yet.
fn depend(root: &Path, source: &Source, package: &str) -> Result<(), String> {
    let file = format!("{package}/Cargo.toml");
    let text = source.text(&file).unwrap_or_default();
    let mut tables = text.split("\n[");
    let own = tables.find(|t| t.starts_with("dependencies]"));
    if own.is_some_and(|t| t.contains("\nkaro_project ")) {
        return Ok(());
    }
    let both = package.split('/').zip(READER.split('/'));
    let shared = both.take_while(|(a, b)| a == b).count();
    let up = "../".repeat(package.split('/').count() - shared);
    let down: Vec<&str> = READER.split('/').skip(shared).collect();
    let line = format!("karo_project = {{ path = \"{up}{}\" }}\n", down.join("/"));
    let head = "\n[dependencies]\n";
    let new = match text.split_once(head) {
        Some((before, after)) => format!("{before}{head}{line}{after}"),
        None => format!("{text}{head}{line}"),
    };
    put(root, &file, &new)
}

// The names that `file` still holds in its code, each with why.
fn found(reader: &mut Reader, source: &Source, file: &str, change: Option<&Change>) -> Vec<Kept> {
    // a lock file repeats the packages' names, which the renaming changes
    let text = source.text(file).filter(|_| file != "rust/Cargo.lock");
    let text = text.unwrap_or_default();
    let mut ties = reader.ties(file, &text);
    ties.retain(|t| {
        // an id written out in a message or a list is a record of the tools' own, and looks nothing up
        let id = t.name.starts_with("task id ");
        let kind = matches!(t.kind, Kind::Paths | Kind::Words | Kind::OneProject);
        t.place == Place::Code && kind && !id
    });
    let why = |tie: &Tie| {
        if file.ends_with(".rs") {
            return why(change, tie);
        }
        kind_of(file).to_owned()
    };
    ties.into_iter()
        .map(|tie| Kept {
            file: file.to_owned(),
            why: why(&tie),
            tie,
        })
        .collect()
}

fn kind_of(file: &str) -> &'static str {
    let name = file.rsplit('/').next().unwrap_or(file);
    match name.rsplit_once('.').map_or(name, |(_, end)| end) {
        "mk" | "Makefile" => "in a make file, which has no reader of the settings yet",
        "js" => "in a workflow, which can read no file",
        "toml" | "json" | "jsonl" | "txt" => "in a file of data",
        _ => "in a shell script, which has no reader of the settings yet",
    }
}

// Why the tie stands in the changed code, as far as the change itself says.
fn why(change: Option<&Change>, tie: &Tie) -> String {
    if tie.name.starts_with("id pattern ") {
        return "a lookup that reads a task's id, which needs the project told to it".to_owned();
    }
    let mut known = change.iter().flat_map(|c| &c.left);
    if let Some(left) = known.find(|l| l.line == tie.line) {
        return left.why.clone();
    }
    "no row of renames.toml names it".to_owned()
}

#[cfg(test)]
mod tests;
