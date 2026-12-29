// Until when a step stands, which its row says in `until`: the id of the open task whose closing ends its need, or [`GOOD`]. Once that task
// is closed the row is filed to be taken out, step and all: a step whose need has ended is otherwise paid for, and made faster, by habit.
// PROCESS: BUILDER_STEP_WEIGHED.until_said

use std::path::Path;

use serde_json::Value;

use super::list::{name, out};
use super::should::open;

const GOOD: &str = "for good";

// The task that `r`'s step stood until, where it is no open task of the tree at `root`, and what is to be done of it. A row that says no `until`
// is told of with the rest it lacks.
pub(super) fn ended(root: &Path, r: &Value) -> Option<(String, String)> {
    let until = r["until"].as_str().unwrap_or_default().trim();
    if out(r) || until.is_empty() || until == GOOD || open(root, until) {
        return None;
    }
    let what = format!("{:?} stands until {until:?}, which is no open task: take the step out, and its row with it, or say in \"until\" the open task that ends its need now, or {GOOD:?} and in \"later\" why", name(r));
    Some((until.to_owned(), what))
}
