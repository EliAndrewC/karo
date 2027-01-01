// The rows of a project's own work in the push's checks, `[[row]]` tables of `.settings/project/push.toml`, which says what each key
// holds. The push asks them beside its own (`rust/gate/crates/cohort/src/push.rs`).
//
// A project that has not yet written the file is asked the tools' own, which the push hands over as they were built, so that it is worked as
// before; a tree older than the file is asked its checkout's, as its names are. They are not compiled in here: every other package stands on
// this one, and would be compiled again for each row (S3259).
// PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};

// The list, from the tree's top.
pub const FILE: &str = ".settings/project/push.toml";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushRow {
    pub name: String,
    pub command: Vec<String>,
    pub says: String,
    pub selftest: bool,
    pub needs: String,
    // the kind of list and the line in it that the row asks
    pub asks: Option<(String, String)>,
}

// The keys of a row: any other is a key misspelled, and what it was to say would be passed over.
const KEYS: [&str; 6] = ["name", "command", "says", "selftest", "needs", "asks"];

fn row(table: &Value) -> Option<PushRow> {
    if table
        .as_object()?
        .keys()
        .any(|k| !KEYS.contains(&k.as_str()))
    {
        return None;
    }
    let text = |key: &str| table.get(key).and_then(Value::as_str).map(str::to_owned);
    let words = table.get("command")?.as_array()?;
    let words = words.iter().map(|w| w.as_str().map(str::to_owned));
    let asks = match text("asks") {
        None => None,
        Some(asks) => {
            let (kind, name) = asks.split_once(' ')?;
            Some((kind.to_owned(), name.to_owned()))
        }
    };
    Some(PushRow {
        name: text("name")?,
        command: words.collect::<Option<_>>()?,
        says: text("says")?,
        selftest: table.get("selftest").and_then(Value::as_bool) == Some(true),
        needs: text("needs").unwrap_or_default(),
        asks,
    })
}

fn parsed(text: &str) -> Result<Vec<PushRow>, String> {
    let all: Map<String, Value> = basic_toml::from_str(text).map_err(|e| e.to_string())?;
    if let Some(key) = all.keys().find(|k| *k != "row") {
        return Err(format!("`{key}` is not `[[row]]`"));
    }
    let Some(rows) = all.get("row") else {
        return Ok(Vec::new());
    };
    let rows = rows.as_array().ok_or("`row` is no list of tables")?;
    let one = |(at, table): (usize, &Value)| {
        row(table).ok_or_else(|| format!("row {} lacks `name`, `command` or `says`, has an unknown key, or its `asks` is not two words", at + 1))
    };
    rows.iter().enumerate().map(one).collect()
}

// The names of the rows `text` lists, in any spelling TOML takes; a row lacking its other keys still has its name, so that a list at an
// older revision is read too. A text that is no TOML names none: the push refuses it where it reads it.
#[must_use]
pub fn names(text: &str) -> BTreeSet<String> {
    let all: Map<String, Value> = basic_toml::from_str(text).unwrap_or_default();
    let rows = all.get("row").and_then(Value::as_array);
    let named = rows
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("name")?.as_str());
    named.map(str::to_owned).collect()
}

// The project's rows for the tree at `root`, in the list's order, or those of the list `own`, the tools', where it has none.
//
// # Errors
// The list is broken or cannot be read.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
pub fn read(root: &Path, own: &str) -> Result<Vec<PushRow>, String> {
    let found = super::listed::kept(root, FILE)?;
    let (at, text) = found.map_or_else(
        || (FILE.into(), own.to_owned()),
        |(top, text)| (top.join(FILE), text),
    );
    parsed(&text).map_err(|why| format!("{} cannot be read: {why}", at.display()))
}

#[cfg(test)]
mod tests;
