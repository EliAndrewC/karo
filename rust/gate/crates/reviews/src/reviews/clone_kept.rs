// A tool's own commit on a tree's detached HEAD, kept by ref until `staging` holds it. `make arbiter-ruled`, `make tick`, `make
// task-add` and `make ledger-owed COMMIT=` each commit on the coordinator's tree, and its filing then
// brings the commit onto `staging`. Where that filing is refused, or comes later, the commit stands on no branch, and a hand `git
// checkout --detach refs/heads/staging` in the tree would leave it on nothing. On 2026-12-24 two rulings went that way (526 T37).
//
// So the tool that commits keeps the commit here at once. Every filing from the coordinator's tree or a paperwork tree files what is
// still kept, each commit alone, and drops the ref of what `staging` holds (`land_filing`'s `file_staged/kept_commits.rs`). A ref that
// stands is therefore a commit not filed.

use std::path::Path;
use std::process::Command;

// Where the kept commits stand, each under its full id. Shared by every tree, so a commit outlives the tree it was made in.
pub const PREFIX: &str = "refs/karo/unfiled/";

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept
// Where the git hook `scripts/git-hooks/post-checkout` keeps a commit that a checkout took the coordinator's tree or a paperwork tree
// off while `staging` lacked it. A hand may have left it on purpose, so a filing names it and does not file it.
pub const LEFT: &str = "refs/karo/left/";

// `git -C tree args`: its trimmed stdout where it succeeded.
fn git(tree: &Path, args: &[&str]) -> Option<String> {
    let ran = karo_os::spawn::output(Command::new("git").arg("-C").arg(tree).args(args)).ok()?;
    let out = String::from_utf8_lossy(&ran.stdout).trim().to_owned();
    ran.status.success().then_some(out)
}

// The full id of the commit `rev` names in `tree`.
fn full(tree: &Path, rev: &str) -> Option<String> {
    git(
        tree,
        &["rev-parse", "-q", "--verify", &format!("{rev}^{{commit}}")],
    )
}

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept
// The commit `rev` of `tree` kept: its ref, or none where the repository has no `staging` to file it onto or git could not write it.
#[expect(
    clippy::must_use_candidate,
    reason = "a caller that only keeps the commit has no use for its ref"
)]
pub fn keep(tree: &Path, rev: &str) -> Option<String> {
    full(tree, karo_project::text("refs/heads/{branches.staging}"))?;
    let sha = full(tree, rev)?;
    let name = format!("{PREFIX}{sha}");
    git(tree, &["update-ref", &name, &sha]).map(|_| name)
}

// Whether the ref `name` stands, its commit not yet filed.
#[must_use]
pub fn stands(tree: &Path, name: &str) -> bool {
    full(tree, name).is_some()
}

// The ids of the tools' commits kept, oldest first.
#[must_use]
pub fn every(tree: &Path) -> Vec<String> {
    under(tree, PREFIX)
}

// The ids of the commits kept under `prefix`, [`PREFIX`] or [`LEFT`], oldest first.
#[must_use]
pub fn under(tree: &Path, prefix: &str) -> Vec<String> {
    let out = git(tree, &["for-each-ref", "--format=%(objectname)", prefix]).unwrap_or_default();
    let mut all: Vec<String> = out.lines().map(str::to_owned).collect();
    // each row is laid on the text the one before it left
    all.sort_by_cached_key(|sha| {
        let at = git(tree, &["log", "-1", "--format=%ct", sha]);
        at.and_then(|t| t.parse::<u64>().ok())
    });
    all
}

// The tool's commit `sha` kept no longer.
pub fn let_go(tree: &Path, sha: &str) {
    drop_ref(tree, PREFIX, sha);
}

// The plan and the list of a feature, whose text a filing may roll over into another file: asked for by name alone.
const ROLLED: [&str; 2] = ["plan.md", "tasks.md"];

// The files of the commit `sha` of `tree` that `staging` lacks: no file there, nor one of that name in another folder of `specs/`, where the
// filing may have put a finished task's; or, under `specs/`, one without a line that the commit put in. Asked of a tool's commit after its
// filing, since a filing that holds a directory back ends well with the commit left out (F536.T08, 2026-12-31). None for a commit git
// cannot read, and where the repository has no `staging`.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once
#[must_use]
pub fn lacks(tree: &Path, sha: &str) -> Vec<String> {
    let staging = karo_project::text("refs/heads/{branches.staging}");
    if full(tree, staging).is_none() {
        return Vec::new();
    }
    let list = |args: &[&str]| -> Vec<String> {
        let out = git(tree, args).unwrap_or_default();
        out.lines().map(str::to_owned).collect()
    };
    let text = |rev: &str, path: &str| git(tree, &["show", &format!("{rev}:{path}")]);
    let mut out = list(&[
        "diff",
        "--no-renames",
        "--diff-filter=AM",
        "--name-only",
        &format!("{sha}^"),
        sha,
    ]);
    out.retain(|path| {
        let name = path.rsplit('/').next().unwrap_or_default();
        let there = text(staging, path).or_else(|| {
            let all = list(&[
                "ls-tree",
                "-r",
                "--name-only",
                "--full-tree",
                staging,
                "--",
                "specs",
            ]);
            let at = all.iter().find(|p| p.rsplit('/').next() == Some(name));
            at.filter(|_| !ROLLED.contains(&name))
                .and_then(|p| text(staging, p))
        });
        let Some(there) = there else {
            return true;
        };
        if !path.starts_with("specs/") || ROLLED.contains(&name) {
            return false;
        }
        let was = text(&format!("{sha}^"), path).unwrap_or_default();
        let (was, there): (Vec<&str>, Vec<&str>) = (was.lines().collect(), there.lines().collect());
        let mine = text(sha, path).unwrap_or_default();
        let missing = |l: &str| !l.trim().is_empty() && !was.contains(&l) && !there.contains(&l);
        mine.lines().any(missing)
    });
    out
}

// The commit `sha` kept under `prefix` no longer.
pub fn drop_ref(tree: &Path, prefix: &str, sha: &str) {
    let _ = git(tree, &["update-ref", "-d", &format!("{prefix}{sha}")]);
}

#[cfg(test)]
mod tests;
