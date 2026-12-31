// How a project is built, tested and linted, as its `.settings/project/build.toml` says: what marks a package, which kinds of file are code
// and which are not, and the commands it lists, each of which answers in the one form of `answer.rs`. karo's own file is the example of the form.
//
// CODE THAT NOTHING WOULD TEST IS REFUSED ([`refused`]), at the hand-in and at promotion: a file of a kind that no line knows, and code that
// stands in no package the tools can test. Before this, a project in another language than Rust had its code passed as nothing to test.
//
// A tree older than the file is asked as its checkout has it, or that checkout's coordinator. Where none has it nothing is known, so
// everything but a document is refused: read as empty, it would be passed.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in, MISSING_SETTINGS_RECORD_SAID.never_read_as_unset

use std::path::Path;

use serde_json::{Map, Value};

use super::listed::{self, Listed};

// The file, from the tree's top.
pub const FILE: &str = ".settings/project/build.toml";

// The steps a project may list a command for.
pub const STEPS: [&str; 7] = [
    "format",
    "test",
    "test-changed",
    "lint",
    "lint-fix",
    "compile",
    "coverage",
];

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

// What the file says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Build {
    pub package: Package,
    pub code: Vec<String>,
    // known, and tested by no package
    pub other: Vec<String>,
    // how a file of tests is known
    pub tests: Vec<String>,
    // what opens a comment
    pub comment: String,
    pub commands: Vec<Listed>,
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
        let known = ["package", "kinds", "commands"];
        if let Some(name) = file.keys().find(|k| !known.contains(&k.as_str())) {
            return Err(format!("`{name}` is none of {}", known.join(", ")));
        }
        let package = table(&file, "package", &["marker", "line", "given", "shared"])?;
        let kinds = table(&file, "kinds", &["code", "other", "tests", "comment"])?;
        let listed = table(&file, "commands", &STEPS)?;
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
        let Some((top, text)) = listed::kept(root, FILE)? else {
            return Err(format!(
                "{} is missing, which says what of the project is code and how it is tested: write it in the form of karo's own, or take develop into the tree where develop has it",
                root.join(FILE).display()
            ));
        };
        Self::read(&text, &top)
            .map_err(|why| format!("{} cannot be read: {why}", top.join(FILE).display()))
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
