// A finding said once a stretch, its line kept in a file of the lane's directory till the watch has handed it on: the child that reads may be
// killed between the two, and a line said each minute would wake the session each minute. The file holds `from`, the `line`, whether it was `said`,
// and whatever else its finding keeps there.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{low_cap, overload, stamp, Finding};

pub struct Note {
    pub kind: &'static str,
    pub file: &'static str,
}

impl Note {
    fn file(&self, common: &Path) -> PathBuf {
        karo_text::names::lane_dir(common).join(self.file)
    }

    #[must_use]
    pub fn kept(&self, common: &Path) -> Value {
        let text = std::fs::read_to_string(self.file(common)).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    // # Errors
    // The note cannot be written.
    pub fn put(&self, common: &Path, note: &Value) -> std::io::Result<()> {
        karo_os::file_swap::put(&self.file(common), note.to_string().as_bytes())
    }

    #[must_use]
    pub fn finding(&self, line: &str, from: f64) -> Finding {
        Finding {
            kind: self.kind,
            line: line.to_owned(),
            evidence: json!({"from": stamp(from)}),
        }
    }

    // The finding of `note` again, where it was not handed on.
    #[must_use]
    pub fn unsaid(&self, note: &Value) -> Option<Finding> {
        let line = note["line"].as_str().filter(|_| note["said"] == false)?;
        Some(self.finding(line, note["from"].as_f64()?))
    }
}

// Notes that the findings of `kinds` were handed on, so that no later check gives them again. One that cannot be noted is given again.
// PROCESS: COORDINATOR_KEPT_AWAKE.overload_answered, COORDINATOR_KEPT_AWAKE.low_cap_told
pub fn handed(common: &Path, kinds: &[&str]) {
    for one in [&overload::NOTE, &low_cap::NOTE, &low_cap::MORNING] {
        if kinds.contains(&one.kind) {
            let mut note = one.kept(common);
            note["said"] = json!(true);
            let _ = one.put(common, &note);
        }
    }
}
