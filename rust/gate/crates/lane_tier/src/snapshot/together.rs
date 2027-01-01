// The checks that can compile, started together, so that the run takes as long as its longest check and not as long as all of them.
//
// - Each writes to a file of its own, since what one check said, and the exit its output is judged by, are read from its part of the
//   attempt's file (`timed_by`, `leftover.rs`, `listed.rs`). The crates' tests write to the attempt's file itself, which is looked at
//   while they run (`asked.rs`). The others' files are put at its end once all have ended, in the checks' order, and removed.
// - None waits for another's result: a red one never ended the run before, so none is run in vain.
// - [`TOGETHER`] on a check's entry of the `run` line says that it ran so. The reports lay its time by it.
//
// With `check-tier-together` off ([`Tier::together`] none), or one check alone, they run in turn.
// PROCESS: CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion

use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{json, Value};

use super::{append_to, asked, timed, timed_by, unrefused, untested, Tier};

// What an entry of a `run` line's `checks` holds where the check ran beside another.
const TOGETHER: &str = "together";

// The checks `targets`, as they are asked of `make`, run in `tree`: each one's exit and entry, in their order.
pub(crate) fn run(t: &Tier, tree: &Path, targets: &[String], attempt: &Path) -> Vec<(i32, Value)> {
    let Some(make) = t.together.filter(|_| targets.len() > 1) else {
        let each = targets.iter().map(|c| timed(t, tree, c, attempt));
        return each.collect();
    };
    let tests = targets.iter().position(|c| untested::tests(c)).unwrap_or(0);
    let files: Vec<PathBuf> = (0..targets.len())
        .map(|n| own(attempt, &targets[n], n == tests))
        .collect();
    for (target, file) in targets.iter().zip(&files).filter(|(_, f)| *f != attempt) {
        let said = format!(
            "== make {target} runs beside what follows; until it ends its output is in {} ==\n",
            file.display()
        );
        let _ = append_to(attempt, &said);
        let _ = std::fs::write(file, "");
    }
    super::given_back(t.common);
    let common = t.common;
    let one = |target: &str, file: &Path| {
        let (exit, mut said, _) = timed_by(target, file, &|| {
            let began = Instant::now();
            let exit = unrefused(common, target, file, &|| make(tree, target, file));
            (exit, asked::minutes(began))
        });
        said[TOGETHER] = json!(true);
        (exit, said)
    };
    let all = std::thread::scope(|s| {
        let started: Vec<_> = targets
            .iter()
            .zip(&files)
            .map(|(target, file)| s.spawn(|| one(target, file)))
            .collect();
        // a check whose thread broke off judged nothing, as a make that cannot start
        let ended = started.into_iter().zip(targets).map(|(one, target)| {
            one.join()
                .unwrap_or_else(|_| (-1, json!({"target": target, "code": -1, "minutes": 0.0})))
        });
        ended.collect()
    });
    for file in files.iter().filter(|f| *f != attempt) {
        // its file stays where its words could not be put with the others
        if append_to(attempt, &untested::output(file, 0)).is_ok() {
            let _ = std::fs::remove_file(file);
        }
    }
    all
}

// The file that `target` writes to: the attempt's own where it is the one looked at, else one beside it named by the check.
fn own(attempt: &Path, target: &str, looked_at: bool) -> PathBuf {
    if looked_at {
        return attempt.to_path_buf();
    }
    let stem = attempt.file_stem().unwrap_or_default().to_string_lossy();
    attempt.with_file_name(format!("{stem}-{}.log", super::order::name(target)))
}
