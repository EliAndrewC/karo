// WHERE THE FORMATTER STARTED, noted by the two places that start it, each `cargo fmt` (`cargo_call`) and each rustfmt over a file's text
// (`fmtfile.rs`'s `rustfmt`), and by no caller. The next `Phase` line whose span holds a start bears the mark `formatter`, whatever its step is
// called: `asked` where it only said whether files are formatted, `wrote` where it may have formatted them. `make format-repeats` knows a run
// by it. A start that no line's span held has a line of its own at the command's end (`phase::left_format`).
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use serde_json::{json, Value};

// The starts that no line bears yet: when, and whether it only asked.
#[derive(Clone, Default)]
pub(super) struct Formats(Arc<Mutex<Vec<(SystemTime, bool)>>>);

impl Formats {
    fn held(&self) -> MutexGuard<'_, Vec<(SystemTime, bool)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn starts(&self, asked: bool) {
        self.held().push((SystemTime::now(), asked));
    }

    // When the first of them was.
    pub(super) fn first(&self) -> Option<SystemTime> {
        self.held().iter().map(|s| s.0).min()
    }

    // The mark of a line that began at `began` and is written now, its starts borne from here on; none where no start was in its span.
    pub(super) fn mark(&self, began: SystemTime) -> Option<(String, Value)> {
        let mut all = self.held();
        let (own, rest): (Vec<_>, Vec<_>) = all.drain(..).partition(|s| s.0 >= began);
        *all = rest;
        let asked = own.iter().all(|s| s.1);
        let did = if asked { "asked" } else { "wrote" };
        (!own.is_empty()).then(|| ("formatter".to_owned(), json!(did)))
    }
}
