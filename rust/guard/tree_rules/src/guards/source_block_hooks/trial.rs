// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
//
// A `sed` or a `perl` tried on a copy, so that a shell's edit of a file holding a block is judged by what it leaves of the block, as an
// Edit is. What `karo_tree_walk::tree::edits` cannot read whole is not tried, nor a file that anything else in the command may change.

use std::time::Duration;

use karo_os::tempdir::TempDir;
use karo_os::tool::{ask_within, Said};
use karo_text::spelled::name_of;
use karo_tree_walk::tree::{edits, walk_judged, Edit};

use super::{blocks, lost, named, text_of};

// How long a try may take: one takes a few ms, and a script that never ends is stopped here.
// PROCESS: NONE (a guard against a script that loops, GUESS)
const LIMIT: Duration = Duration::from_secs(5);

// The git commands that bring no text into a file of the tree.
const STILL: [&str; 12] = [
    "add",
    "branch",
    "commit",
    "diff",
    "fetch",
    "grep",
    "log",
    "ls-files",
    "push",
    "rev-parse",
    "show",
    "status",
];

// The ops a `perl` may not hold: with them masked perl compiles no program that starts another, touches a file by name or reads code, so a
// form that `edits` takes for plain text and is not runs nothing.
// PROCESS: NONE (what perl calls the kinds of its ops, no rule's setting)
const MASK: &str = "-M-ops=:subprocess,:filesys_open,:filesys_write,:filesys_read,:sys_db,:others,:ownprocess,:dangerous,\
:still_to_be_decided,require,dofile,entereval";

// What `tool` with `args` makes of `text`; None where it fails. `sed` runs with `--sandbox`, which refuses its commands that run a program or
// touch another file, and `perl` under [`MASK`].
pub(super) fn tried(tool: &str, args: &[String], text: &str) -> Option<String> {
    let dir = TempDir::new("source-block-try");
    std::fs::write(dir.path().join("f"), text).ok()?;
    let mut words = if tool == "sed" {
        vec!["--sandbox"]
    } else {
        Vec::new()
    };
    words.extend(args.iter().map(String::as_str));
    if tool == "perl" {
        // after the edit's own switches: `-Mutf8` is itself a `require`
        words.push(MASK);
    }
    words.extend(["--", "f"]);
    Some(ask_within(dir.path(), tool, &words, LIMIT))
        .filter(Said::ok)
        .map(|s| s.out)
}

// Whether every write of `path` by `cmd` is an edit that leaves each block of it whole, each alone and all in their order.
pub(super) fn kept_by_edits(path: &str, cmd: &str, cwd: &str, home: &str) -> bool {
    let walk = walk_judged(cmd, Some(cwd).filter(|c| !c.is_empty()), "", home);
    let writes = walk.targets.iter().filter(|t| t.how != "read");
    let mut count = 0;
    for t in writes {
        if t.program.is_some() {
            return false;
        }
        if t.path
            .as_deref()
            .is_some_and(|p| named(p).iter().any(|f| f == path))
        {
            let tool = t.head.split_whitespace().next().map(name_of);
            if t.redirect || !matches!(tool, Some("sed" | "perl")) {
                return false;
            }
            count += 1;
        }
    }
    let over: Vec<Edit> = edits(cmd)
        .into_iter()
        .filter(|e| e.in_place && may_name(e, path))
        .collect();
    let still = walk.gits.iter().all(|g| STILL.contains(&g.sub.as_str()));
    // what `PERL5OPT` and `PERL5LIB` add to a `perl` is not in the try
    if count == 0 || count > over.len() || !still || cmd.contains("PERL5") {
        return false;
    }
    let Some(disk) = text_of(path).filter(|t| !blocks(t).is_empty()) else {
        return false;
    };
    let mut all = disk.clone();
    over.iter().all(|e| {
        let Some(args) = &e.args else {
            return false;
        };
        let keeps = |from: &str| {
            let made = tried(&e.tool, args, from);
            made.filter(|made| lost(&disk, made) == 0)
        };
        // two edits of files of one name are told apart by neither, so each is tried alone too
        let alone = keeps(&disk).is_some();
        let next = keeps(&all);
        let whole = next.is_some();
        all = next.unwrap_or_default();
        alone && whole
    })
}

// Whether `e` may edit `path`: a file it names has the same name, or is not known from the command's words.
fn may_name(e: &Edit, path: &str) -> bool {
    e.files.iter().any(|f| {
        f.as_deref()
            .is_none_or(|f| f.contains(['*', '?', '[']) || name_of(f) == name_of(path))
    }) || e.args.is_none()
}

#[cfg(test)]
mod tests;
