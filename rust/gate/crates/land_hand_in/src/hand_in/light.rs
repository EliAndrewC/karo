// A light builder's hand-in takes documents, comments and deletions alone, the research record a document too: its tree compiled nothing, so a change of code there was
// checked by nobody. A deletion of code is taken where the commit's message says why it is safe and no code still names a file that is
// gone (`karo_gate_comments::comment_form::deletes`); promotion tests it, and a red there ejects it. This is asked of every hand-in from a tree named `light<N>`, a repair's too, by the rule `make
// builder-checks` has for a comment-only delta (`karo_gate_comments::comment_form::only`). Anything else is refused and turned back: the
// work is kept at a ref, the tree freed, and the task is a Rust builder's from then on, whose tree starts with that work (the task
// crate's `builder_tree/back.rs`).
//
// A report's template is a document too, and no crate's test reads it: the report's own check is run here on each that the work changes.
//
// While a path stands unmerged, as after a hand-in that stopped on a conflict, nothing is judged: the resume answers that first,
// and its next run is judged against the base the work then stands on (`only::work_base`, which `make builder-checks` reads too).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use karo_gate_comments::comment_form::deletes;
use karo_gate_comments::comment_form::only::{more_than, work_base};
use karo_gate_core::Reply;
use karo_gate_task_brief::builder_done::Found;
use karo_text::{builder_pool, report_templates};

use super::super::unfinished::{git, git_dir, lines};
use super::{must, said, scratch_ref, FILES};

// What `run`, the run of `check`, said; a run that cannot start is told by the check's name.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests
pub(super) fn ran(check: &str, run: &mut Command) -> Result<std::process::Output, String> {
    karo_os::spawn::output(run).map_err(|why| format!("{check}: {why}"))
}

// The refusal of a hand-in of `files` from `tree` where the check of a report's template among them finds it wrong; none where each reads. The
// work stays in the tree. The check runs by the tools already built, since nothing compiles in a light tree.
// PROCESS: REPORT_TO_GM_READS_ALONE.reworded_without_build
fn unread(tree: &Path, files: &[String]) -> Result<Option<Reply>, String> {
    let stand = files.iter().filter(|f| tree.join(f).is_file());
    let checks: BTreeSet<String> = stand.flat_map(|f| report_templates::checks(f)).collect();
    let mut faults = String::new();
    for check in &checks {
        let mut run = Command::new("make");
        run.args(check.split(' ').skip(1)).current_dir(tree);
        run.env("KARO_GATE_AS_BUILT", "1");
        // the words of the make that this hand-in runs in are not the check's
        for own in ["MAKEFLAGS", "MFLAGS", "MAKEOVERRIDES", "MAKELEVEL"] {
            run.env_remove(own);
        }
        let ran = ran(check, &mut run)?;
        if !ran.status.success() {
            faults += &format!("{check}\n{}", String::from_utf8_lossy(&ran.stderr));
        }
    }
    Ok((!faults.is_empty()).then(|| {
        let why = format!("hand-in: refused - nothing handed in, the work as it was: a report's template that it changes does not pass its own check:\n{faults}Mend the template, look at one page made with it, then run make builder-done again. Where what is missing is the program's (a new figure), it is code: the report's `RUNNER: a Rust builder takes it`\n");
        said(why, 2)
    }))
}

// The refusal of `f`'s hand-in from a light tree, its work turned back; none where its tree is a Rust
// builder's, it changes documents and comments alone or writes the research record or moves its data unchanged, it only deletes and says why that is safe, or (`bring`) nothing is handed in.
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back
pub fn judged(f: &Found, bring: bool) -> Result<Option<Reply>, String> {
    let tree = f.tree();
    if bring
        || !builder_pool::is_light(tree)
        || !must(tree, &["ls-files", "--unmerged"])?.is_empty()
    {
        return Ok(None);
    }
    let from = work_base(f.common(), tree).unwrap_or_else(|| "HEAD".to_owned());
    let since = must(tree, &["merge-base", &from, "HEAD"])?;
    let named = |args: &[&str]| {
        let all = [&["-c", "core.quotePath=false"], args].concat();
        must(tree, &all).map(|out| lines(&out))
    };
    let mut files = named(&["diff", "--name-only", "--no-renames", &since])?;
    files
        .extend(karo_base::untracked::files(tree).ok_or("git could not list the untracked files")?);
    let changed = more_than(tree, &since, files.iter().map(String::as_str));
    if changed.is_empty() {
        return unread(tree, &files);
    }
    let read = deletes::read(tree, &since, &changed)?;
    let mut code = read.stops();
    if code.is_empty() {
        if !read.lost || deletes::reason(&f.message()).is_some() {
            return unread(tree, &files);
        }
        code = vec![format!(
            "a deletion, with no line `{} <what goes> - <why it is safe>` in MSG",
            deletes::SAFE
        )];
    }
    let reply = f.turned_back(&since, &code)?;
    // a stopped hand-in's scratch refs and files go with it: its work is in the kept commit
    for task in f.tasks() {
        git(tree, &["update-ref", "-d", &scratch_ref(f.feature(), task)])?;
    }
    let _ = std::fs::remove_dir_all(git_dir(tree)?.join(FILES));
    Ok(Some(reply))
}
