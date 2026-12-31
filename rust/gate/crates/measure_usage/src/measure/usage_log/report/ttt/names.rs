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

// Nothing: it opens its command.
pub const FIRST: &str = "";
const PART: &str = "the part of its command before it";
const TREE: &str = "the edits to be saved";
const ANSWER: &str = "the look for a saved result";
const LAID: &str = "the change applied to staging's code";
const WRITTEN: &str = "the files written";
const IN: &str = "the commit on staging";
const CACHE: &str = "starting or stopping the shared compile cache";
const ONTO: &str = "applying the change to the newest staging code";
const TICK: &str =
    "closing the task: its file checked, moved to the finished ones and put in the lists";
const COMMIT: &str = "committing";
pub const STARTING: &str = "starting the `make` command";
const TOOL: &str = "starting the project's checking tool";

// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const STEPS: &[(&str, &str, Waits)] = &[
    (
        "slot-wait",
        "waiting for a turn to compile (only so many compiles run at once)",
        For("the size of the compile to be worked out"),
    ),
    (
        "lock-wait",
        "waiting for another compile in the same folder to end",
        For("that compile to end"),
    ),
    ("build", "compiling", For("a turn to compile")),
    (
        "check",
        "compiling the crates that use the changed code",
        For("a turn to compile"),
    ),
    ("test", "running the tests", For("the compile to end")),
    (
        "test-standing",
        "running tests already compiled",
        For("the choice of the tests"),
    ),
    ("tool-build", "building our own tools", For(TREE)),
    ("shared-build", CACHE, For("the start or the end of the compile")),
    ("shared-began", "clearing libraries that an earlier build made outside the shared cache", For("a turn to compile")),
    ("shared-back", "putting back the shared cache's copies of libraries that the task no longer changes", For("the compile to end")),
    ("shared-fill", "compiling libraries into the shared cache, ready for later builds", Nothing),
    ("cache-stop", CACHE, For("the compile to end")),
    (
        "times-kept",
        "saving the compiled files' timestamps, so that unchanged code is not compiled again",
        For("the compile to end"),
    ),
    (
        "times-back",
        "restoring the compiled files' timestamps, so that unchanged code is not compiled again",
        For("a turn to compile"),
    ),
    (
        "run-start",
        "checking for a saved result of this same command on unchanged code",
        For(TREE),
    ),
    (
        "run-keep",
        "saving this command's result, to reuse if it is run again on unchanged code",
        For("the run to end"),
    ),
    (
        "kept-read",
        "checking which crates' tests passed before and need no new run",
        Nothing,
    ),
    ("make-start", STARTING, For(ANSWER)),
    ("tool-start", TOOL, For(ANSWER)),
    ("green-tree", "recording which version of the files is being checked", For(TREE)),
    (
        "base",
        "finding the commit to compare the change against",
        For(ANSWER),
    ),
    ("format", "formatting", Nothing),
    ("comments", "checking whether only comments changed", Nothing),
    ("unwired", "looking for Rust files that nothing uses", Nothing),
    (
        "reach-pick",
        "working out which tests the change affects",
        For("the commit to compare against"),
    ),
    ("own-pick", "working out which changed crates to test", For("the crates' earlier results to be read")),
    ("suite-pick", "working out which guards' test suites to run", For(ANSWER)),
    ("suite-checks", "checking the scripts after the test suites", For("the test suites to end")),
    (
        "slot-tell",
        "working out how large the compile is, which decides its queue",
        For("the choice of the tests"),
    ),
    (
        "slot-small",
        "checking whether the compile is small, which gives it a shorter queue",
        For("the choice of the tests"),
    ),
    (
        "meets-staging",
        "checking that the change still merges with staging",
        Nothing,
    ),
    ("check:md-size", "checking that no document is too long", Nothing),
    ("check:process-idents", "checking that the process rules named in comments exist", Nothing),
    (
        "check:split-ties",
        "checking that the shared tools do not depend on the map project",
        Nothing,
    ),
    ("check:feature-sets", "checking that no library is built twice with different options", Nothing),
    (
        "check:make-lists",
        "checking that each `make` command stands in its list",
        Nothing,
    ),
    (
        "check:merge-rules",
        "checking that each new file has a rule for merging it",
        Nothing,
    ),
    ("check:spec-lint", "checking that the task files are laid out as they must be", Nothing),
    (
        "check:comment-form",
        "checking that code comments are in the right form",
        Nothing,
    ),
    ("found:make", STARTING, For(FIRST)),
    (
        "found",
        "finding which builder's folder holds the task",
        For(PART),
    ),
    (
        "ready",
        "checking that the task may be handed in",
        For("the folder to be found"),
    ),
    (
        "ready:kept",
        "checking that the task may be handed in",
        For("the folder to be found"),
    ),
    ("carry", ONTO, For("the check that the task may be handed in")),
    ("apply", ONTO, For("the check that the task may be handed in")),
    ("base:hand-in", ONTO, For("the check that the task may be handed in")),
    (
        "resume",
        "taking the hand-in up again after a conflict",
        For("the conflict mended"),
    ),
    (
        "settle",
        "checking for leftover merge-conflict markers",
        For(LAID),
    ),
    ("tick", TICK, For(LAID)),
    (
        "write:own",
        "writing the task's own record files, as part of handing in",
        For("the task to be closed"),
    ),
    (
        "write:rows",
        "saving the review's result",
        For("the task to be closed"),
    ),
    (
        "write:lists",
        "bringing the generated lists of tasks and commands up to date, as part of handing in",
        For("the task to be closed"),
    ),
    (
        "write",
        "writing the task records and lists that go with the change, as part of handing in",
        For("the task to be closed"),
    ),
    (
        "first-pass",
        "running the last checks before the commit",
        For(WRITTEN),
    ),
    ("commit", COMMIT, For("the last checks to end")),
    ("swap", COMMIT, For("the last checks to end")),
    ("usage", "writing down the week's usage", For(IN)),
    ("keep:release", "freeing the builder's working folder for the next task", For(IN)),
    ("keep:next", "looking up the next task", For(IN)),
    ("keep:list", "listing the tasks handed in that are not on staging yet", For(IN)),
    ("keep", "recording that the task is handed in", For(IN)),
    ("decide:start", "preparing the plan for review: starting", For(FIRST)),
    ("decide:read", "preparing the plan for review: reading the task's plan", For(PART)),
    ("decide:lint", "preparing the plan for review: checking its layout", For(PART)),
    ("decide:approach", "preparing the plan for review: checking that it says how the work is done", For(PART)),
    ("decide:questions", "preparing the plan for review: checking that its questions are answered", For(PART)),
    ("decide:cited", "preparing the plan for review: finding the process rules cited in the code it changed", For(PART)),
    ("decide:checklist", "preparing the plan for review: checking its checklist", For(PART)),
    ("decide:rule", "preparing the plan for review: finding the process rule it changes and what was tried before", For(PART)),
    ("decide:size", "preparing the plan for review: counting the lines changed", For(PART)),
    ("decide:bundle", "preparing the plan for review: gathering what the reviewer reads", For(PART)),
    ("decide:told", "preparing the plan for review: listing what the hand-in will ask for", For(PART)),
    ("decide:change", "preparing the plan for review: reading what the task changed so far", For(PART)),
    ("task-add:start", "filing a follow-up task: starting", For(FIRST)),
    ("task-add:read", "filing a follow-up task: reading the tasks there are", For(PART)),
    ("task-add:holds", "filing a follow-up task: looking for a like task already filed", For(PART)),
    ("task-add:checks", "filing a follow-up task: checking what was written", For(PART)),
    ("task-add:asks", "filing a follow-up task: working out which of the project's questions it must answer", For(PART)),
    ("task-add:id", "filing a follow-up task: taking its number", For(PART)),
    ("task-add:lists", "filing a follow-up task: reading the question lists", For(PART)),
    ("task-add:lock", "filing a follow-up task: waiting for another filing to end", For(PART)),
    ("task-add:rule", "filing a follow-up task: finding the process rule it names", For(PART)),
    ("task-add:commit", "filing a follow-up task: committing it", For(PART)),
    ("plan-section:start", "reading the task's plan: starting", For(FIRST)),
    ("plan-section:read", "reading the task's plan", For(PART)),
    ("test-starts:start", "counting the programs that the tests start: starting", For(FIRST)),
    ("test-starts:read", "counting the programs that the tests start", For(PART)),
    ("split-count", "counting which files a split of the project would move", For(FIRST)),
    ("task-time", "making the report of where the tasks' time went", For(FIRST)),
    ("lane-start", "starting the program that promotes staging to develop", For(IN)),
];

// The longest gap that [`gap`] names, in seconds: one longer held something else too.
// PROCESS: GUESS (the longest that its steps stood apart in builders' runs was 5.4 s, 2026-12-30)
pub const GAP_S: f64 = 10.0;

// What a run of one `make` does between its step `last` and its step `next`, where no step of its own is logged, read from the code that stands
// between them: `last-run.sh` and the recipe start the launcher, the launcher the program, and the program finds the crates and what they owe
// a compile (`rustc.rs`). None where that code does no one thing. They are named here and not logged: each is a start of a program or
// a reading under the bound from which one is logged, and a line more is one that every builder pays for.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
pub fn gap(last: &str, next: &str) -> Option<&'static str> {
    let started = ["make-start", "tool-start"];
    let looked = ["times-back", "shared-began", "shared-back", "lock-wait"];
    let run = [
        "build",
        "check",
        "test",
        "shared-build",
        "cache-stop",
        "times-kept",
    ];
    let quick = last.starts_with("check:") || run.contains(&last);
    match (last, next) {
        _ if two_runs(last, next) => None,
        ("run-start", _) => Some(STARTING),
        (_, "run-keep") => Some("ending the `make` command"),
        (_, "tool-start") => Some(TOOL),
        (last, _) if started.contains(&last) => Some(TOOL),
        (_, "slot-tell") => Some("working out what must be compiled"),
        (_, next) if next.starts_with("test") => Some("starting the tests"),
        (last, _) if looked.contains(&last) => Some("finding the crates to compile or test"),
        (_, "green-tree") if quick => Some("ending the checks"),
        _ => None,
    }
}

// Whether the step `last` ended one run of a `make` and `next` began another.
pub fn two_runs(last: &str, next: &str) -> bool {
    last == "run-keep" || next == "run-start"
}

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
pub const RUN: &str = "run";

// How a step of a tool run with no `make` opens.
pub const BY_HAND: &str = "our own tool run by hand";

// A `make` command with no steps of its own, by what it is for where a list has it, its name after it.
pub fn made(make: &str) -> String {
    let what = super::short::known(make);
    what.map_or_else(
        || format!("running `make {make}`"),
        |what| format!("{what} (`make {make}`)"),
    )
}

// What `step` is called.
pub fn name(step: &str, make: &str) -> String {
    let known = row(step, make == "builder-done").map(|r| r.1.to_owned());
    known.unwrap_or_else(|| {
        let part = step.split_once(':').map_or(step, |(_, part)| part);
        // the whole of a command that logs no steps inside it
        if part == RUN {
            return made(make);
        }
        if make.is_empty() {
            return format!("{BY_HAND}, its part `{part}`");
        }
        format!("running `make {make}`, its part `{part}`")
    })
}

// What it waits for.
pub fn waits(step: &str, make: &str) -> Waits {
    row(step, make == "builder-done").map_or(Unknown, |r| r.2)
}
