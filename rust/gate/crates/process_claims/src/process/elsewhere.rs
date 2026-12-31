// The process decisions that another project holds and this one still cites, `{"<project>": {"<IDENT>": ["<rule>", ...]}}`. A citation
// of one is no claim here: its text is in the other project, so nothing here can judge it, and a row for it would name what is not ours.
// PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind

use std::collections::BTreeMap;
use std::path::Path;

// The list's file.
pub const LIST: &str = ".settings/project/decisions-elsewhere.json";

// The list's text as each decision with its rules.
//
// # Errors
//
// Where the text is not of the list's form.
pub fn listed(text: &str) -> serde_json::Result<BTreeMap<String, Vec<String>>> {
    serde_json::from_str::<BTreeMap<String, BTreeMap<String, Vec<String>>>>(text)
        .map(|projects| projects.into_values().flatten().collect())
}

// The list at `root`, empty where no file stands or it is not of its form, which `check process-idents` refuses.
pub(super) fn read(root: &Path) -> BTreeMap<String, Vec<String>> {
    let text = std::fs::read_to_string(root.join(LIST)).unwrap_or_default();
    listed(&text).unwrap_or_default()
}
