// A FILE OF THE PROJECT AS IT NOW STANDS, whichever commit the tree it is asked of was left at. The tree of a project no session works in is
// moved by nobody, so a setting changed on `staging` is not in it; and a session's own tree holds changes that no branch has yet.
//
// THE TREE'S OWN TEXT STANDS WHERE THE TREE CHANGED IT. It is behind only where its text is one that `staging` held since the tree's commit
// and has replaced: one `git log` of the file tells, which costs 10 to 80 ms some 500 commits behind (2027-01-01).
// PROCESS: TASK_TICK_BRANCH.waits_read_develop

use std::path::Path;

use crate::tool::command;
use karo_text::names::STAGING;

// The id git gives a file that is not there.
const NONE: &str = "0000000000000000000000000000000000000000";

// What `git <args>` prints in the tree `root`; None where it failed.
#[must_use]
pub fn git(root: &Path, args: &[&str]) -> Option<String> {
    let said = crate::spawn::output(command("git").arg("-C").arg(root).args(args)).ok()?;
    let text = || String::from_utf8_lossy(&said.stdout).into_owned();
    said.status.success().then(text)
}

// The text of the file `rel` of the tree at `root`, the project's newest: the tree's own, or `staging`'s where the tree is behind it. None
// where that one has no such file. A git that fails leaves the tree's own.
#[must_use]
pub fn text(root: &Path, rel: &str) -> Option<String> {
    let own = std::fs::read_to_string(root.join(rel)).ok();
    if !root.join(".git").exists() || !crate::work_base::tiered(root) {
        return own;
    }
    let tip = crate::ref_tips::pinned(root, *STAGING);
    let id = own.as_ref().map_or_else(|| NONE.to_owned(), |t| id_of(t));
    // the tree's own text is `staging`'s too: no commit between says otherwise. Asked where a git is kept for it, else the `log` is as cheap
    if crate::ref_tips::standing()
        && crate::objects::id(root, &format!("{tip}:{rel}")) == Some(id.clone())
    {
        return own;
    }
    let since = format!("HEAD..{tip}");
    // each commit's line of the file: `:<mode> <mode> <id before> <id after> <status><tab><path>`, a merge's against each parent
    let log = ["log", "-m", "--raw", "--no-abbrev", "--no-renames"];
    let held = git(
        root,
        &[&log[..], &["--format=", &since, "--", rel]].concat(),
    );
    let held = held.unwrap_or_default();
    if !held.split_whitespace().any(|w| w == id) {
        return own;
    }
    let gone = git(root, &["ls-tree", &tip, "--", rel]).is_some_and(|l| l.is_empty());
    git(root, &["cat-file", "blob", &format!("{tip}:{rel}")]).or(own.filter(|_| !gone))
}

// The id git gives a file of the text `text`.
fn id_of(text: &str) -> String {
    crate::sha1::hex(format!("blob {}\0{text}", text.len()).as_bytes())
}

#[cfg(test)]
mod tests;
