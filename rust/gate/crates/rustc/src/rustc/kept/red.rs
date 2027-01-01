// PROCESS: EXPENSIVE_RUN_NOT_REPEATED.red_stands_unchanged
//
// A RED KEPT WHILE NOTHING IT READ HAS CHANGED (534 T20): a retry with nothing changed worked every red crate out again. Two reds
// are kept: a lint red that names a place in a source, which stands at once, and the lines no test reaches in coverage runs whose
// tests all passed, which stand once two runs left the same ones, since a line only a chance branch misses is reached by another run. A failed build that names no place, a failed test and a failed report may be the machine's, and run again.
// A fresh run (`KARO_RUST_FRESH`) stands on no red, and keeps what it finds. One red is kept a crate and check, the last.

use std::path::{Path, PathBuf};

use super::{kept_path, Kept, World};
use crate::rustc::cover::Missed;
use crate::rustc::Ran;

// What a coverage red two runs agree on opens with.
const TWICE: &str = "twice\n";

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

    // What the red kept under this key said.
    fn said(&self, world: &World) -> Option<String> {
        if world.no_reuse {
            return None;
        }
        let text = std::fs::read_to_string(&self.at).ok()?;
        let (key, said) = text.split_once('\n')?;
        (key == self.key).then(|| said.to_owned())
    }

    fn write(&self, said: &str) {
        let _ = std::fs::create_dir_all(self.at.parent().unwrap_or(&self.at));
        let _ = std::fs::write(&self.at, format!("{}\n{said}", self.key));
    }

    pub(in crate::rustc) fn forget(&self) {
        // one that was never kept is not there
        let _ = std::fs::remove_file(&self.at);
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
            self.write(&ran.stderr);
        }
    }

    // The kept lines no test reaches, where two runs left them.
    pub(in crate::rustc) fn cover(&self, world: &World) -> Option<Missed> {
        serde_json::from_str(self.said(world)?.strip_prefix(TWICE)?).ok()
    }

    // Lines no test reaches, kept; line 0 is a run that failed (`cover::missed`), which is not.
    pub(in crate::rustc) fn keep_cover(&self, missed: &Missed) {
        let failed = missed.values().any(|lines| lines.contains(&0));
        if let Ok(said) = serde_json::to_string(missed) {
            if !missed.is_empty() && !failed {
                // what the last run over this key left, a fresh run's too
                let before = std::fs::read_to_string(&self.at).unwrap_or_default();
                let again =
                    before.starts_with(&format!("{}\n", self.key)) && before.ends_with(&said);
                let mark = if again { TWICE } else { "once\n" };
                self.write(&format!("{mark}{said}"));
            }
        }
    }
}
