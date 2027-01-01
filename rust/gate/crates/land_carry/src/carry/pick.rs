// The carry's one pick: a commit cherry-picked onto the tree's HEAD and committed with its own message and authorship. A clean pick
// first loses the task lines the base holds ([`super::taken::picked`]), a conflict is resolved by the carry's rules
// ([`super::resolve_parts`]) and continued, and an empty pick is skipped; or it says why it stopped, the pick left standing for its
// caller. `make carry` reports it ([`super::carry`]); `make file-staged` replays the clone's own commits onto `staging`'s tip by it
// (`replayed` in `rust/gate/crates/land_filing/src/file_staged/replay.rs`), so the clone's filing is never a merge.

use std::path::Path;

use super::{
    git, keyed, ledger, lines, resolve_parts, skipped_empty, taken, Form, Rules, CONTINUE,
};

// A task filing the tip holds already, which the filing's replay skips whole.
pub use super::taken::filed::{held as filing_held, open_plan_at};

// What one pick came to.
pub enum Picked {
    // Committed (or skipped empty): the paths a rule resolved or a dropped line changed, and the paths that conflicted, none on a
    // clean pick.
    Done {
        kept: Vec<String>,
        conflicted: Vec<String>,
    },
    // Stopped, the pick left standing: what stopped it, and the paths that conflicted.
    Stopped {
        why: Stop,
        conflicted: Vec<String>,
    },
}

// Why a pick stopped.
pub enum Stop {
    // The pick refused to start (a local edit in its way): git's words.
    Refused(String),
    // A conflict no rule resolves: each path with why.
    Unresolved(Vec<String>),
    // Its continue failed: git's words.
    Continue(String),
}

// Whether a pick drops the task lines the base holds ([`super::taken`]). The carry's does. The filing's replay does not, so that a task
// id on a second task line still stops the filing by name (`taken_ids`), and a clone's task is never lost to a hand-in's of the same
// id.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lines {
    Dropped,
    Kept,
}

// `sha` picked onto `root`'s HEAD (the module's doc), `lines_of` whether a task line the base holds is dropped, and `rules` which
// rules its conflicts are given to.
pub fn pick(root: &Path, sha: &str, lines_of: Lines, rules: Rules) -> Result<Picked, String> {
    let sha = &*super::relaid::onto(root, sha, "HEAD")?;
    if lines_of == Lines::Dropped {
        if let Some(kept) = taken::picked(root, sha)? {
            return Ok(Picked::Done {
                kept,
                conflicted: Vec::new(),
            });
        }
    }
    let mut args = vec![
        "-c",
        "core.editor=true",
        "-c",
        keyed::NO_KEYED,
        "-c",
        ledger::NO_UNION,
    ];
    if lines_of == Lines::Kept && holds_never_landed(root, sha)? {
        args.extend(["-c", "merge.renames=false"]);
    }
    args.extend(["cherry-pick", sha]);
    let (rc, out) = git(root, &args)?;
    if rc == 0 {
        return Ok(Picked::Done {
            kept: Vec::new(),
            conflicted: Vec::new(),
        });
    }
    let conflicted = lines(&git(root, &["diff", "--name-only", "--diff-filter=U"])?.1);
    // every change of the pick is in HEAD already, so it is skipped (a pick that keeps its lines meets this here, and not in
    // [`taken::picked`])
    if conflicted.is_empty() && skipped_empty(root)? {
        return Ok(Picked::Done {
            kept: Vec::new(),
            conflicted,
        });
    }
    if conflicted.is_empty() {
        // nothing to resolve and nothing standing: the pick refused to start
        return Ok(Picked::Stopped {
            why: Stop::Refused(lines(&out).join(" | ")),
            conflicted,
        });
    }
    let mut kept =
        match resolve_parts(root, &conflicted, &conflicted, sha, (Form::Commit, rules))?.1 {
            Ok(paths) => paths,
            Err(stops) => {
                return Ok(Picked::Stopped {
                    why: Stop::Unresolved(stops),
                    conflicted,
                })
            }
        };
    // a task line the base holds is not filed again by the resolved pick either
    if lines_of == Lines::Dropped {
        kept.extend(taken::again(root, sha)?);
    }
    let (rc, out) = git(root, &CONTINUE.split(' ').collect::<Vec<_>>())?;
    if rc != 0 && !skipped_empty(root)? {
        return Ok(Picked::Stopped {
            why: Stop::Continue(lines(&out).join(" | ")),
            conflicted,
        });
    }
    Ok(Picked::Done { kept, conflicted })
}

// Whether the parent of `sha` holds a file under `specs/` that never stood on HEAD's line: a draft the filing holds back. It is one
// HEAD lacks, their merge base lacks too, and no commit of HEAD's since that base added. git reads such a file as one HEAD removed,
// pairs it with any similar file HEAD added, and lays the pick's changes there - an edit of the draft into another task's file, and a
// new file of its folder into that file's folder (S3365: F537.T02 to T08 into `specs/open/standalone-tasks/`). So the filing's replay
// picks with rename detection off where one stands; a file that never landed cannot have been moved there.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once
fn holds_never_landed(root: &Path, sha: &str) -> Result<bool, String> {
    let parent = format!("{sha}^");
    let added = |from: &str| -> Result<Vec<String>, String> {
        let args = [
            "diff",
            "--no-renames",
            "--name-only",
            "--diff-filter=A",
            from,
            &parent,
            "--",
            "specs",
        ];
        Ok(lines(&git(root, &args)?.1))
    };
    let mut lacked = added("HEAD")?;
    if lacked.is_empty() {
        return Ok(false);
    }
    let base = git(root, &["merge-base", "HEAD", &parent])?
        .1
        .trim()
        .to_owned();
    let own = added(&base)?;
    lacked.retain(|p| own.contains(p));
    if lacked.is_empty() {
        return Ok(false);
    }
    // one walk for all of them: each path of theirs that a commit of HEAD's added since the base
    let since = format!("{base}..HEAD");
    let mut log = vec![
        "log",
        "--full-history",
        "--no-renames",
        "--diff-merges=first-parent",
        "--diff-filter=A",
        "--name-only",
        "--format=",
        &since,
        "--",
    ];
    log.extend(lacked.iter().map(String::as_str));
    let stood = lines(&git(root, &log)?.1);
    Ok(lacked.iter().any(|p| !stood.contains(p)))
}

#[cfg(test)]
mod tests;
