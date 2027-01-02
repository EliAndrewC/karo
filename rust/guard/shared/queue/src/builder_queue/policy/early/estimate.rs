// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
// A HOLD TILL A GUARD SUITE'S ESTIMATE IS MADE (S3801): a new suite needs its lines of [`TSV`] before its hand-in, and the two agents that
// write them are the session's to start (535 T40). Briefed again before that, each builder stops at the same place, till the resumes are
// used up. So the report's ask holds the task in its tree until each suite it names has a line there and the file was written since the
// report: a suite with lines already may be asked for again, for cases of a new kind. A tree no longer the task's waits for nothing.

use std::path::Path;

use serde_json::Value;

// The field of an early move that names the suites asked for, a space between; [`NEW`] stands for all with no line.
pub const ESTIMATE: &str = "estimate";
// The field that names the tree they are asked for in.
pub const TREE: &str = "estimate_in";
// The field that keeps when the report asked, in epoch seconds.
pub const SINCE: &str = "estimate_since";
// What `make expected-suites SUITE=` takes for the suites that have no line.
pub const NEW: &str = "new";

// Where a tree keeps the lines.
const TSV: &str = "tests/hooks/expected-suites.tsv";

// What the move `m` waits for, as its hold is said; none where it asks for no estimate.
pub(super) fn said(m: &Value) -> Option<String> {
    let suites = m[ESTIMATE].as_str()?;
    let tree = m[TREE].as_str().unwrap_or_default();
    Some(format!(
        "till `make expected-suites SUITE=\"{suites}\"` has written its lines in {tree}"
    ))
}

// Whether the move `m`, of the pool under `common`, waits for no estimate: it asked for none, it was made, or its tree is its task's no more.
pub(super) fn made(common: &Path, m: &Value) -> bool {
    let Some(suites) = m[ESTIMATE].as_str() else {
        return true;
    };
    let tree = Path::new(m[TREE].as_str().unwrap_or_default());
    let pool = karo_text::builder_pool::read(common);
    // a lane repair's tree is held for its tasks, its move's name saying the repair after them
    let task = m["task"].as_str().unwrap_or_default();
    let task = task.split(" (repair ").next().unwrap_or_default();
    let held = |t: &karo_text::builder_pool::Tree| t.tree == tree && task == t.holder();
    if !pool.iter().any(held) {
        return true;
    }
    let file = tree.join(TSV);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let lined = |s: &str| text.lines().any(|l| l.split('\t').next() == Some(s));
    let wrote = std::fs::metadata(&file).and_then(|f| f.modified()).ok();
    let wrote = wrote.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    let since = m[SINCE].as_f64().unwrap_or_default();
    wrote.is_some_and(|t| t.as_secs_f64() > since)
        && suites.split_whitespace().all(|s| s == NEW || lined(s))
}

#[cfg(test)]
mod tests;
