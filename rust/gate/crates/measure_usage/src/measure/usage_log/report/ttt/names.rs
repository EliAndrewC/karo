// WHAT EACH LOGGED STEP IS CALLED in `make ttt`, in words that say what it does, and what it must wait for: the names the GM asked for on
// 2026-12-29. The words are `.settings/ttt/words.toml`'s ([`super::words`]). A step not there is told by its own name, and is `not known` to wait for anything.

use std::collections::HashMap;
use std::path::Path;

use super::words::{pair, put, said};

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

// Starting a `make`.
pub fn starting() -> &'static str {
    said("gaps", "starting")
}

// Ending a `make`.
pub fn ending() -> &'static str {
    said("gaps", "ending")
}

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
        "cover-build",
        "cover-run",
        "cover-read",
        "shared-build",
        "cache-stop",
        "times-kept",
    ];
    let quick = last.starts_with("check:") || run.contains(&last);
    let key = match (last, next) {
        _ if two_runs(last, next) => None,
        ("run-start", _) => Some("starting"),
        (_, "run-keep") => Some("ending"),
        (_, "tool-start") => Some("tool"),
        (last, _) if started.contains(&last) => Some("tool"),
        (_, "slot-tell") => Some("sizing"),
        (_, next) if next.starts_with("test") || next == "cover-run" => Some("tests"),
        ("cover-run", "times-kept") => Some("reports"),
        (last, _) if looked.contains(&last) => Some("crates"),
        (_, "green-tree") if quick => Some("checks"),
        _ => None,
    };
    key.map(|k| said("gaps", k))
}

// Whether the step `last` ended one run of a `make` and `next` began another.
pub fn two_runs(last: &str, next: &str) -> bool {
    last == "run-keep" || next == "run-start"
}

// The hand-in's step that spans all of it, and so names nothing.
pub const WHOLE: &str = "end";

// The row of `step`, one of a hand-in's where `hand_in`; a part (`tick:root`) with no row of its own is its whole's.
fn row(step: &str, hand_in: bool) -> Option<(&'static str, Waits)> {
    let of = |name: &str| pair("steps", name).map(|(said, on)| (said, on.map_or(Nothing, For)));
    if hand_in && step == "base" {
        return of("base:hand-in");
    }
    of(step).or_else(|| of(step.split(':').next()?))
}

// The one line of a command that logs no steps of its own (`rust/gate/programs/common/src/walked.rs`).
pub const RUN: &str = "run";

// A `make` command with no steps of its own, by what it is for where a list has it, its name after it.
pub fn made(make: &str) -> String {
    let what = super::short::known(make);
    what.map_or_else(
        || put("commands", "make", &[("make", &make)]),
        |what| put("commands", "make-for", &[("what", &what), ("make", &make)]),
    )
}

// What `step` is called.
pub fn name(step: &str, make: &str) -> String {
    let known = row(step, make == "builder-done").map(|r| r.0.to_owned());
    known.unwrap_or_else(|| {
        let part = step.split_once(':').map_or(step, |(_, part)| part);
        // the whole of a command that logs no steps inside it
        if part == RUN {
            return made(make);
        }
        if make.is_empty() {
            return put("commands", "by-hand", &[("part", &part)]);
        }
        put("commands", "make-part", &[("make", &make), ("part", &part)])
    })
}

// What it waits for.
pub fn waits(step: &str, make: &str) -> Waits {
    row(step, make == "builder-done").map_or(Unknown, |r| r.1)
}

#[cfg(test)]
mod tests {
    // Catches a line of a make file that names no target read as one with a help.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn a_line_with_no_target_gives_no_help() {
        let d = karo_os::tempdir::TempDir::new("ttt-helps");
        std::fs::create_dir_all(d.join("scripts/make")).unwrap();
        let text = "include x.mk\nrun: ## [quick] says it\n";
        std::fs::write(d.join("scripts/make/a.mk"), text).unwrap();
        assert_eq!(super::helps(d.path()).len(), 1);
    }
}
