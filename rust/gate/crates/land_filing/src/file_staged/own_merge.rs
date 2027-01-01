// A tree that merged `staging` in itself, filed where the replay stops ([`merged`]).
//
// The replay (`replay.rs`) leaves out every merge and lays each commit on the tip alone, so a commit whose conflict the tree's own later
// merge has settled stops it again. A tree whose merge holds the tip is taken as it is ([`super::brought`]), but `staging` can move
// before the tree is filed. Its HEAD and the tip then differ only by what `staging` took since that merge, and git's merge of the two has
// that alone to settle: the same merge the stop tells the session to make by hand.
//
// And a tree whose stop `staging` itself answers ([`staging_side`]): each text that stops it is one `staging` held already and has changed
// since, an old copy the tree never moved off.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::tree_edit::Edits;
use super::super::unfinished::{git, lines, merge_tree};
use super::replay::NOT_OWN;
use super::{must, must_raw, on_first_parent_line, reclosed};

// `head` merged onto `tip` as a commit with `tip` its first parent and `subject` its message, and how; none where the replay's stop
// stands: the tree never merged `staging` in, it holds commits of [`NOT_OWN`]'s that `tip` lacks, or the merge has a conflict.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.own_merge_taken
pub(super) fn merged(
    tree: &Path,
    head: &str,
    tip: &str,
    subject: &str,
) -> Result<Option<(String, String)>, String> {
    // where the tree left `staging`: on its own first-parent line, it has merged nothing of `staging`'s since
    let base = must(tree, &["merge-base", head, tip])?;
    if on_first_parent_line(tree, head, &base)? || brings_others(tree, head, tip)? {
        return Ok(None);
    }
    let merge = merge_tree(tree, &[], None, [tip, head])?;
    if merge.rc != 0 {
        return Ok(None);
    }
    let made = must(
        tree,
        &[
            "commit-tree",
            &merge.tree,
            "-p",
            tip,
            "-p",
            head,
            "-m",
            subject,
        ],
    )?;
    let how = "merged, staging's tip kept first: the replay stops on what the clone's own merge of staging settled";
    Ok(Some((made, how.to_owned())))
}

// Whether `head` holds a commit of one of [`NOT_OWN`]'s refs that `tip` lacks, which a merge would bring onto `staging`.
fn brings_others(tree: &Path, head: &str, tip: &str) -> Result<bool, String> {
    let past = |more: &[String]| -> Result<String, String> {
        let not_tip = format!("^{tip}");
        let mut args = vec!["rev-list", "--count", head, &not_tip];
        args.extend(more.iter().map(String::as_str));
        must(tree, &args)
    };
    let mut others = Vec::new();
    for r in *NOT_OWN {
        if git(tree, &["rev-parse", "-q", "--verify", r])?.0 == 0 {
            others.push(format!("^{r}"));
        }
    }
    Ok(past(&[])? != past(&others)?)
}

// What a path holds at a commit, as `git log --raw` writes it: its blob, or this for no file.
const NO_FILE: &str = "0000000000000000000000000000000000000000";

// `head`'s own net change laid on `tip` as one commit, and how, where `staging`'s side is the whole answer to what stops the replay; none
// where it is not. Its side is kept at a path where what `head` has there is what `staging` itself has held since the two parted and has
// changed since, and at the open file of a task that has ended ([`reclosed::ended`]). Every conflict must be at such a path. A clean change
// back to such an old text is kept out the same way, since it would undo `staging`'s later one.
// PROCESS: FILING_REPLAYED_NEVER_MERGED.old_copy_gives_way
pub(super) fn staging_side(
    tree: &Path,
    head: &str,
    tip: &str,
    subject: &str,
) -> Result<Option<(String, String)>, String> {
    if brings_others(tree, head, tip)? {
        return Ok(None);
    }
    let base = must(tree, &["merge-base", head, tip])?;
    // a rename followed would put a text at a path neither side names
    let merge = merge_tree(tree, &["merge.renames=false"], None, [tip, head])?;
    let conflicts: BTreeSet<String> = merge
        .stages
        .lines()
        .filter_map(|l| l.split_once('\t').map(|(_, p)| p.to_owned()))
        .collect();
    let between = |from: &str| -> Result<BTreeSet<String>, String> {
        let args = ["diff", "--no-renames", "--name-only", from, &merge.tree];
        Ok(lines(&must(tree, &args)?).into_iter().collect())
    };
    let mut asked = between(tip)?;
    asked.extend(conflicts.iter().cloned());
    let mut theirs = already_held(tree, [&base, head, tip], &asked)?;
    let ended = reclosed::ended(tree, tip, head, false)?;
    theirs.extend(ended.into_iter().filter(|p| asked.contains(p)));
    if theirs.is_empty() || !conflicts.is_subset(&theirs) {
        return Ok(None);
    }
    let named: Vec<&str> = theirs.iter().map(String::as_str).collect();
    let mut edits = Edits::default();
    edits.out_of(tree, &merge.tree, &named)?;
    edits.put_from(tree, tip, &named)?;
    let made = edits.made(tree, &merge.tree)?;
    let kept = named.join(", ");
    let how = format!("the clone's net change in one commit: the replay stops on texts staging held already and has changed since, so staging's side is kept: {kept}");
    if made == must(tree, &["rev-parse", &format!("{tip}^{{tree}}")])? {
        return Ok(Some((tip.to_owned(), how)));
    }
    let range = format!("{tip}..{head}");
    let own = must(tree, &["log", "--no-merges", "--format=- %h %s", &range])?;
    let msg =
        format!("{subject}\n\nStaging's side kept (S3494): {kept}\nThe clone's commits:\n{own}");
    let args = ["commit-tree", &made, "-p", tip, "-m", &msg];
    Ok(Some((must(tree, &args)?, how)))
}

// Of the paths `asked`, those where `head` has a text, or no file, that a commit of `base..tip` put there: `staging` held it.
fn already_held(
    tree: &Path,
    [base, head, tip]: [&str; 3],
    asked: &BTreeSet<String>,
) -> Result<BTreeSet<String>, String> {
    if asked.is_empty() {
        return Ok(BTreeSet::new()); // git would list every path
    }
    let range = format!("{base}..{tip}");
    let mut args = vec![
        "log",
        "-m",
        "--raw",
        "--no-abbrev",
        "--no-renames",
        "--format=",
        &range,
        "--",
    ];
    args.extend(asked.iter().map(String::as_str));
    // `:<mode> <mode> <blob before> <blob after> <letter>\t<path>`
    let log = must(tree, &args)?;
    let put: BTreeSet<(&str, &str)> = log
        .lines()
        .filter_map(|l| {
            let (what, path) = l.split_once('\t')?;
            Some((path, what.split(' ').nth(3)?))
        })
        .collect();
    let mut args = vec!["ls-tree", "-r", "-z", "--full-tree", head, "--"];
    args.extend(asked.iter().map(String::as_str));
    let has = must_raw(tree, &args)?;
    let mine: BTreeSet<(&str, &str)> = has
        .split('\0')
        .filter_map(|l| {
            let (what, path) = l.split_once('\t')?;
            Some((path, what.split(' ').nth(2)?))
        })
        .collect();
    let at = |path: &str| {
        let found = mine.iter().find(|(p, _)| *p == path);
        found.map_or(NO_FILE, |(_, blob)| *blob)
    };
    let held = |p: &&String| put.contains(&(p.as_str(), at(p)));
    Ok(asked.iter().filter(held).cloned().collect())
}
