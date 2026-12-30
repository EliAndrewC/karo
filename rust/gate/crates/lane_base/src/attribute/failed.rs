// The failed tests of a run of the crates' tests (`rust-changed`, `rust-test`), by crate and name. The correctness tier promotes a batch
// where every failure passed when it was asked once more (`rust/gate/crates/lane_tier/src/snapshot/asked.rs`), so nothing may be missed
// here: an output is read whole or not at all.
//
// It is whole where each crate it says failed is one that failed its tests, the runner's own count of them is theirs, and each names as
// many failed tests as its result counts. A crate that did not build, a run that died and a message that looks like a result
// each break one of these.

use super::plain;

// What the runner writes before each of its own lines.
const OURS: &str = "rust-checks: ";
// What it writes between a crate's step and the crate.
const ON: &str = " FAILED on ";
// The end of a red crate's output.
const KEPT: &str = "the red run's output is kept: ";
// Its count of the red crates, and the step they failed.
const COUNT: &str = " crate(s) failed ";
const TEST: &str = "test";
// The step whose red is reported and holds no batch (the correctness tier's `REPORTED_STEPS`), so none of the failures.
const LINT: &str = "lint";
// The harness's own: the head of the messages and of the names, a name's indent, and the result.
const FAILURES: &str = "failures:";
const NAME: &str = "    ";
const RESULT: &str = "test result: FAILED. ";

// A failed test: its crate's directory and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub dir: String,
    pub name: String,
}

// The failed tests of `output`; none where it cannot be read whole (the module's doc).
#[must_use]
pub fn failed(output: &str) -> Option<Vec<Failed>> {
    let text = plain(output);
    let mut crates: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut counted = 0;
    let mut within = false;
    for line in text.lines() {
        let own = line.strip_prefix(OURS).unwrap_or_default();
        if let Some((step, dir)) = own.split_once(ON) {
            within = step == TEST;
            if within {
                crates.push((dir.trim(), Vec::new()));
            } else if step != LINT {
                return None;
            }
        } else if let Some((count, step)) = own.split_once(COUNT) {
            within = false;
            if step.starts_with(TEST) {
                counted += count.parse::<usize>().ok()?;
            } else if !step.starts_with(LINT) {
                return None;
            }
        } else if own.starts_with(KEPT) {
            within = false;
        } else if let Some((_, lines)) = crates.last_mut().filter(|_| within) {
            lines.push(line);
        }
    }
    if crates.is_empty() || counted != crates.len() {
        return None;
    }
    let read = crates.iter().map(|(dir, lines)| of_crate(dir, lines));
    read.collect::<Option<Vec<_>>>().map(|all| all.concat())
}

// The failed tests of the crate `dir`, whose output is `lines`; none where they are not as many as its results count.
fn of_crate(dir: &str, lines: &[&str]) -> Option<Vec<Failed>> {
    let mut names: Vec<&str> = Vec::new();
    let mut count = 0;
    // whether the names are being read
    let mut listed = false;
    for line in lines {
        if line.starts_with("---- ") && line.ends_with(" stdout ----") {
            listed = false;
        } else if *line == FAILURES {
            listed = true;
        } else if let Some(result) = line.strip_prefix(RESULT) {
            let failed = result.split("; ").find_map(|p| p.strip_suffix(" failed"));
            count += failed?.parse::<usize>().ok()?;
            listed = false;
        } else if let Some(name) = line.strip_prefix(NAME).filter(|_| listed) {
            names.push(name);
        }
    }
    let failed = |name: &&str| Failed {
        dir: dir.to_owned(),
        name: (*name).to_owned(),
    };
    (count > 0 && names.len() == count).then(|| names.iter().map(failed).collect())
}

#[cfg(test)]
mod tests;
