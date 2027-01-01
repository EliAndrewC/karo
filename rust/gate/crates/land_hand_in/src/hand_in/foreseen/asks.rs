// What the hand-in would refuse in a builder's tree as it stands, asked before it (`karo-gate meets-staging asks`, by `make
// builder-checks`): a hand-in that meets these after the checks costs a second run of them for what its mend changes. A fault in the
// tree's own files is red (exit [`CONFLICT`]); what the hand-in asks of its message, its flags or the plan is told ahead and refuses
// nothing here, since the builder has not written them yet. The green is the one question left out: this run makes it.

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_review_ledger::reviews::note_marks::show::undercut as undercut_by;
use karo_gate_task_brief::builder_done::{self, Found, Words};
use karo_gate_task_tick::tick::{foreseen, spec_dir};
use karo_text::builder_pool;

use super::super::{common_of, confirmed, missed_by, must, said, staged};
use super::{Steps, CONFLICT};

const RED: &str = "what make builder-done would refuse as the tree stands - mend each:\n";
const TOLD: &str =
    "what make builder-done will ask beside the checks - answer it before you hand in:\n";
const NOTES: &str = "the work takes away what a note of the GM's rests on: find what answers the note now, and say so by make note-mark NOTE=<note> STATE=<state> EVIDENCE=\"<what it still rests on, and the new>\" before you hand in:\n";
const GUARD: &str =
    "the work changes a guard file: give make builder-done GUARD=\"<what the edit does, and why it is right>\"\n";

// What the tick will refuse of the hand-in's tasks as `tree`'s changed files stand.
pub(in super::super) fn tick(f: &Found, tree: &Path) -> Vec<String> {
    // a build half ticks nothing: its section and box are its closing half's
    if staged::build_half(f) {
        return Vec::new();
    }
    let repair = f.repair();
    let mut changed = Vec::new();
    for args in [
        &["diff", "--name-only", "--no-renames", "HEAD"][..],
        &["ls-files", "-o", "--exclude-standard"],
    ] {
        let listed = must(tree, args).unwrap_or_default();
        changed.extend(listed.lines().map(str::to_owned));
    }
    let at = tree.to_string_lossy().into_owned();
    let env = move |k: &str| {
        if k == "KARO_GATE_TREE" {
            Some(at.clone())
        } else {
            std::env::var(k).ok()
        }
    };
    let mut all = Vec::new();
    for task in f.tasks() {
        let (feature, id) = karo_text::names::own(f.feature(), task);
        let Some(dir) = spec_dir(tree, feature) else {
            continue;
        };
        let whys = foreseen(
            (tree, &dir),
            &[id.to_owned()],
            &changed,
            (&env, repair.as_deref()),
        );
        all.extend(whys.into_iter().map(|why| format!("hand-in: {why}\n")));
    }
    all
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note
// The notes that rest on what `tree`'s work takes away; "" where there are none, or git does not say what the work changes.
fn undercut(f: &Found, tree: &Path) -> String {
    let changed = must(tree, &["diff", "--name-status", "-M", "HEAD"]).unwrap_or_default();
    let notes = undercut_by(tree, f.common(), &changed);
    if notes.is_empty() {
        return String::new();
    }
    format!("{NOTES}  {}\n", notes.join("\n  "))
}

// The tree of the hand-in at `cwd`; none where no builder holds it.
fn held(cwd: &Path) -> Result<Option<Found>, String> {
    let top = karo_gate_task_base::place::repo_root(cwd);
    let common = common_of(cwd)?;
    let hold = builder_pool::read(&common)
        .into_iter()
        .find(|t| !t.free() && t.tree == top);
    let Some(hold) = hold else {
        return Ok(None);
    };
    let args = [hold.tasks.join(","), hold.feature.clone()];
    builder_done::found(&args, &top, Words::plain("asked before the checks", ""))
        .map(Some)
        .map_err(|no| no.stderr)
}

// The answer of `meets-staging asks` at `cwd`.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
pub(super) fn cli(cwd: &Path, steps: &Steps) -> Reply {
    steps.begin("the tree's hold, the pool's log and the tasks' refs");
    let f = match held(cwd) {
        Ok(Some(f)) => f,
        Ok(None) => return said(String::new(), 0),
        Err(why) => return said(format!("hand-in's questions not asked: {why}\n"), 0),
    };
    let tree = f.tree().to_path_buf();
    steps.begin("the faults of the tree's files");
    let mut red = f.file_faults();
    steps.begin("the files its checks never read");
    red.extend(confirmed::unknown_held(&tree).unwrap_or_default());
    // in words of their own: nothing was refused, and the message asked here is not the builder's
    steps.begin("the guard files");
    let guard = f.guard_unsaid().map(|_| GUARD.to_owned());
    let mut told: Vec<String> = guard.into_iter().collect();
    steps.begin("the message's missed-by line");
    let owed = missed_by::refused(&f, &tree);
    told.extend(owed.map(|why| why.replace("hand-in: refused - nothing done: ", "")));
    steps.begin("the tick");
    told.extend(tick(&f, &tree));
    steps.begin("the GM's notes");
    told.extend(Some(undercut(&f, &tree)).filter(|n| !n.is_empty()));
    let mut out = String::new();
    if !red.is_empty() {
        out = format!("{RED}{}", red.concat());
    }
    if !told.is_empty() {
        out += &format!("{TOLD}{}", told.concat());
    }
    said(out, if red.is_empty() { 0 } else { CONFLICT })
}
