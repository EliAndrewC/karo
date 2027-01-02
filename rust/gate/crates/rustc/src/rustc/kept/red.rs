// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.red_stands_unchanged
//
// A RED KEPT WHILE NOTHING IT READ HAS CHANGED (534 T20): a retry with nothing changed worked every red crate out again. Two reds
// are kept, each from the first time it is asked: a lint red that names a place in a source, and the lines no test reaches in a coverage
// run whose tests all passed. A failed build that names no place, a failed test and a failed report may be the machine's, and run again.
// A line that only a chance branch runs is missed by one run and reached by the next, so a coverage run that finds a gap runs its crate
// twice at once and the lines both left are what is kept (`cover.rs`, `run_one`, 534 T32).
// A fresh run (`KARO_RUST_FRESH`) stands on no red, and keeps what it finds. A crate and check keeps the reds of its last contents
// ([`KEEP`]), as its greens are kept, so that an edit tried and taken back finds the red it had.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::stood::KEEP;
use super::{kept_path, Kept, World};
use crate::rustc::cover::Missed;
use crate::rustc::Ran;

// A crate's kept red for one check: its file and this run's key.
#[derive(Clone)]
pub(in crate::rustc) struct Red {
    at: PathBuf,
    key: String,
}

impl Red {
    pub(in crate::rustc) fn new(
        kept: &Kept,
        check: &str,
        manifest: &Path,
        key: String,
    ) -> Option<Self> {
        let at = kept_path(&kept.git_dir, check, manifest)?;
        Some(Red { at, key })
    }

    // The reds kept, oldest first: a line each, `{"key": .., "said": ..}`. A line of another form is none.
    fn reds(&self) -> Vec<Value> {
        let text = std::fs::read_to_string(&self.at).unwrap_or_default();
        text.lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    }

    // What the red kept under this key said.
    fn said(&self, world: &World) -> Option<String> {
        if world.no_reuse {
            return None;
        }
        let red = self.reds().into_iter().find(|r| r["key"] == self.key)?;
        red["said"].as_str().map(str::to_owned)
    }

    // The reds of the other contents, and with them `said` of this one.
    fn write(&self, said: Option<&str>) {
        let mut reds = self.reds();
        reds.retain(|r| r["key"] != self.key);
        reds.extend(said.map(|said| json!({"key": self.key, "said": said})));
        let from = reds.len().saturating_sub(KEEP);
        let lines: Vec<String> = reds[from..].iter().map(|r| format!("{r}\n")).collect();
        let _ = std::fs::create_dir_all(self.at.parent().unwrap_or(&self.at));
        let _ = std::fs::write(&self.at, lines.concat());
    }

    // This content passes: its red goes, and another content's stands.
    pub(in crate::rustc) fn forget(&self) {
        // the most of crates have none
        if self.at.exists() {
            self.write(None);
        }
    }

    // The kept lint red as the run that found it ended.
    pub(in crate::rustc) fn lint(&self, world: &World) -> Option<Ran> {
        let stderr = self.said(world)?;
        let note = "rust-checks: nothing this lint reads has changed - its last red stands, not run again (KARO_RUST_FRESH=1 runs it)\n";
        Some(Ran {
            code: 101,
            stdout: String::new(),
            stderr: stderr + note,
        })
    }

    // A red lint, kept where a diagnostic names its place.
    pub(in crate::rustc) fn keep_lint(&self, ran: &Ran) {
        if ran.code != 0
            && ran
                .stderr
                .lines()
                .any(|l| l.trim_start().starts_with("--> "))
        {
            self.write(Some(&ran.stderr));
        }
    }

    // The kept lines no test reaches.
    pub(in crate::rustc) fn cover(&self, world: &World) -> Option<Missed> {
        serde_json::from_str(&self.said(world)?).ok()
    }

    // Lines no test reaches, kept; line 0 is a run that failed (`cover::missed`), which is not.
    pub(in crate::rustc) fn keep_cover(&self, missed: &Missed) {
        let failed = missed.values().any(|lines| lines.contains(&0));
        if !missed.is_empty() && !failed {
            self.write(Some(&json!(missed).to_string()));
        }
    }
}
