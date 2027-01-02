// WHAT A BUILDER'S CHANGE OWES: which of the checks that compile nothing `make builder-checks` asks of it, and whose red does not count since
// the build that answers lacks a change of that very check, the tree's own or its base's. Each is decided by the paths that moved alone.
// The recipe asks it with the base (`rust base --asks`), so that no step is added; a check it asks is named there by its short name.
// A new one takes its row in [`CHECKS`] and its `asks_` function in `scripts/make/builder-checks.mk`.

use std::path::Path;

use karo_gate_core::merge_rules::by_kind;

// A path of the change, and whether the change adds it.
type Moved = (String, bool);

// A check by its short name, whether the change of a path owes it, and whether the path is the check's own code.
type Check = (&'static str, fn(&str, bool) -> bool, fn(&str) -> bool);

const CHECKS: [Check; 9] = [
    ("idents", |_, _| false, process_idents),
    (
        "features",
        |p, _| p.starts_with("rust/") && p.ends_with("Cargo.toml"),
        |p| p == "rust/gate/crates/checks/src/checks/guard_deps/feature_sets.rs",
    ),
    (
        "lists",
        |p, _| make_file(p) || holds_verbs(p),
        |p| p == "rust/gate/crates/core/src/make_files.rs",
    ),
    (
        "merges",
        |p, added| added && !by_kind(p),
        |p| p == "rust/gate/crates/core/src/merge_rules.rs",
    ),
    (
        "scans",
        |p, _| under(p, &["tests", "scripts"]),
        |p| p == "rust/gate/crates/checks/src/checks/pipe_race.rs",
    ),
    (
        "signals",
        |p, _| {
            under(p, &["scripts", "rust", ".settings"])
                || any_make(p)
                || p == ".claude/settings.json"
        },
        |p| {
            p == "rust/gate/crates/checks/src/checks/tool_signals.rs"
                || p == "rust/gate/crates/core/src/measure/tool_inventory.rs"
        },
    ),
    (
        "tooling",
        |p, _| under(p, &["rust"]) || any_make(p) || ends(p, &[".sh", ".py"]),
        |p| p == "rust/gate/crates/checks/src/checks/rust_tooling.rs",
    ),
    // a changed guard's own suites, asked once all else is green
    (
        "suites",
        |p, _| under(p, &["tests/hooks", "scripts", "rust/guard"]) || p == "Makefile",
        |_| false,
    ),
    // the program that picks and runs the tests: never asked for here, only whether it lacks the change
    (
        RUNNER,
        |_, _| false,
        |p| under(p, &["rust/gate/crates/rustc", "rust/gate/crates/comments"]) && !in_tests(p),
    ),
];
const RUNNER: &str = "runner";
// The files that decide what a change owes, this one and the lists it reads.
const TABLE: [&str; 4] = [
    "rust/gate/crates/rustc/src/rustc/start/asks.rs",
    "rust/gate/crates/core/src/make_files.rs",
    "rust/gate/crates/core/src/merge_rules.rs",
    "rust/guard/shared/text/src/makefile.rs",
];

// Whether `path` is one of `folders`, or under one.
fn under(path: &str, folders: &[&str]) -> bool {
    let within = |rest: &str| rest.is_empty() || rest.starts_with('/');
    folders
        .iter()
        .any(|f| path.strip_prefix(f).is_some_and(within))
}

fn ends(path: &str, endings: &[&str]) -> bool {
    endings.iter().any(|e| path.ends_with(e))
}

fn any_make(path: &str) -> bool {
    path == "Makefile" || path.ends_with(".mk")
}

fn make_file(path: &str) -> bool {
    path == "Makefile" || (path.starts_with("scripts/make/") && path.ends_with(".mk"))
}

// The files of the gate's verbs (`karo_gate_core::make_files::VERB_FILES`, git's pathspecs, a `*` of which stands for anything).
fn holds_verbs(path: &str) -> bool {
    karo_gate_core::make_files::VERB_FILES
        .iter()
        .any(|spec| match spec.split_once('*') {
            Some((head, tail)) => path
                .strip_prefix(head)
                .is_some_and(|rest| rest.ends_with(tail)),
            None => path == *spec,
        })
}

fn in_tests(path: &str) -> bool {
    path.split('/')
        .rev()
        .skip(1)
        .any(|folder| folder == "tests")
}

// The crates that hold process-idents, their tests aside.
fn process_idents(path: &str) -> bool {
    under(
        path,
        &["rust/gate/crates/checks", "rust/gate/crates/process_checks"],
    ) && !in_tests(path)
        && !path.ends_with("/tests.rs")
}

// The checks that `change` owes, as `asks <name> ... `. Where git cannot say what changed, `asks every `; and so where the
// table itself is among `runner`, what moved since the commit of the build that answers by it: its own may lack a path, or the name of a check
// that the recipe now asks by, which would be left out unsaid.
fn owed(change: Option<&[Moved]>, runner: Option<&[Moved]>) -> String {
    let old = runner.is_none_or(|m| m.iter().any(|(p, _)| TABLE.contains(&p.as_str())));
    match change {
        Some(c) if !old => said("asks", |(_, owes, _)| {
            c.iter().any(|(p, added)| owes(p, *added))
        }),
        _ => "asks every ".to_owned(),
    }
}

// The checks whose code is among `since`, as `lacks <name> ... `: what moved since the commit of the build that answers, the test
// runner's own build apart. Where git cannot say, none, so that each red counts.
fn lacking(since: Option<&[Moved]>, runner: Option<&[Moved]>) -> String {
    said("lacks", |(name, _, own)| {
        let moved = if *name == RUNNER { runner } else { since };
        moved.is_some_and(|m| m.iter().any(|(p, _)| own(p)))
    })
}

fn said(word: &str, of: impl Fn(&Check) -> bool) -> String {
    let names = CHECKS.iter().filter(|c| of(c));
    names.fold(format!("{word} "), |line, (name, ..)| line + name + " ")
}

// What differs between `base` and the tree at `root`, its new files too; None where git cannot say.
fn moved(root: &Path, base: &str) -> Option<Vec<Moved>> {
    let since = karo_base::untracked::since(root, base);
    let mut args = vec!["diff", "--name-status", "--no-renames", "-z"];
    args.extend(since.iter().map(String::as_str));
    let (fine, said) = karo_gate_core::cohort::git(root, &args);
    if !fine {
        return None;
    }
    let words: Vec<&str> = said.split('\0').collect();
    let rows = words.chunks_exact(2);
    let mut out: Vec<Moved> = rows.map(|r| (r[1].to_owned(), r[0] == "A")).collect();
    if since.len() == 1 {
        let new = karo_base::untracked::files(root)?;
        out.extend(new.into_iter().map(|p| (p, true)));
    }
    Some(out)
}

// What both are for the tree at `root`, whose change is read from `base`; the checks are answered by a build of the commit `gate`, the tests
// run by one of `runner`.
pub(super) fn words(root: &Path, base: &str, [gate, runner]: [&str; 2]) -> String {
    let built = |commit| moved(root, commit);
    let since = built(gate);
    let run = (runner != gate).then(|| built(runner));
    let run = run.as_ref().unwrap_or(&since);
    owed(moved(root, base).as_deref(), run.as_deref()) + &lacking(since.as_deref(), run.as_deref())
}

#[cfg(test)]
mod tests;
