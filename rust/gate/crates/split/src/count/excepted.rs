// The ties that a person has read and found to be none, or to be excepted by F532's spec: `.settings/split/excepted.json`, a list of rows,
// each with its `reason`, and the `paths` (patterns as those of `sides.json`) and the `names` of ties it speaks for. A row with no
// `names` speaks for every tie of its paths, one with no `paths` for its names everywhere. A name of a sort of `one-project`, `task id`,
// speaks for all of that sort. Ties in code that runs are asked alone, and one that is excepted is counted apart, never left out.

use serde_json::Value;

use crate::sides::{fits, DIR};
use crate::source::Source;

const FILE: &str = "excepted.json";

struct Row {
    reason: String,
    // each pattern as what stands between its `*`s
    paths: Vec<Vec<String>>,
    names: Vec<String>,
}

// PROCESS: MAP_DECISIONS_MARKED_APART.one_project_counted
pub struct Excepted(Vec<Row>);

impl Excepted {
    // The rows of `source`. A tree with no such list excepts nothing, so every tie of it is counted.
    //
    // # Errors
    // The list is no JSON of its form, or a row has no reason or speaks for every tie there is.
    pub fn from(source: &Source) -> Result<Self, String> {
        let text = source.text(&format!("{DIR}/{FILE}"));
        text.map_or_else(|| Ok(Self(Vec::new())), |text| Self::of(&text))
    }

    fn of(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("{DIR}/{FILE}: {e}"))?;
        let form = || {
            format!(
                "{DIR}/{FILE}: a list of rows, each with a `reason`, and `paths`, `names` or both"
            )
        };
        let rows = v.as_array().ok_or_else(form)?.iter().map(|row| {
            let list = |key: &str| -> Vec<String> {
                let given = row[key].as_array().into_iter().flatten();
                given.filter_map(Value::as_str).map(str::to_owned).collect()
            };
            let reason = row["reason"].as_str().filter(|r| !r.trim().is_empty());
            let (paths, names) = (list("paths"), list("names"));
            let reason = reason.filter(|_| !(paths.is_empty() && names.is_empty()));
            let parts = |p: String| p.split('*').map(str::to_owned).collect();
            Ok(Row {
                reason: reason
                    .ok_or_else(|| format!("{}: {row}", form()))?
                    .to_owned(),
                paths: paths.into_iter().map(parts).collect(),
                names,
            })
        });
        rows.collect::<Result<_, _>>().map(Self)
    }

    // The place in the list of the first row that speaks for the tie `name` of the file at `path`.
    pub fn row(&self, path: &str, name: &str) -> Option<usize> {
        let named = |n: &String| {
            let rest = name.strip_prefix(n.as_str());
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
        };
        self.0.iter().position(|row| {
            (row.paths.is_empty() || row.paths.iter().any(|p| fits(p, path)))
                && (row.names.is_empty() || row.names.iter().any(named))
        })
    }

    pub fn reasons(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|row| row.reason.as_str())
    }
}

#[cfg(test)]
mod tests;
