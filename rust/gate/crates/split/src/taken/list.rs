// `renames.toml`: the names that leave the tools' code, and where in a string one stands. A name counts where it is no part of a longer
// one; in a pattern it is looked for as a pattern writes it, `\.` for a dot.

use karo_project::is_key;
use serde_json::Value;

use crate::ties::words::Words;

pub const FILE: &str = "renames.toml";

struct Row {
    name: String,
    // the text in its place, with `{table.key}` in it
    form: String,
}

#[derive(Default)]
pub struct List {
    parts: Vec<Row>,
    whole: Vec<Row>,
    remote: Vec<Row>,
}

// Where a string stands, as far as a name in it asks.
#[derive(Clone, Copy, Default)]
pub struct About {
    pub pattern: bool,
    // the string after `"origin"` in a list
    pub remote: bool,
    // the name of a field, `v["staging"]`
    pub field: bool,
}

// A name found: where in the string's text, and what stands in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub from: usize,
    pub to: usize,
    pub form: String,
}

impl Hit {
    // The table and key that the form asks for, and the form's text before and after them.
    #[must_use]
    pub fn key(&self) -> (&str, &str, &str) {
        key(&self.form).unwrap_or(("", "", ""))
    }
}

fn key(form: &str) -> Option<(&str, &str, &str)> {
    let (before, rest) = form.split_once('{')?;
    let (key, after) = rest.split_once('}')?;
    is_key(key).then_some((before, key, after))
}

impl List {
    // The list that `text`, the file's, holds.
    //
    // # Errors
    // It does not parse, a row's text asks for no key, or a key says a word of the project's.
    pub fn of(text: &str, words: &Words) -> Result<Self, String> {
        let file: Value = basic_toml::from_str(text).map_err(|e| format!("{FILE}: {e}"))?;
        let rows = |table: &str| -> Result<Vec<Row>, String> {
            let mut out = Vec::new();
            for (name, form) in file[table].as_object().into_iter().flatten() {
                let bad = |why: &str| format!("{FILE}: `{name}`: {why}");
                let form = form.as_str().unwrap_or_default();
                let key = key(form).ok_or_else(|| bad("its text holds no `{table.key}`"))?;
                if words.found(key.1, &[]).iter().any(|f| !f.own) {
                    return Err(bad("its key says a word of the project's"));
                }
                out.push(Row {
                    name: name.clone(),
                    form: form.to_owned(),
                });
            }
            out.sort_by_key(|r| std::cmp::Reverse(r.name.len()));
            Ok(out)
        };
        Ok(Self {
            parts: rows("parts")?,
            whole: rows("whole")?,
            remote: rows("remote")?,
        })
    }

    // The names in a string's text `body`, first to last.
    #[must_use]
    pub fn hits(&self, body: &str, about: About) -> Vec<Hit> {
        let hit = |from: usize, len: usize, form: &str| Hit {
            from,
            to: from + len,
            form: form.to_owned(),
        };
        if about.remote {
            if let Some(row) = self.remote.iter().find(|r| r.name == body) {
                return vec![hit(0, body.len(), &row.form)];
            }
        }
        let whole = self.whole.iter().filter(|_| !about.field);
        for row in whole {
            if let Some(from) = whole_at(body, &row.name) {
                return vec![hit(from, row.name.len(), &row.form)];
            }
        }
        let mut out: Vec<Hit> = Vec::new();
        for row in &self.parts {
            let name = if about.pattern {
                row.name.replace('.', r"\.")
            } else {
                row.name.clone()
            };
            for (from, _) in body.match_indices(&name) {
                let to = from + name.len();
                let taken = out.iter().any(|h| from < h.to && h.from < to);
                if !taken && alone(body, from, to) {
                    out.push(hit(from, name.len(), &row.form));
                }
            }
        }
        out.sort_by_key(|h| h.from);
        out
    }
}

// Where `name` stands in `body` as its whole text, as the end of a range or the start of a path in it.
fn whole_at(body: &str, name: &str) -> Option<usize> {
    if body.contains(char::is_whitespace) {
        return None;
    }
    let from = ["HEAD...", "HEAD..", "^"]
        .iter()
        .find(|p| body.starts_with(*p))
        .map_or(0, |p| p.len());
    let rest = body[from..].strip_prefix(name)?;
    let ends = rest.is_empty() || rest.starts_with("..") || rest.starts_with([':', '^', '~']);
    ends.then_some(from)
}

// Whether what stands from `from` to `to` of `body` is no part of a longer name.
fn alone(body: &str, from: usize, to: usize) -> bool {
    let (before, name, after) = (&body[..from], &body[from..to], &body[to..]);
    let letter = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    if !name.ends_with('/') && after.starts_with(letter) {
        return false;
    }
    let escaped = [r"\n", r"\t", r"\b"].iter().any(|e| before.ends_with(e));
    if escaped {
        return true;
    }
    // a folder is named from the top, so one below another folder is not it
    let below = before
        .strip_suffix('/')
        .is_some_and(|b| b.ends_with(letter));
    !before.ends_with(letter) && !(below && name.contains('/'))
}

#[cfg(test)]
mod tests;
