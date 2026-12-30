// A snapshot that closes a feature without paying what closing owes: its report, a carried measurement, its implementation check, an
// open arbiter tooling fix. A task may turn a feature's status line to a closing word, and writing that line runs no command that
// would ask. Unasked here, the push of `develop` to main would be the first to refuse it, with everything on `develop` held behind it.
//
// Once a snapshot, each feature directory that reads closed there and did not at `develop` is asked ([`turned`], the push's own
// judgment). Where one owes, the snapshot is held red ([`CLOSES`]), its output naming the feature, the change that closed it and the
// reasons, and is given to the one builder of a red (`whole.rs`).
// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks

use std::path::Path;

use karo_gate_land_base::branches::short;
use karo_gate_land_filing::file_staged::turned;

use super::append_to;
use crate::tier::CLOSES;

// Each feature `chain` (the commits of `d`..`s`, oldest first) closes that owes, with its change and the push's reasons. A check that
// cannot answer is one more, and never clears.
pub(super) fn owing(tree: &Path, d: &str, s: &str, chain: &[String]) -> Vec<String> {
    match turned(tree, d, s, chain) {
        Ok(found) => found
            .iter()
            .map(|f| {
                let subject = crate::git::git(tree, &["log", "-1", "--format=%s", &f.change])
                    .unwrap_or_default();
                format!(
                    "{} closed by {} ({}): {}",
                    f.dir,
                    short(&f.change),
                    subject.trim(),
                    f.reasons.join("; ")
                )
            })
            .collect(),
        Err(why) => vec![format!("what closing owes could not be asked: {why}")],
    }
}

// `owing` written to the attempt under its heading.
pub(super) fn noted(attempt: &Path, owing: &[String]) -> Result<(), String> {
    append_to(attempt, &format!("== {CLOSES} ==\n{}\n", owing.join("\n")))
}
