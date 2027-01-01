// How a project is built, tested and linted, as its `.settings/project/build.toml` says: what marks a package, which kinds of file are code
// and which are not, and the commands it lists, each of which answers in the one form of `answer.rs`. karo's own file is the example of the form.
//
// CODE THAT NOTHING WOULD TEST IS REFUSED ([`refused`]), at the hand-in and at promotion: a file of a kind that no line knows, and code that
// stands in no package the tools can test. Before this, a project in another language than Rust had its code passed as nothing to test.
//
// WHAT A FILE IS, the tools ask of the project they work in ([`here`]) or of a tree ([`of`]), and name no language's endings themselves: whether
// it is code or a test, what opens its comments, and which package holds it.
//
// A tree older than the file is asked as its checkout has it, or that checkout's coordinator. Where none has it nothing is known, so
// everything but a document is refused: read as empty, it would be passed.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in, MISSING_SETTINGS_RECORD_SAID.never_read_as_unset

use std::path::Path;

use serde_json::{Map, Value};

use super::listed::{self, Listed};
use super::{testkit, Kept};

// The file, from the tree's top.
pub const FILE: &str = ".settings/project/build.toml";

// The steps a project may list a command for.
pub const STEPS: [&str; 8] = [
    "format",
    // the format that writes, given files in place of packages: the hand-in's
    "format-files",
    "test",
    "test-changed",
    "lint",
    "lint-fix",
    "compile",
    "coverage",
];

// How a command opens that is the tools' own runner of Rust's checks: the program a make command starts for each step, which runs any other
// project's listed command in its own place.
pub const RUNNER: &str = "scripts/gates/karo-gate.sh rust ";

// What marks a package, the piece that is tested by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    // the file in its folder, and the line it must hold, "" for any
    pub marker: String,
    pub line: String,
    // the word put before each package that a command is given, "" for none
    pub given: String,
    // the files every package hangs on
    pub shared: Vec<String>,
}

impl Package {
    // Whether `dir`, from the top of the tree at `root`, is a package: it holds the marker, and that the line it must hold.
    #[must_use]
    pub fn is(&self, root: &Path, dir: &str) -> bool {
        std::fs::read_to_string(root.join(dir).join(&self.marker)).is_ok_and(|m| self.marks(&m))
    }

    // Whether a marker of the text `text` marks a package: it has the line it must hold.
    #[must_use]
    pub fn marks(&self, text: &str) -> bool {
        self.line.is_empty() || text.lines().any(|l| l.trim() == self.line)
    }

    // The nearest package above `path`, `.` for the tree's top; none where it stands in none.
    #[must_use]
    pub fn above(&self, root: &Path, path: &str) -> Option<String> {
        let above = Path::new(path).ancestors().skip(1);
        let mut above = above.map(|d| match d.to_string_lossy() {
            top if top.is_empty() => ".".to_owned(),
            dir => dir.into_owned(),
        });
        above.find(|d| self.is(root, d))
    }
}

// What the file says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Build {
    pub package: Package,
    pub code: Vec<String>,
    // known, and tested by no package
    pub other: Vec<String>,
    // how a file of tests is known ([`names_test`])
    pub tests: Vec<String>,
    // what opens a comment
    pub comment: String,
    pub commands: Vec<Listed>,
    // the programs a builder may not start by hand, since a make command runs them
    pub by_hand: Vec<String>,
}

// What a file is to the project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Code,
    Other,
}

// Whether `path` is what a line of `[kinds]` names: a folder from the top (`docs/`), an ending (`.rs`) or a whole name (`Makefile`).
fn fits(line: &str, path: &str) -> bool {
    if line.ends_with('/') {
        return path.starts_with(line);
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    name == line || line.starts_with('.') && name.ends_with(line)
}

// Whether `path` is what a line of `tests` names: a folder anywhere on its path (`tests/`), how its name ends (`_tests.rs`) or opens
// (`test_`), or its whole name (`tests.rs`).
fn names_test(line: &str, path: &str) -> bool {
    let (above, name) = path.rsplit_once('/').unwrap_or(("", path));
    if let Some(folder) = line.strip_suffix('/') {
        return above.split('/').any(|part| part == folder);
    }
    name == line
        || line.starts_with(['_', '.']) && name.ends_with(line)
        || line.ends_with('_') && name.starts_with(line)
}

// The table `name` of `file`, every key of it one of `keys`; empty where the file has none.
fn table<'a>(
    file: &'a Map<String, Value>,
    name: &str,
    keys: &[&str],
) -> Result<Map<String, Value>, String> {
    let Some(value) = file.get(name) else {
        return Ok(Map::new());
    };
    let table: &'a Map<_, _> = value
        .as_object()
        .ok_or_else(|| format!("`{name}` is no table"))?;
    match table.keys().find(|k| !keys.contains(&k.as_str())) {
        Some(key) => Err(format!(
            "[{name}] has no key `{key}`: it knows {}",
            keys.join(", ")
        )),
        None => Ok(table.clone()),
    }
}

fn word(table: &Map<String, Value>, key: &str) -> Result<String, String> {
    let word = table.get(key).map_or(Some(""), Value::as_str);
    word.map(str::to_owned)
        .ok_or_else(|| format!("`{key}` is not a text"))
}

fn words(table: &Map<String, Value>, key: &str) -> Result<Vec<String>, String> {
    let bad = || format!("`{key}` is not a list of texts, none of them empty");
    let Some(list) = table.get(key) else {
        return Ok(Vec::new());
    };
    let list = list.as_array().ok_or_else(bad)?;
    let word = |v: &Value| v.as_str().filter(|w| !w.is_empty()).map(str::to_owned);
    list.iter().map(|v| word(v).ok_or_else(bad)).collect()
}

impl Build {
    // What `text`, the file of the tree at `top`, says.
    //
    // # Errors
    // What is wrong with it: a key it does not know, a value of another form, no code or no package's marker named, a kind on both lists.
    pub fn read(text: &str, top: &Path) -> Result<Self, String> {
        let file: Map<String, Value> = basic_toml::from_str(text).map_err(|e| e.to_string())?;
        let known = ["package", "kinds", "commands", "by-hand"];
        if let Some(name) = file.keys().find(|k| !known.contains(&k.as_str())) {
            return Err(format!("`{name}` is none of {}", known.join(", ")));
        }
        let package = table(&file, "package", &["marker", "line", "given", "shared"])?;
        let kinds = table(&file, "kinds", &["code", "other", "tests", "comment"])?;
        let listed = table(&file, "commands", &STEPS)?;
        let by_hand = table(&file, "by-hand", &["refused"])?;
        let command = |(name, value): (&String, &Value)| {
            let command = value.as_str().filter(|c| !c.trim().is_empty());
            Ok(Listed {
                name: name.clone(),
                command: command
                    .ok_or_else(|| format!("`{name}` names no program"))?
                    .to_owned(),
                list: top.join(FILE),
                top: top.to_path_buf(),
            })
        };
        let build = Self {
            package: Package {
                marker: word(&package, "marker")?,
                line: word(&package, "line")?,
                given: word(&package, "given")?,
                shared: words(&package, "shared")?,
            },
            code: words(&kinds, "code")?,
            other: words(&kinds, "other")?,
            tests: words(&kinds, "tests")?,
            comment: word(&kinds, "comment")?,
            commands: listed.iter().map(command).collect::<Result<_, String>>()?,
            by_hand: words(&by_hand, "refused")?,
        };
        if build.code.is_empty() || build.package.marker.is_empty() {
            return Err("it names no `code` in [kinds], or no `marker` in [package]".to_owned());
        }
        match build.code.iter().find(|c| build.other.contains(c)) {
            Some(both) => Err(format!("`{both}` is both `code` and `other`")),
            None => Ok(build),
        }
    }

    // What the project of the tree at `root` says.
    //
    // # Errors
    // The file is broken or cannot be read, or no tree of the project has it.
    pub fn at(root: &Path) -> Result<Self, String> {
        Self::found(root)?.ok_or_else(|| {
            format!(
                "{} is missing, which says what of the project is code and how it is tested: write it in the form of karo's own, or take develop into the tree where develop has it",
                root.join(FILE).display()
            )
        })
    }

    // [`Build::at`], none where no tree of the project has the file: for a caller that goes on as karo's own project does.
    //
    // # Errors
    // The file is broken or cannot be read.
    pub fn found(root: &Path) -> Result<Option<Self>, String> {
        let Some((top, text)) = listed::kept(root, FILE)? else {
            return Ok(None);
        };
        Self::read(&text, &top)
            .map(Some)
            .map_err(|why| format!("{} cannot be read: {why}", top.join(FILE).display()))
    }

    // The command the project lists for `step`; none where it lists none.
    #[must_use]
    pub fn command(&self, step: &str) -> Option<&Listed> {
        self.commands.iter().find(|c| c.name == step)
    }

    // Whether the command for `step` is the tools' own runner of Rust's checks ([`RUNNER`]).
    #[must_use]
    pub fn ours(&self, step: &str) -> bool {
        let runs = |c: &Listed| c.command.starts_with(RUNNER);
        self.command(step).is_some_and(runs)
    }

    // Whether `step` is that runner's to do: the project lists it so, or lists none for it and has its tests run by it.
    #[must_use]
    pub fn by_runner(&self, step: &str) -> bool {
        self.ours(step) || self.command(step).is_none() && self.ours("test")
    }

    // Whether the project's `test` command tests the code `path`: it stands in a package, and is Rust where the command is the tools' own
    // runner, which runs cargo's tests alone.
    #[must_use]
    pub fn tests_code(&self, root: &Path, path: &str) -> bool {
        self.command("test").is_some()
            && (!self.ours("test") || fits(".rs", path))
            && self.package.above(root, path).is_some()
    }

    // What `path`, from the tree's top, is; none where no line knows it. A folder of `other` comes before an ending of `code`.
    #[must_use]
    pub fn kind(&self, path: &str) -> Option<Kind> {
        let on = |lines: &[String]| lines.iter().any(|l| fits(l, path));
        let within = |l: &&String| l.ends_with('/') && fits(l, path);
        if self.other.iter().any(|l| within(&l)) {
            Some(Kind::Other)
        } else if on(&self.code) {
            Some(Kind::Code)
        } else {
            on(&self.other).then_some(Kind::Other)
        }
    }

    // A project that says nothing: every file but a document is code, in no package that can be named, so that what asks more of code
    // asks it.
    fn unsaid() -> Self {
        let words = |all: &[&str]| all.iter().map(|w| (*w).to_owned()).collect();
        Self {
            package: Package {
                marker: String::new(),
                line: String::new(),
                given: String::new(),
                shared: Vec::new(),
            },
            code: Vec::new(),
            other: words(&["docs/", "specs/", ".md"]),
            tests: words(&["tests/"]),
            comment: String::new(),
            commands: Vec::new(),
            by_hand: Vec::new(),
        }
    }

    // Whether `path`, from the tree's top, is code.
    #[must_use]
    pub fn is_code(&self, path: &str) -> bool {
        match self.kind(path) {
            Some(kind) => kind == Kind::Code,
            // no list of code is read empty, so this is a project that says nothing
            None => self.code.is_empty(),
        }
    }

    // Whether `path` is code that tests: under a folder of tests or named as a file of them.
    #[must_use]
    pub fn is_test(&self, path: &str) -> bool {
        self.is_code(path) && self.tests.iter().any(|l| names_test(l, path))
    }

    // What opens a comment in `path`, none where it is no code or the project does not say.
    #[must_use]
    pub fn comment_of(&self, path: &str) -> Option<&str> {
        Some(self.comment.as_str()).filter(|c| !c.is_empty() && self.is_code(path))
    }

    // Whether `path` is no code, yet settles how code is built: a package's marker, or a file that every package hangs on.
    #[must_use]
    pub fn settles_build(&self, path: &str) -> bool {
        let within = |l: &&String| l.ends_with('/') && fits(l, path);
        let name = path.rsplit('/').next().unwrap_or(path);
        name == self.package.marker && !self.other.iter().any(|l| within(&l))
            || self.package.shared.iter().any(|s| s == path)
    }
}

// What the project this process works in says ([`super::here`]), read once. One whose file is missing or broken is said, and says nothing.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
#[must_use]
pub fn here() -> &'static Build {
    static HERE: Kept<Build> = Kept::new(|| {
        if testkit::open() {
            return testkit::build();
        }
        let top = super::here().top.as_deref();
        top.map_or_else(Build::unsaid, |top| said(Build::at(top)))
    });
    &HERE
}

fn said(read: Result<Build, String>) -> Build {
    read.unwrap_or_else(|why| {
        eprintln!("{why}");
        Build::unsaid()
    })
}

// What the project of the tree at `root` says, or where that tree says nothing that can be read, the project this process works in.
#[must_use]
pub fn of(root: &Path) -> Build {
    Build::at(root).unwrap_or_else(|_| here().clone())
}

// Whether the project of the tree at `root` lists Rust as code, in `[kinds]` of its file. True where no file says, so that no check goes
// quiet by one that is missing or broken.
#[must_use]
pub fn lists_rust(root: &Path) -> bool {
    Build::at(root).map_or_else(|_| true, |b| b.code.iter().any(|c| c == ".rs"))
}

// PROCESS: GUESS
// The paths a refusal names, the rest counted.
const SHOWN: usize = 5;

fn shown(paths: &[&str]) -> String {
    let first = paths[..paths.len().min(SHOWN)].join(", ");
    match paths.len().saturating_sub(SHOWN) {
        0 => first,
        more => format!("{first} (+{more} more)"),
    }
}

// Why `paths`, changed files of the tree at `root`, may not pass as tested or as nothing to test; none where they may. `tested` says whether
// the asking tool tests the package that holds a file. A file that is gone is asked nothing.
#[must_use]
pub fn refused<'a>(
    root: &Path,
    paths: impl Iterator<Item = &'a str>,
    tested: impl Fn(&str) -> bool,
) -> Option<String> {
    let there: Vec<&str> = paths
        .filter(|p| root.join(p).symlink_metadata().is_ok())
        .collect();
    let build = match Build::at(root) {
        Ok(build) => build,
        Err(why) => {
            let rest: Vec<&str> = there.into_iter().filter(|p| !fits(".md", p)).collect();
            return (!rest.is_empty())
                .then(|| format!("nothing says how {} is tested: {why}", shown(&rest)));
        }
    };
    let unknown: Vec<&str> = there
        .iter()
        .copied()
        .filter(|p| build.kind(p).is_none())
        .collect();
    if !unknown.is_empty() {
        return Some(format!(
            "{} is of a kind that [kinds] of {FILE} does not know, so nothing would test it - name its ending there, under `code` with a command that tests it, or under `other` where it is none",
            shown(&unknown)
        ));
    }
    let loose: Vec<&str> = there
        .into_iter()
        .filter(|p| build.kind(p) == Some(Kind::Code) && !tested(p))
        .collect();
    (!loose.is_empty()).then(|| {
        format!(
            "{} is code by [kinds] of {FILE} and stands in no package these tools test - put it in one, or name its folder under `other` where it is no code",
            shown(&loose)
        )
    })
}

#[cfg(test)]
mod tests;
