// The last step of `make promotion-fix`: `develop`, moved onto the fixed tree, taken into `staging` by the builder who fixed it.
//
// 1. The command calls [`merged`] once `develop` is moved, and again each time it is run after that, no check run. A mark in the tree's git
//    directory, written before anything else, says which commit is still to be taken.
// 2. `staging` is moved to `develop` where nothing landed there meanwhile, so that the next promotion finds nothing to do; else
//    `develop` is merged onto its tip by the rules of a taking of main (`take_main::merge_as`). A lost swap is made again, [`TAKE_TRIES`]
//    times at most, and what landed stays on `staging` for the next promotion.
// 3. A conflict is left in the tree, the repair open, exit [`OWED`]. The builder resolves it and runs the command again: the
//    resolution is committed as the merge, and where `staging` moved meanwhile that commit is what the next merge takes.
// 4. Once `staging` holds `develop`, and not before, the repair is answered and the tree freed (`Found::promoted`).
//
// The mark is not a fix-up's (`stopped_merge.rs`): that merge is put back at the tree's release and left to the taking of main, where
// this one's half-made resolution is work, kept for the builder who comes next in the tree.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_gate_land_base::branches::{self, short, Swap, STAGING};
use karo_gate_land_base::must;
use karo_gate_land_base::unfinished::{git, git_dir};
use karo_gate_land_carry::keep;
use karo_gate_land_carry::take_main::{merge_as, Sides, TAKE_TRIES};
use karo_gate_task_brief::builder_done::Found;
use karo_gate_task_tree::builder_tree::stopped_merge::OWED;

// The mark's file: the repair, `develop`'s commit, and the commit to take, which is `develop`'s or a resolution that holds it.
const MARK: &str = "karo-promotion-merge";
// The file of the tree's git directory that a resolution's message is written to.
const MESSAGE: &str = "karo-promotion-message";

// What the taking came to.
enum End {
    // `staging` holds the commit.
    Held,
    // Not made, and why.
    Not(String),
    // Left in the tree, these files in conflict.
    Stopped(Vec<String>),
}

fn io<T>(done: std::io::Result<T>) -> Result<T, String> {
    done.map_err(|e| e.to_string())
}

// Whether `rev`'s history holds `commit`.
fn holds(tree: &Path, rev: &str, commit: &str) -> Result<bool, String> {
    Ok(git(tree, &["merge-base", "--is-ancestor", commit, rev])?.0 == 0)
}

// The mark of `fix`'s own repair: `develop`'s commit and the commit to take. Another repair's, left by an earlier holder, is none.
fn marked(fix: &Found) -> Option<[String; 2]> {
    let text = std::fs::read_to_string(git_dir(fix.tree()).ok()?.join(MARK)).ok()?;
    let mut words = text.split_whitespace().map(str::to_owned);
    let repair = words.next();
    repair.filter(|r| Some(r) == fix.repair().as_ref())?;
    Some([words.next()?, words.next()?])
}

// The mark written, `taken` the commit to take; its file.
fn mark(fix: &Found, tree: &Path, develop: &str, taken: &str) -> Result<PathBuf, String> {
    let (file, repair) = (git_dir(tree)?.join(MARK), fix.repair().unwrap_or_default());
    io(std::fs::write(
        &file,
        format!("{repair} {develop} {taken}\n"),
    ))?;
    Ok(file)
}

fn subject(taken: &str, tip: &str) -> String {
    let [taken, tip] = [taken, tip].map(short);
    format!("take develop: the fixed promotion {taken} merged into staging {tip}")
}

// `taken` put into `staging` (the file's opening, 2 and 3).
fn taking(tree: &Path, taken: &str) -> Result<End, String> {
    let sides = Sides {
        taken: "the fixed promotion",
        onto: karo_project::text("{branches.staging}"),
        way_on: "",
    };
    for _ in 0..TAKE_TRIES {
        let Some(tip) = branches::tip(tree, *STAGING)? else {
            return Ok(End::Not(format!(
                "{STAGING} does not exist",
                STAGING = *STAGING
            )));
        };
        if holds(tree, &tip, taken)? {
            return Ok(End::Held);
        }
        let to = if holds(tree, taken, &tip)? {
            taken.to_owned()
        } else {
            match merge_as(tree, taken, &tip, &subject(taken, &tip), sides)? {
                Ok((to, _)) => to,
                // the tree is back at the tip: the same merge again, its conflict kept
                Err(stops) => {
                    let (left, _) = keep::merge(tree, taken)?;
                    let not = End::Not(stops.join("; "));
                    let left = Some(left).filter(|l| !l.is_empty());
                    return Ok(left.map_or(not, End::Stopped));
                }
            }
        };
        if branches::advance(tree, *STAGING, &to, &tip)? == Swap::Moved {
            return Ok(End::Held);
        }
    }
    let why = format!("staging moved under each of {TAKE_TRIES} merges");
    Ok(End::Not(why))
}

// What the command run again takes, `taken` the mark's: the builder's resolution, committed here or by hand, or `taken` once more where
// the merge was undone or never made. The refusal where the tree is not fit for its commit.
fn resolved(fix: &Found, tree: &Path, taken: String) -> Result<Result<String, String>, String> {
    let head = must(tree, &["rev-parse", "HEAD"])?;
    let standing = git_dir(tree)?.join("MERGE_HEAD");
    let clean = must(tree, &["status", "--porcelain"])?.is_empty();
    if clean && !standing.exists() {
        if holds(tree, &head, &taken)? {
            return Ok(Ok(head));
        }
        if holds(tree, &taken, &head)? || holds(tree, *STAGING, &head)? {
            return Ok(Ok(taken));
        }
    }
    if !holds(tree, *STAGING, &head)? {
        let at = tree.display();
        return Ok(Err(format!("{at}'s HEAD {} is a commit made by hand that lacks {}, which staging is owed. Put its work back uncommitted on staging's commit it stands on (git -C {at} reset -q --soft <that commit>), then run it again: {}", short(&head), short(&taken), command(fix))));
    }
    // edits with no such merge in progress, an aborted one's say: committed as the merge they would drop the fix unseen
    let merging = std::fs::read_to_string(&standing).unwrap_or_default();
    if merging.trim() != taken {
        let (at, owed) = (tree.display(), short(&taken));
        return Ok(Err(format!("{at} holds uncommitted work, and git has no merge of {owed} in progress there, which staging is owed. Where that work is the whole resolution, the fix in it: echo {taken} > {}. Else keep a copy of it outside the tree, git -C {at} reset -q --hard and delete each file git status still names, and the merge is made again. Then run it again: {}", standing.display(), command(fix))));
    }
    // the tree's own refusals ask for no merge in progress; what is committed is that merge
    let _ = std::fs::remove_file(&standing);
    let unfit = (!clean).then(|| fix.unfit()).flatten();
    io(std::fs::write(&standing, format!("{taken}\n")))?;
    if let Some(why) = unfit {
        let why = why.replace(&fix.command(), &command(fix));
        return Ok(Err(why.replacen("builder-done: ", "", 1)));
    }
    let message = git_dir(tree)?.join(MESSAGE);
    let text = format!(
        "{}, its conflict resolved\n\n{}",
        subject(&taken, &head),
        fix.message()
    );
    io(std::fs::write(&message, text))?;
    must(tree, &["add", "-A"])?;
    must(tree, &["commit", "-q", "-F", &message.to_string_lossy()])?;
    must(tree, &["rev-parse", "HEAD"]).map(Ok)
}

// The command as the builder ran it.
fn command(fix: &Found) -> String {
    let own = fix.command();
    let msg = own.split_once(" MSG=").map_or("", |(_, msg)| msg);
    format!("make promotion-fix MSG={msg}")
}

fn said(why: &str, code: i32) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("promotion-fix: {why}\n"),
        code,
    }
}

// `develop`, the commit that branch was moved to, merged into `staging` from the builder's clean `tree` or from the conflict an
// earlier run left there; the repair then answered and the tree freed. Exit 0 done, [`OWED`] a conflict left for the builder, 1
// `staging` not moved, 2 the resolution refused; the last three leave the repair open, and the same command goes on.
//
// # Errors
//
// Git, or a file of the tree's git directory, that failed: the same command goes on from there too.
// PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.promotion_fix_taken_back
pub fn merged(fix: &Found, tree: &Path, develop: &str) -> Result<Reply, String> {
    let taken = match marked(fix).filter(|[d, _]| d == develop) {
        None => develop.to_owned(),
        Some([_, taken]) => match resolved(fix, tree, taken)? {
            Ok(taken) => taken,
            Err(why) => return Ok(said(why.trim_end(), 2)),
        },
    };
    let file = mark(fix, tree, develop, &taken)?;
    let (at, again) = (tree.display(), command(fix));
    match taking(tree, &taken).unwrap_or_else(End::Not) {
        End::Stopped(paths) => {
            fix.conflicted(&paths);
            Ok(said(&format!("develop holds the fixed promotion ({}). ONE STEP IS LEFT: its merge into staging stops in conflict, left in {at}: {} - resolve each by hand and `git -C {at} add -- <path>`, then run the same command again, which runs no check: {again}", short(develop), paths.join(", ")), OWED))
        }
        End::Not(why) => Ok(said(&format!("develop holds the fixed promotion ({}), but staging does NOT hold it yet ({why}) - run the same command again, which runs no check: {again}", short(develop)), 1)),
        End::Held => {
            let by_hand = Some(taken.as_str()).filter(|t| *t != develop);
            let mut reply = fix.promoted(develop, by_hand);
            // last: a run cut before it finds the resolution again, and says it again
            io(std::fs::remove_file(file))?;
            let in_staging = format!("promotion-fix: staging holds develop's {}\n", short(develop));
            reply.stdout.insert_str(0, &in_staging);
            Ok(reply)
        }
    }
}

#[cfg(test)]
mod tests;
