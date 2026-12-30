// WHAT EACH LOGGED STEP IS CALLED in `make ttt`, in words that say what it does, and what it must wait for: the names the GM asked for on
// 2026-12-29. A step not here is told by its own name, and is `not known` to wait for anything.

use std::collections::HashMap;
use std::path::Path;

// What each make target is for, by the first words of its own line in `scripts/make/`.
pub type Helps = HashMap<String, String>;

pub fn helps(root: &Path) -> Helps {
    let files = std::fs::read_dir(root.join("scripts/make"));
    let files = files.into_iter().flatten().flatten().map(|f| f.path());
    let texts = files.filter_map(|f| std::fs::read_to_string(f).ok());
    let mut out = Helps::new();
    for text in texts {
        for line in text.lines().filter(|l| !l.starts_with(['#', '\t', ' '])) {
            let Some((target, help)) = line.split_once(':') else {
                continue;
            };
            let Some((_, help)) = help.split_once("## [") else {
                continue;
            };
            let help = help.split_once("] ").map_or(help, |h| h.1);
            let help = help.trim_start_matches("{internal}").trim();
            let ends = [" (", ": ", ", ", "; ", " - ", "   "];
            let end = ends.iter().filter_map(|e| help.find(e)).min();
            let first = &help[..end.unwrap_or(help.len())];
            out.insert(target.to_owned(), first.to_lowercase());
        }
    }
    out
}

// What a step waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waits {
    // It could run beside any other of its run.
    Nothing,
    For(&'static str),
    Unknown,
}

use Waits::{For, Nothing, Unknown};

const TREE: &str = "the edits, saved";
const ANSWER: &str = "the answer that no kept output will do";
const LAID: &str = "the work laid onto staging's code";
const WRITTEN: &str = "the files written";
const IN: &str = "the commit on staging";
const CACHE: &str = "getting the shared cache ready";
const ONTO: &str = "copying the work onto staging's newest code, uncommitted";
const TICK: &str = "ticking off the task";
const COMMIT: &str = "committing";

// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const STEPS: &[(&str, &str, Waits)] = &[
    (
        "slot-wait",
        "waiting for a compile slot",
        For("the kind of build, told"),
    ),
    (
        "lock-wait",
        "waiting for another build in the same folder",
        For("that build"),
    ),
    ("build", "compiling", For("a compile slot")),
    (
        "check",
        "compiling the crates that use the change",
        For("a compile slot"),
    ),
    ("test", "running the tests", For("the compile")),
    (
        "test-standing",
        "running tests already compiled",
        For("the tests picked"),
    ),
    ("tool-build", "building our own tools", For(TREE)),
    ("shared-build", CACHE, For("the compile it stands around")),
    ("shared-began", CACHE, For("a compile slot")),
    ("shared-back", CACHE, For("the compile")),
    ("shared-fill", CACHE, Nothing),
    ("cache-stop", CACHE, For("the compile")),
    (
        "times-kept",
        "putting the compiled files' times down for the next build",
        For("the compile"),
    ),
    (
        "times-back",
        "putting the compiled files' times back",
        For("a compile slot"),
    ),
    (
        "run-start",
        "asking whether this very command was already answered on this code",
        For(TREE),
    ),
    (
        "run-keep",
        "keeping its output for that",
        For("the run's end"),
    ),
    (
        "kept-read",
        "asking which crates' last tests still stand",
        Nothing,
    ),
    ("make-start", "`make` starting", For(ANSWER)),
    ("tool-start", "one of our tools starting", For(ANSWER)),
    ("green-tree", "a snapshot of the files", For(TREE)),
    (
        "base",
        "finding the commit the change is read from",
        For(ANSWER),
    ),
    ("format", "formatting", Nothing),
    ("comments", "asking whether comments alone changed", Nothing),
    ("unwired", "looking for files no module names", Nothing),
    (
        "reach-pick",
        "picking which tests the change reaches",
        For("the commit the change is read from"),
    ),
    (
        "slot-tell",
        "telling which kind of compile slot it needs",
        For("the tests picked"),
    ),
    (
        "slot-small",
        "telling whether the build is a small one",
        For("the tests picked"),
    ),
    (
        "meets-staging",
        "would the work conflict with staging?",
        Nothing,
    ),
    ("check:md-size", "check: the documents' size", Nothing),
    ("check:process-idents", "check: the rules cited", Nothing),
    (
        "check:split-ties",
        "check: ties to the map project",
        Nothing,
    ),
    ("check:feature-sets", "check: the crates' features", Nothing),
    (
        "check:make-lists",
        "check: the lists of make targets",
        Nothing,
    ),
    ("check:spec-lint", "check: the form of the specs", Nothing),
    (
        "check:comment-form",
        "check: the form of the comments",
        Nothing,
    ),
    ("found:make", "`make` starting", For("the command")),
    (
        "found",
        "finding which builder's folder holds the task",
        For("the command"),
    ),
    (
        "ready",
        "asking whether the hand-in is allowed",
        For("the folder found"),
    ),
    (
        "ready:kept",
        "asking whether the hand-in is allowed",
        For("the folder found"),
    ),
    ("carry", ONTO, For("the hand-in allowed")),
    ("apply", ONTO, For("the hand-in allowed")),
    ("base:hand-in", ONTO, For("the hand-in allowed")),
    (
        "resume",
        "taking the hand-in up again after a conflict",
        For("the conflict mended"),
    ),
    (
        "settle",
        "leftover conflict markers in the files?",
        For(LAID),
    ),
    ("tick", TICK, For(LAID)),
    (
        "write:own",
        "files the hand-in writes for the feature",
        For("the task ticked off"),
    ),
    (
        "write:rows",
        "adding the review's records",
        For("the task ticked off"),
    ),
    (
        "write:lists",
        "writing the generated lists",
        For("the task ticked off"),
    ),
    (
        "write",
        "writing the hand-in's files",
        For("the task ticked off"),
    ),
    (
        "first-pass",
        "the last checks before the commit",
        For(WRITTEN),
    ),
    ("commit", COMMIT, For("the last checks")),
    ("swap", COMMIT, For("the last checks")),
    ("usage", "writing down the week's usage", For(IN)),
    ("keep:release", "freeing the builder's folder", For(IN)),
    ("keep:list", "looking up the next task", For(IN)),
    ("keep", "marking the task done", For(IN)),
    ("lane-start", "starting the lane's runner", For(IN)),
];

// The hand-in's step that spans all of it, and so names nothing.
pub const WHOLE: &str = "end";

// The row of `step`, one of a hand-in's where `hand_in`; a part (`tick:root`) with no row of its own is its whole's.
fn row(step: &str, hand_in: bool) -> Option<&'static (&'static str, &'static str, Waits)> {
    let of = |name: &str| STEPS.iter().find(|r| r.0 == name);
    if hand_in && step == "base" {
        return of("base:hand-in");
    }
    of(step).or_else(|| of(step.split(':').next()?))
}

// The one line of a command that logs no steps of its own (`rust/gate/programs/common/src/walked.rs`).
const RUN: &str = "run";

// How a step of a tool run with no `make` opens.
pub const BY_HAND: &str = "our own tool run by hand";

// What `step` is called.
pub fn name(step: &str, make: &str) -> String {
    let known = row(step, make == "builder-done").map(|r| r.1.to_owned());
    known.unwrap_or_else(|| {
        let part = step.split_once(':').map_or(step, |(_, part)| part);
        // the whole of a command that logs no steps inside it
        if part == RUN {
            return format!("`make {make}`");
        }
        if make.is_empty() {
            return format!("{BY_HAND}, its step `{part}`");
        }
        format!("`make {make}`, its step `{part}`")
    })
}

// What it waits for.
pub fn waits(step: &str, make: &str) -> Waits {
    row(step, make == "builder-done").map_or(Unknown, |r| r.2)
}
