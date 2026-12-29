// A closed standalone task's open file put back: taken out of the commit `staging` would take. A task added and closed on `staging`
// since the clone's merge base cancels out there, so a merge that joins the clone's line keeps the clone's open copy beside the closed
// file, and the runner would brief a builder on finished work. Only a copy whose title the closed file has is taken: another task under
// a used id is left for `taken_ids` to stop, so that none is lost.

use std::path::Path;

use super::super::unfinished::{git, lines};
use super::must;

const OPEN_HOME: &str = "specs/open/standalone-tasks";
const CLOSED_HOME: &str = "specs/closed/standalone-tasks";

// The header's `title:` line of `path` at `rev`, none where it holds no such file.
fn title(tree: &Path, rev: &str, path: &str) -> Result<Option<String>, String> {
    let (rc, text) = git(tree, &["show", &format!("{rev}:{path}")])?;
    let line = text.lines().find(|l| l.starts_with("title:"));
    Ok(line.filter(|_| rc == 0).map(str::to_owned))
}

// `to` less each open standalone task file whose closed one stands on `tip` under the same title: a commit of its own on `to` in the
// scratch tree `aside`, and the line that says it; `to` itself and no line where there is none.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.end_verified
pub(super) fn dropped(aside: &Path, tip: &str, to: &str) -> Result<(String, String), String> {
    let closed = must(
        aside,
        &["ls-tree", "--name-only", tip, &format!("{CLOSED_HOME}/")],
    )?;
    let open = must(
        aside,
        &["ls-tree", "--name-only", to, &format!("{OPEN_HOME}/")],
    )?;
    let closed: std::collections::HashSet<String> = lines(&closed).into_iter().collect();
    let mut stale = Vec::new();
    for path in lines(&open) {
        let done = path.replacen(OPEN_HOME, CLOSED_HOME, 1);
        if closed.contains(&done) {
            let was = title(aside, tip, &done)?;
            if was.is_some() && was == title(aside, to, &path)? {
                stale.push(path);
            }
        }
    }
    if stale.is_empty() {
        return Ok((to.to_owned(), String::new()));
    }
    must(aside, &["checkout", "-q", "--detach", to])?;
    let mut rm = vec!["rm", "-q", "--"];
    rm.extend(stale.iter().map(String::as_str));
    must(aside, &rm)?;
    let said = format!(
        "file-staged: the open file of a closed task taken out: {}",
        stale.join(", ")
    );
    must(aside, &["commit", "-q", "-m", &said])?;
    Ok((must(aside, &["rev-parse", "HEAD"])?, format!("{said}\n")))
}
