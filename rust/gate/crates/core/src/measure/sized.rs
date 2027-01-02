// A CHANGE'S SIZE: its lines added and deleted and the files it changed, each told as tests, prose or neither, and its crates. The hand-in
// (`karo_gate_task_brief`) writes it on its `done` line in the pool's log, and `make task-time` prints it beside a task's minutes, both by
// this one rule. The figures are raw: no ratio, and never a target, since a figure that is aimed at stops measuring anything.
//
// A file is TEST under a `tests/` directory, in a `tests.rs` or a `*_tests.rs` sibling module; PROSE under `specs/` or in any `.md`; else
// NON-TEST. A `#[cfg(test)] mod x { ... }` block inside a source file is not split out: few files hold one, its lines are counted
// non-test, and the files of a change that hold one are counted, so the reader knows.
//
// PROCESS: GATE_TIME_ATTRIBUTED.size_beside_time

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

// How long before its stretch a report looks for the commits of a task it tells: one handed in before the stretch and repaired in it would else be told by
// the repair's lines alone. Every report of sizes takes this one, so that two never differ in a task's. Of 6,722 tasks no two code commits stood over 10.9
// days apart, 10 tasks' over two (2027-01-02, S3803); 30 days of git's subjects take 0.5 to 1.2 s, and only the asked tasks' commits are diffed.
// PROCESS: GATE_TIME_ATTRIBUTED.size_beside_time
pub const BACK_S: f64 = 30.0 * 86_400.0;

// Lines added and deleted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lines {
    // Added.
    pub add: u64,
    // Deleted.
    pub del: u64,
}

// Which of the three a file's lines are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    // Tests.
    Test,
    // Everything that is neither tests nor prose.
    Code,
    // Specs, plans and other Markdown.
    Prose,
}

// The size of a task's change. What the pool's log keeps of it is all but the tasks that share its commits, which the log's own rows say.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    // Test lines.
    pub test: Lines,
    // Non-test lines.
    pub code: Lines,
    // Spec, plan and other Markdown lines.
    pub prose: Lines,
    // Its test files, each once however many of its commits change it.
    pub test_files: usize,
    // Its non-test files, prose apart.
    pub code_files: usize,
    // The crates it changed a file of ([`crate_of`]).
    pub crates: usize,
    // Its non-test `.rs` files that hold an inline `#[cfg(test)]` block, their lines counted non-test.
    pub inline: usize,
    // Its commits.
    pub commits: usize,
    // The other tasks its commits name (a bundle's), each once.
    #[serde(skip)]
    pub shared: Vec<String>,
    // Whether it is as a hand-in kept it, and was not read from git.
    #[serde(skip)]
    pub kept: bool,
}

// The heads of [`Size::cells`].
pub const HEADS: [&str; 3] = [
    "lines non-test / test",
    "files non-test / test",
    "crates changed",
];

impl Size {
    // A table's cells of it: its lines added and deleted together and its files, prose left out, and its crates; `-` for each where it is not known.
    #[must_use]
    pub fn cells(of: Option<&Self>) -> [String; 3] {
        let Some(s) = of else {
            return ["-"; 3].map(str::to_owned);
        };
        let both = |l: Lines| l.add + l.del;
        [
            format!("{} / {}", both(s.code), both(s.test)),
            format!("{} / {}", s.code_files, s.test_files),
            s.crates.to_string(),
        ]
    }

    // The same as a sentence under one task's time.
    #[must_use]
    pub fn said(of: Option<&Self>) -> String {
        if of.is_none() {
            return "Its change: of no known size.".to_owned();
        }
        let [lines, files, crates] = Self::cells(of);
        format!("Its change, non-test / test: {lines} lines, {files} files; crates: {crates}.")
    }
}

// A changed file: (path, added, deleted) - a binary file's 0 and 0.
pub type File = (String, u64, u64);

// A numstat path's new side: `a/{x => y}/b` is `a/y/b`, `x => y` is `y`.
#[must_use]
pub fn renamed_to(path: &str) -> String {
    if let (Some(open), Some(close)) = (path.find('{'), path.find('}')) {
        let inner = &path[open + 1..close];
        let new = inner.split(" => ").last().unwrap_or(inner);
        return format!("{}{new}{}", &path[..open], &path[close + 1..]).replace("//", "/");
    }
    path.split(" => ").last().unwrap_or(path).to_owned()
}

// A path's extension, lower-cased, "" for none.
fn ext(path: &str) -> String {
    Path::new(path)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

// The class of a file's lines (the module's doc).
#[must_use]
pub fn class_of(path: &str) -> Class {
    let p = renamed_to(path);
    let name = p.rsplit('/').next().unwrap_or(&p);
    if p.starts_with("specs/") || ext(name) == "md" {
        Class::Prose
    } else if p.starts_with("tests/")
        || p.contains("/tests/")
        || name == "tests.rs"
        || name.ends_with("_tests.rs")
    {
        Class::Test
    } else {
        Class::Code
    }
}

// The crate of the file at `path`, the folder over its `src` or `tests`; none for a file of no crate.
#[must_use]
pub fn crate_of(path: &str) -> Option<&str> {
    let inside = path.strip_prefix("rust/")?;
    let at = ["/src/", "/tests/"].iter().filter_map(|d| inside.find(d));
    at.min().map(|n| &inside[..n])
}

// Whether a source file's text holds an inline test block: a `#[cfg(test)]` line before a `mod <name> {` line.
#[must_use]
pub fn inline_tests(text: &str) -> bool {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines.windows(2).any(|w| {
        w[0] == "#[cfg(test)]"
            && w[1].ends_with('{')
            && (w[1].starts_with("mod ")
                || w[1].starts_with("pub mod ")
                || w[1].starts_with("pub(crate) mod "))
    })
}

// The files that `lines` of git's `--numstat` name; any other line is passed over.
pub fn files_of<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<File> {
    lines
        .filter_map(|l| {
            let mut f = l.splitn(3, '\t');
            let (a, d, p) = (f.next()?, f.next()?, f.next()?);
            Some((p.to_owned(), a.parse().unwrap_or(0), d.parse().unwrap_or(0)))
        })
        .collect()
}

// The size of a change of `files`, one named several times counted as one file, `root` the tree whose files are read for inline tests. Its
// commits are the caller's to count.
#[must_use]
pub fn of_files(files: &[File], root: &Path) -> Size {
    let mut s = Size::default();
    let (mut seen, mut crates) = (BTreeSet::new(), BTreeSet::new());
    for (path, add, del) in files {
        let p = renamed_to(path);
        let class = class_of(&p);
        let into = match class {
            Class::Test => &mut s.test,
            Class::Code => &mut s.code,
            Class::Prose => &mut s.prose,
        };
        into.add += add;
        into.del += del;
        crates.extend(crate_of(&p).map(str::to_owned));
        if !seen.insert(p.clone()) {
            continue;
        }
        s.test_files += usize::from(class == Class::Test);
        s.code_files += usize::from(class == Class::Code);
        if class == Class::Code && ext(&p) == "rs" {
            let text = std::fs::read_to_string(root.join(&p)).unwrap_or_default();
            s.inline += usize::from(inline_tests(&text));
        }
    }
    s.crates = crates.len();
    s
}

#[cfg(test)]
#[path = "sized/tests.rs"]
mod tests;
