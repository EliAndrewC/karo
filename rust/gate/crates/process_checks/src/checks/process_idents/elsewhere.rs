// The process decisions that stand in another project's repository and are still cited here:
// `.settings/project/decisions-elsewhere.json`, `{"<project>": {"<IDENT>": ["<rule>", ...]}}`. A citation of one passes though no
// directory of `docs/process/` holds it, and a test may state one of its rules. A committed list and no look into the other
// project's tree: the check answers the same wherever that tree stands, and in whatever state.
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule

use std::collections::BTreeMap;
use std::path::Path;

use super::DIR;
use crate::checks::process_coverage::ledger::ident_form;

pub(super) const LIST: &str = ".settings/project/decisions-elsewhere.json";

// Each listed ident with its rules.
pub(super) struct Elsewhere(BTreeMap<String, Vec<String>>);

impl Elsewhere {
    pub(super) fn holds(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    // Whether `word` is `<IDENT>.<rule>` of the list.
    pub(super) fn has_rule(&self, word: &str) -> bool {
        let word = word.trim_end_matches('.');
        word.split_once('.')
            .and_then(|(name, rule)| Some(self.0.get(name)?.iter().any(|r| r == rule)))
            .unwrap_or(false)
    }
}

// The list under `root`, none where no file stands. A file not of the form, and a name no list may hold, are refused.
pub(super) fn read(root: &Path, problems: &mut Vec<String>) -> Elsewhere {
    let mut all = BTreeMap::new();
    let Ok(text) = std::fs::read_to_string(root.join(LIST)) else {
        return Elsewhere(all);
    };
    match serde_json::from_str::<BTreeMap<String, BTreeMap<String, Vec<String>>>>(&text) {
        Ok(projects) => all.extend(projects.into_values().flatten()),
        Err(e) => problems.push(format!(
            "{LIST} is not of its form ({e}) - write {{\"<project>\": {{\"<IDENT>\": [\"<rule>\"]}}}}"
        )),
    }
    for name in all.keys() {
        if !ident_form(name) {
            problems.push(format!("{LIST} lists {name}, not an ident's form"));
        } else if root.join(DIR).join(name).is_dir() {
            problems.push(format!(
                "{LIST} lists {name}, which stands in {DIR}/{name}/ too - take it out of the list"
            ));
        }
    }
    Elsewhere(all)
}
