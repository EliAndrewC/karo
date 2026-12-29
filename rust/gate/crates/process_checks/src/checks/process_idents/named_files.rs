// The files an `ident.json` names: each enforcement's and self-assessment's `what`, and each value's `at`. A decision whose entry
// names a file that is gone says something holds its rule that does not, so it is refused, as an entry naming a gone agent is
// (`criteria.rs`). A path is found as it is written from the tree's top or the ident's directory, or as the end of a tracked file's
// path, since an entry says `kept/reach.rs` after the full path beside it. A retired ident's entries are its history.

use std::path::Path;

use serde_json::Value;

// The extensions of files people write, and of data files: a data file is often a run's record, made on one machine and in no
// tree, so it is judged only where it is written under a directory of the project's own pages or settings.
const WRITTEN: [&str; 9] = ["rs", "md", "toml", "sh", "py", "mk", "js", "html", "yml"];
const DATA: [&str; 3] = ["json", "jsonl", "txt"];
const DATA_UNDER: [&str; 2] = ["docs/", ".settings/"];

// A name `ident.json` gives that neither the tree's top nor the ident's directory holds: the entry that gives it, and the path.
pub(super) struct Unfound {
    said_by: String,
    path: String,
}

// The paths a text names: each word with an extension above, but a pattern (`<run>`, `*`), a path of a home or of the machine, and
// a bare extension (`.rs`).
fn paths(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || "_.-/<>*{}~$".contains(c)))
        .map(|w| w.trim_end_matches('.'))
        .filter(|w| !w.starts_with('/') && !w.contains(['<', '>', '*', '{', '}', '~', '$']))
        .filter(|w| {
            let name = w.rsplit('/').next().unwrap_or(w);
            name.rsplit_once('.').is_some_and(|(stem, ext)| {
                !stem.is_empty()
                    && (WRITTEN.contains(&ext)
                        || (DATA.contains(&ext) && DATA_UNDER.iter().any(|d| w.starts_with(d))))
            })
        })
}

// What `v`, the `ident.json` of `name` in `dir`, names that stands neither under `root` nor under `dir`.
pub(super) fn unfound(root: &Path, name: &str, dir: &Path, v: &Value) -> Vec<Unfound> {
    if v.get("retired").is_some() {
        return Vec::new();
    }
    let list = |key: &str| v[key].as_array().into_iter().flatten().enumerate();
    let mut said = Vec::new();
    for key in ["enforcement", "self_assessment"] {
        for (n, entry) in list(key) {
            let by = format!("{name}'s {key} entry {}", n + 1);
            said.push((by, entry["what"].as_str().unwrap_or_default()));
        }
    }
    for (n, value) in list("values") {
        let at = value["at"].as_str().unwrap_or_default();
        let file = at.split(':').next().unwrap_or_default();
        said.push((format!("{name}'s value {}'s at", n + 1), file));
    }
    said.into_iter()
        .flat_map(|(by, text)| paths(text).map(move |p| (by.clone(), p)))
        .filter(|(_, p)| !root.join(p).exists() && !dir.join(p).exists())
        .map(|(said_by, path)| Unfound {
            said_by,
            path: path.to_owned(),
        })
        .collect()
}

// A problem for each of `unfound` that ends no file of the tree. Git is asked only where there is one, and on the main thread.
pub(super) fn judge(root: &Path, unfound: &[Unfound], problems: &mut Vec<String>) {
    if unfound.is_empty() {
        return;
    }
    let files = karo_base::untracked::with_tracked(root, &[]).unwrap_or_default();
    for u in unfound {
        let end = format!("/{}", u.path);
        if !files
            .iter()
            .any(|f| f.ends_with(&end) && root.join(f).exists())
        {
            problems.push(format!("{} names {}, which is no file of the tree - name the file that holds it now, or take the entry out", u.said_by, u.path));
        }
    }
}
