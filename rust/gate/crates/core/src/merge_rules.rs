// WHETHER TWO VERSIONS OF A FILE CAN BE MERGED: each file of the project has a rule for it or a reason that none is needed. A rule is known
// by the file's kind ([`by_kind`]) or named by the tree's `.gitattributes`; the reasons stand in `merge-reasons.json`, each over its
// files, a folder's by a path that ends in `/`.
//
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.merge_rules_in_builder
// `karo-gate check merge-rules` asks this of the files a builder's work adds, compiling nothing: six new files with neither had turned
// promotions red in a week. Both lists are read from the tree as text, never from what is compiled in here, since the build that answers may
// be older than the change. `land_carry`'s tests hold every file of the project to the same, and the kinds here to the carry's own rules.

use std::collections::BTreeMap;
use std::path::Path;

// The list of reasons.
pub const REASONS: &str = "rust/gate/crates/core/merge-reasons.json";

const DECISIONS: &str = "docs/process/";

// How many paths one git is asked of: a command line holds 2 MB, and the names of the whole tree come near it.
// PROCESS: NONE
const AT_ONCE: usize = 1000;

// Whether the carry merges `path` by its kind, or writes it again: the blocks both sides added to prose, Rust or a make file, a shell program
// as text, a log by its records, a decision's two lists.
#[must_use]
pub fn by_kind(path: &str) -> bool {
    let ends = |ending: &&str| path.ends_with(*ending);
    let of_a_decision = path
        .strip_prefix(DECISIONS)
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(_, name)| matches!(name, "refs.json" | "ident.json"));
    [".md", ".rs", ".sh", ".jsonl"].iter().any(ends)
        || path.rsplit('/').next() == Some("Makefile")
        || karo_text::makefile::piece(path)
        || of_a_decision
}

// Whether `path` is one run's own, or a person's, by the folder or the name it has: a file of a feature's directory, whose archive's index
// has the archive's rule; a run's own files under a decision's `measurements/` or `assessments/`; a crate's manifest, and what its tests read.
fn ones_own(path: &str) -> bool {
    let under = |folders: &[&str]| folders.iter().any(|f| path.contains(f));
    (path.starts_with("specs/") && path.matches('/').count() > 1)
        || (path.starts_with(DECISIONS) && under(&["/measurements/", "/assessments/"]))
        || (path.starts_with("rust/") && (path.ends_with("/Cargo.toml") || under(&["/fixtures/"])))
}

// The merge driver that `.gitattributes` names for each of `paths`, in their order; None for one it names none for.
pub fn drivers(root: &Path, paths: &[&str]) -> Result<Vec<Option<String>>, String> {
    let mut found = Vec::new();
    for some in paths.chunks(AT_ONCE) {
        let mut ask = vec!["-c", "core.quotePath=false", "check-attr", "merge", "--"];
        ask.extend(some);
        let said = crate::cohort::git(root, &ask).1;
        let before = found.len();
        found.extend(
            said.lines()
                .filter_map(|l| l.rsplit_once(": merge: "))
                .map(|(_, d)| {
                    (!matches!(d, "unspecified" | "unset" | "set")).then(|| d.to_owned())
                }),
        );
        if found.len() - before != some.len() {
            return Err("git could not say which merge driver .gitattributes names".to_owned());
        }
    }
    Ok(found)
}

// Those of `paths` with neither a rule nor a reason in the tree at `root`; None in a project that keeps no list of reasons, which is asked
// nothing; or why the lists cannot be read.
pub fn unruled<'p>(root: &Path, paths: &[&'p str]) -> Result<Option<Vec<&'p str>>, String> {
    let text = match std::fs::read_to_string(root.join(REASONS)) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{REASONS}: {e}")),
    };
    let reasons: BTreeMap<String, Vec<String>> = serde_json::from_str(&text)
        .map_err(|e| format!("{REASONS}: not a list of paths under each reason: {e}"))?;
    let given = |path: &str| {
        reasons
            .values()
            .flatten()
            .any(|r| path == r || (r.ends_with('/') && path.starts_with(r.as_str())))
    };
    let left: Vec<&str> = paths
        .iter()
        .copied()
        .filter(|p| !by_kind(p) && !ones_own(p) && !given(p))
        .collect();
    let named = drivers(root, &left)?;
    let left = left.into_iter().zip(named);
    Ok(Some(
        left.filter(|(_, driver)| driver.is_none())
            .map(|(path, _)| path)
            .collect(),
    ))
}

#[cfg(test)]
mod tests;
