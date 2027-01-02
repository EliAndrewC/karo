// A PROJECT JUST ADDED, MADE READY FOR ITS FIRST TASK (`make project-add`, `make project-sample`; S3351). Four things stood in the way of
// the first other project's first task and were made by hand: the agent files and instructions a builder is started with, the
// coordinator's tree, the pool that names it, and the lane's tree. The first builder's tree the pool makes itself, as the task is taken.
//
// The agent files and the builder's instructions are the tools' own, so the project holds links to the running build's, one a file, beside
// agents of its own: a name it holds already is left. They are committed on `develop`, where a builder's tree starts, and `staging` takes
// that commit.
//
// What the tools gain after that is linked, and what they lose unlinked, by [`linked_since`], at each move of the running build.
//
// The registry is written last. Its coordinator's entry says that all is made, so a run that was cut short is made whole by the next, and
// a project that has one is left as it is.
// PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool

use std::fmt::Write as _;
use std::path::Path;

use karo_text::builder_pool::{self, Tree};
use karo_text::layout::{Layout, Shape};
use serde_json::json;

use super::{credentials, lock, log_in, text, LAND};

// What is linked: each file of the running build's folders of these names.
const LINKED: [&str; 2] = [".claude/agents", "docs/instructions"];
// What a project says of itself, which nobody else can write for it.
const ITS_OWN: [&str; 2] = [".settings/project/build.toml", ".claude/settings.json"];
// The tenths of a second the registry's turn is waited for before that is said.
// PROCESS: NONE
const TRIES: u32 = 100;

// What is said where git itself did not start.
fn unstarted(e: std::io::Error) -> String {
    format!("git: {e}")
}

// What `git <args>` printed in `dir`.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = crate::git_out(dir, args).map_err(unstarted)?;
    if out.status.success() {
        return Ok(text(&out.stdout));
    }
    let why = [text(&out.stderr), text(&out.stdout)].join(" ");
    Err(format!("git {}: {}", args.join(" "), why.trim()))
}

fn commit_of(dir: &Path, name: &str) -> Option<String> {
    let asked = format!("{name}^{{commit}}");
    git(dir, &["rev-parse", "-q", "--verify", &asked]).ok()
}

// Makes the project in `folder` ready at `now`, its links leading to the running build of the tools' directory `tools`. What was done, or
// what the project lacks that only its owner can give.
//
// # Errors
// The step that failed; the next run goes on from it.
pub fn ready(folder: &Path, tools: &Path, now: &str) -> Result<String, String> {
    // NAMES MAIN: a project's three branches, the two that karo works on made from it
    let [main, develop, staging] = [
        "{branches.main}",
        "{branches.develop}",
        "{branches.staging}",
    ]
    .map(karo_project::text);
    let at = folder.display();
    let common = folder.join(".git");
    let theirs = |b: &str| {
        commit_of(folder, &format!("refs/heads/{b}"))
            .or_else(|| commit_of(folder, &format!("refs/remotes/origin/{b}")))
    };
    let Some(first) = common.is_dir().then(|| theirs(main)).flatten() else {
        return Ok(format!("not ready for a task yet: {at} holds no repository with a commit on `{main}` - put the project's there and run this again\n"));
    };
    if Layout::from_common(&common).shape() == Shape::Layout {
        let made = linked_since(folder, tools)?;
        return Ok(format!("its trees are there already, left as they are; {made} agent files and instructions that the tools gained or lost since linked or unlinked on `{develop}`\n"));
    }
    let source = karo_os::kept_build::link(tools).join("source");
    for branch in [main, develop, staging] {
        let name = format!("refs/heads/{branch}");
        if commit_of(folder, &name).is_none() {
            let from = theirs(branch).unwrap_or_else(|| first.clone());
            git(folder, &["update-ref", &name, &from])?;
        }
    }
    // no branch is held by the checkout, so each can be moved
    git(folder, &["checkout", "-q", "--detach"])?;
    if git(folder, &["check-ignore", "-q", ".worktrees/b1"]).is_err() {
        let info = common.join("info");
        let was = std::fs::read_to_string(info.join("exclude")).unwrap_or_default();
        std::fs::create_dir_all(&info)
            .and_then(|()| std::fs::write(info.join("exclude"), format!("{was}\n.worktrees/\n")))
            .map_err(|e| format!("{}: {e}", info.display()))?;
    }
    let coordinator = folder.join(".worktrees").join(builder_pool::COORDINATOR);
    let land = Layout::moving_in(&common, &coordinator).role_tree(LAND);
    git(folder, &["worktree", "prune"])?;
    for (tree, branch) in [(&coordinator, develop), (&land, main)] {
        if !tree.is_dir() {
            let path = tree.to_string_lossy();
            git(
                folder,
                &["worktree", "add", "-q", "--detach", &path, branch],
            )?;
        }
        credentials::carry(&common, tree);
    }
    let made = linked(&coordinator, &source, (develop, staging))?;
    let _turn = lock(&common, TRIES);
    let mut trees = builder_pool::read_all(&common);
    for (tree, holder) in [
        (&coordinator, builder_pool::COORDINATOR),
        (&land, builder_pool::LANE),
    ] {
        trees.push(Tree {
            tree: tree.clone(),
            feature: String::new(),
            tasks: vec![holder.to_owned()],
            since: now.to_owned(),
        });
        log_in(
            &common,
            &json!({"utc": now, "event": "make", "tree": tree, "detail": holder}),
        );
    }
    builder_pool::write(&common, &trees)?;
    let mut said = format!(
        "ready for its first task: {made} of the tools' agent files and instructions linked on `{develop}`, its coordinator's tree {} and its lane's tree made\n",
        coordinator.display()
    );
    for lacks in ITS_OWN.iter().filter(|f| !coordinator.join(f).is_file()) {
        let _ = writeln!(said, "it has no {lacks}, which says how it is worked: write one, by tests/sample-project/{lacks} in the tools' repository");
    }
    Ok(said)
}

// The links made in `tree`, which stands at `develop`, and committed there, `staging` taking the commit; how many there were to make.
fn linked(tree: &Path, source: &Path, (develop, staging): (&str, &str)) -> Result<usize, String> {
    git(tree, &["reset", "-q", "--hard"])?;
    git(tree, &["checkout", "-q", "--detach", develop])?;
    let mut made: Vec<String> = Vec::new();
    for dir in LINKED {
        let (from, to) = (source.join(dir), tree.join(dir));
        let said = |e: std::io::Error| format!("{}: {e}", from.display());
        let held = std::fs::read_dir(&from).map_err(said)?;
        std::fs::create_dir_all(&to).map_err(said)?;
        for name in held.flatten().map(|f| f.file_name()) {
            if to.join(&name).symlink_metadata().is_err() {
                std::os::unix::fs::symlink(from.join(&name), to.join(&name)).map_err(said)?;
                made.push(format!("{dir}/{}", name.to_string_lossy()));
            }
        }
    }
    if !made.is_empty() {
        let files: Vec<&str> = made.iter().map(String::as_str).collect();
        // whatever the project's own ignore list says of them
        git(tree, &[&["add", "-f", "--"], &files[..]].concat())?;
        let what = "The agents and the builder's instructions of the tools linked: a builder is started by its agent file";
        git(tree, &["commit", "-q", "-m", what])?;
    }
    let head = git(tree, &["rev-parse", "HEAD"])?;
    let heads = |b: &str| format!("refs/heads/{b}");
    // neither branch moves unless both can
    git(tree, &["checkout", "-q", "--detach", staging])?;
    if let Err(why) = git(tree, &["merge", "-q", "--no-edit", &head]) {
        let _ = git(tree, &["merge", "--abort"]);
        return Err(format!("`{staging}` does not take the links: {why}"));
    }
    git(tree, &["update-ref", &heads(staging), "HEAD"])?;
    git(tree, &["update-ref", &heads(develop), &head])?;
    git(tree, &["checkout", "-q", "--detach", develop])?;
    Ok(made.len())
}

mod later;
pub use later::linked_since;

#[cfg(test)]
mod tests;
