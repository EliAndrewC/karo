// A text of the tools' own that holds a name of the project worked on: the text is written with the name's place in it, `{table.key}`, and
// is given with what `names.toml` says stands there. `text("refs/heads/{branches.staging}")` is the ref of that branch in this project.
//
// A NAME THE PROJECT DOES NOT GIVE is written as one that is nowhere: `no-name-given/files.price-list`, a folder no project has, which a
// reader understands. An empty text would fit everything; one that began with `/` would end every git call that lists it among others, since
// git refuses a path outside its tree. A branch and a review's subject alone have a name all the same, the tools' own ([`own`]): a guard that knew no `staging`
// in a project would let through what it is there to refuse.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use serde_json::Map;

use super::{here, Kept, Names};

// `form` with this project's names in it. It is kept for as long as the process runs, so ask for fixed forms alone.
#[must_use]
pub fn text(form: &'static str) -> &'static str {
    static KEPT: Kept<Given> = Kept::new(Given::default);
    kept(&KEPT, form, |form| filled(given(), form, str::to_owned))
}

// The same for a regular expression, in which a name stands for itself alone.
#[must_use]
pub fn pattern(form: &'static str) -> &'static str {
    static KEPT: Kept<Given> = Kept::new(Given::default);
    kept(&KEPT, form, |form| filled(given(), form, plain))
}

// Whether the project names `key`, a table and a key of it: for a text that says a name only where there is one.
#[must_use]
pub fn gives(key: &str) -> bool {
    given().name(key).is_some()
}

// Where the tests' names stand, above the packages.
const IN_TESTS: &str = "names-in-tests.toml";

// `names` with those of the tests laid over them, where this process is a package's test: cargo starts one in the folder of its package,
// `package`. So a test compares with the names it was written with, whichever project the tools stand in, and in a made-up one too.
fn in_tests(names: Names, cwd: Option<&Path>, package: Option<&OsString>) -> Names {
    let package = package.map(Path::new).filter(|p| cwd == Some(*p));
    let mut above = package.into_iter().flat_map(Path::ancestors);
    let Some(text) = above.find_map(|a| std::fs::read_to_string(a.join(IN_TESTS)).ok()) else {
        return names;
    };
    let theirs = Names::read(&text).unwrap_or_else(|why| panic!("{IN_TESTS}: {why}"));
    let mut out = names;
    for (table, entries) in theirs.tables {
        let own = out.tables.entry(table).or_insert_with(|| Map::new().into());
        let own = own.as_object_mut().into_iter();
        own.for_each(|own| own.extend(entries.as_object().cloned().unwrap_or_default()));
    }
    out
}

// The names that a text is given.
fn given() -> &'static Names {
    static GIVEN: Kept<Names> = Kept::new(|| {
        let package = std::env::var_os("CARGO_MANIFEST_DIR");
        let cwd = std::env::current_dir().ok();
        in_tests(here().clone(), cwd.as_deref(), package.as_ref())
    });
    &GIVEN
}

// What a project that does not give its own is given: the branches, the subjects, the landing's long run and the lists of `built-in.toml`. The
// project's whole `names.toml` is not compiled in: every other package stands on this one, so each edit of it compiled them all again (S3259).
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
pub fn own() -> &'static Names {
    static OWN: OnceLock<Names> = OnceLock::new();
    const FILE: &str = include_str!("../../../../../.settings/project/built-in.toml");
    OWN.get_or_init(|| Names::read(FILE).unwrap_or_default())
}

// What was given for each form, that of a test's made-up project apart.
type Given = Mutex<HashMap<&'static str, &'static str>>;

fn kept(all: &Given, form: &'static str, made: impl Fn(&str) -> String) -> &'static str {
    let mut all = all.lock().unwrap();
    all.entry(form).or_insert_with(|| made(form).leak())
}

// `name` as a regular expression that fits it alone.
fn plain(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if r"\.+*?()|[]{}^$".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn filled(names: &Names, form: &str, written: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(form.len());
    let mut rest = form;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let key = after.split_once('}').filter(|(key, _)| is_key(key));
        let Some((key, after)) = key else {
            // a brace of the text's own
            out.push('{');
            rest = after;
            continue;
        };
        let none = || format!("no-name-given/{key}");
        let name = names.name(key).map_or_else(none, str::to_owned);
        out.push_str(&written(&name));
        rest = after;
    }
    out + rest
}

// Whether `word` is a table and a key of it, both in small letters, digits and `-`.
#[must_use]
pub fn is_key(word: &str) -> bool {
    let part = |p: &str| {
        let letter = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        p.starts_with(|c: char| c.is_ascii_lowercase()) && p.chars().all(letter)
    };
    word.split_once('.')
        .is_some_and(|(table, key)| part(table) && part(key))
}

#[cfg(test)]
mod tests;
