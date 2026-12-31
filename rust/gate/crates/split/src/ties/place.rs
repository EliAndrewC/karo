// Where in a file a tie stands: in its code, in a comment, in a test, or in a record of work done. A comment or a test is cheaper to mend,
// and a record is not to be mended at all, so the count shows them apart. Two places in Rust code are excepted (F532's Q15): what a
// function, a module or a field is called, and what a message says to people.

use std::collections::{BTreeMap, BTreeSet};

use karo_gate_comments::comment_form::opener;

use super::modules::below;
use super::strings::{is_string, Code};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Code,
    Comment,
    Test,
    Record,
    // in what the code itself calls a thing
    Name,
    // in a text for people
    Message,
    // in code, and read by a person: no tie, or one that the spec excepts (`.settings/split/excepted.json`)
    Excepted,
}

// How many words a string has from which it is a message, unless something is compared with it. A command and its words, `record check
// glossary`, has fewer.
// PROCESS: NONE
const MESSAGE: usize = 4;

// Where the word `name` stands on the line `line` of `code`: the plain code where any string that acts holds it.
#[must_use]
pub fn within(code: &Code, line: usize, name: &str) -> Place {
    let plain = |text: &str| {
        let text = text.to_ascii_lowercase();
        text.replace([' ', '_', '-'], "")
    };
    let wanted = plain(name);
    let mut out = Place::Name;
    for (at, token) in code
        .on(line)
        .filter(|(_, t)| plain(t.text).contains(&wanted))
    {
        if !is_string(token.text) {
            continue;
        }
        let pattern =
            token.text.starts_with('r') && token.text.contains(['\\', '^', '$', '[', '|']);
        let said = token.text.trim_matches(['r', 'b', '#', '"']);
        if pattern || said.split_whitespace().count() < MESSAGE || code.looked_for(at) {
            return Place::Code;
        }
        out = Place::Message;
    }
    out
}

// A module declared in a file of its own: its name, whether for a test alone, and the file that a `#[path]` gives it.
type Declared<'t> = (&'t str, bool, Option<&'t str>);

fn declared(text: &str) -> Vec<Declared<'_>> {
    let mut out = Vec::new();
    let (mut test, mut given) = (false, None);
    for line in text.lines() {
        if let Some(said) = line.strip_prefix("#[") {
            let cfg = said.starts_with("cfg(") && said.contains("test") && !said.contains("not(");
            test |= cfg;
            let path = said.strip_prefix("path = \"");
            given = given.or(path.and_then(|p| p.split('"').next()));
            continue;
        }
        let module = line.strip_suffix(';').and_then(|l| l.split_once("mod "));
        let module = module.filter(|(before, _)| before.is_empty() || before.starts_with("pub"));
        out.extend(module.map(|(_, name)| (name, test, given)));
        (test, given) = (false, None);
    }
    out
}

// Those of the Rust files `texts`, by path, that a `#[cfg(test)]` module alone declares, and those below them.
#[must_use]
pub fn of_tests<'t>(texts: &BTreeMap<&'t str, &str>) -> BTreeSet<&'t str> {
    let mut out: BTreeSet<&str> = BTreeSet::new();
    let mut asked: Vec<(&str, bool)> = texts.keys().map(|f| (*f, false)).collect();
    while let Some((file, test)) = asked.pop() {
        let (folder, name) = file.rsplit_once('/').unwrap_or(("", file));
        let own = match name.trim_end_matches(".rs") {
            "lib" | "main" | "mod" => folder.to_owned(),
            name => format!("{folder}/{name}"),
        };
        for (module, of_test, given) in declared(texts[file]) {
            let places = match given {
                Some(given) => vec![below(folder, given)],
                None => vec![
                    format!("{own}/{module}.rs"),
                    format!("{own}/{module}/mod.rs"),
                ],
            };
            let found = places.iter().filter(|_| test || of_test);
            let mut found = found.filter_map(|p| texts.get_key_value(p.as_str()));
            if let Some((file, _)) = found.next().filter(|(file, _)| out.insert(file)) {
                asked.push((file, true));
            }
        }
    }
    out
}

// Whether the file is read by people, or is a record a program wrote, and is no program nor what one reads.
#[must_use]
pub fn document(path: &str) -> bool {
    path.starts_with("docs/")
        || path.starts_with("specs/")
        // a module may be called `logs` too
        || (path.contains("/logs/") && !path.ends_with(".rs"))
        || path.rsplit('.').next() == Some("md")
}

// Whether the file records work done: a closed feature or task, what a measurement saved, or a log.
pub(crate) fn record(path: &str) -> bool {
    let within = |folder: &str| path.contains(folder);
    path.starts_with("specs/closed/")
        || (document(path)
            && ["/closed/", "/measurements/", "/logs/"]
                .into_iter()
                .any(within))
}

// Whether the whole file is a test's, by the names tests have here.
fn test(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let folders = ["tests", "testkit", "fixtures"];
    name.starts_with("test-")
        // the names that the packages' tests compare with
        || name == "names-in-tests.toml"
        || name.ends_with("tests.rs")
        || name == "testkit.rs"
        || path.split('/').any(|part| folders.contains(&part))
}

// The lines of a file, told one after the other.
pub struct Places {
    whole: Option<Place>,
    opener: Option<&'static str>,
    // the line before opened a test's part, and a part has begun
    marked: bool,
    tests: bool,
}

// One line: what stands from `comment` on is a comment.
pub struct Line {
    whole: Option<Place>,
    comment: usize,
}

impl Line {
    // Whether a comment stands at `at`, in a test's file too.
    #[must_use]
    pub const fn comments(&self, at: usize) -> bool {
        at >= self.comment
    }

    #[must_use]
    pub const fn at(&self, at: usize) -> Place {
        match self.whole {
            Some(place) => place,
            None if at >= self.comment => Place::Comment,
            None => Place::Code,
        }
    }
}

impl Places {
    #[must_use]
    pub fn of(path: &str, text: &str) -> Self {
        let first = || text.lines().next().map(str::to_owned);
        let whole = if record(path) {
            Some(Place::Record)
        } else if document(path) {
            Some(Place::Code)
        } else {
            test(path).then_some(Place::Test)
        };
        let script = [".js", ".c"].iter().any(|ext| path.ends_with(ext));
        Self {
            whole,
            opener: opener(path, &first).or_else(|| script.then_some("//")),
            marked: false,
            tests: false,
        }
    }

    // The next line. In a Rust file the module after `#[cfg(test)]` is its tests, down to the file's end, where they stand here.
    pub fn next(&mut self, line: &str) -> Line {
        self.tests |= self.marked && line.starts_with("mod ") && line.ends_with('{');
        self.marked = line == "#[cfg(test)]";
        Line {
            whole: self.whole.or_else(|| self.tests.then_some(Place::Test)),
            comment: self.opener.map_or(usize::MAX, |o| comment(line, o)),
        }
    }
}

// Where the comment of `line` begins, past its end where it has none: at an `opener` that begins the line or follows a space, with no
// quotation open before it. A block comment's inner lines and a string over many lines are not told, so the place is an estimate.
fn comment(line: &str, opener: &str) -> usize {
    let begins = |(at, _): &(usize, &str)| {
        let before = &line[..*at];
        let quotes = before.matches('"').count() - before.matches("\\\"").count();
        (before.is_empty() || before.ends_with([' ', '\t'])) && quotes % 2 == 0
    };
    let mut all = line.match_indices(opener);
    all.find(begins).map_or(usize::MAX, |(at, _)| at)
}

#[cfg(test)]
mod tests;
