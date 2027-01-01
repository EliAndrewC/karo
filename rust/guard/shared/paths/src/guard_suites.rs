// Which suites a change owes in its builder's own tree: those of a guard whose own files it touches and those that say they test a file it
// touches, and no other. A suite that only runs over a helper, a shared module or the harness is owed by none of them here, since promotion
// runs every suite those reach (`deps --own`).
// `karo-guard suites` runs them by this, and a resumed hand-in asks a green for them by it (`hand_in/confirmed.rs` of the gate).
//
// A guard's own files are
//
// - its suite's: `tests/hooks/test-<name>.sh`, or a shard `test-<name>.<k>.sh`, which owes that shard alone;
// - a file of `tests/hooks/` that the files of this one suite source and no other's: those that source it are owed;
// - its script or its link, a file of `scripts/` or `tests/hooks/` called `<name>.sh`: the whole suite, each shard. The gate's
//   launcher is shared by most suites, so an edit of it owes none;
// - its own Rust module, `guards/<name>.rs` or the directory beside it, tests and pages left out: the same.
//
// A suite says what it tests in its opening comment, and is owed by
//
// - a file named there by its path from `scripts/` (S3704): a shard tests a part of a script whose name is not the shard's;
// - each file under a path of its line `# Reads every file of: <path> ...`, a folder's ending in `/`: a suite that looks over the repository.
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::guard_files::module_dirs;

// A suite owed, `job` its file's name between `test-` and `.sh`, with the changed files that make it so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owed {
    pub job: String,
    pub by: Vec<String>,
}

// The gate's launcher, `karo-gate.sh`, which 28 other suites name. An edit of it would owe 24 suites, over half of all that builders would wait
// here (measurements/2026-12-31/535-t07-bar/results.md of the decision).
const LAUNCHER: &str = "karo-gate";
const LAUNCHER_AT: &str = "scripts/gates/karo-gate.sh";
// What opens the line of a suite that looks over whole folders.
const READS: &str = "# Reads every file of: ";

// The guard whose suite `job` is, or is a shard of.
fn guard(job: &str) -> &str {
    match job.rsplit_once('.') {
        Some((guard, k)) if !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) => guard,
        _ => job,
    }
}

// Whether a line of `text` sources a file called `name`.
fn sources(text: &str, name: &str) -> bool {
    text.lines().map(str::trim_start).any(|l| {
        let file = l.strip_prefix(". ").or_else(|| l.strip_prefix("source "));
        let file = file.and_then(|f| f.split_whitespace().next());
        file.is_some_and(|f| f.trim_matches(['"', '\'']).rsplit('/').next() == Some(name))
    })
}

// Whether the opening comment of the suite `text` says that it tests the file `path`.
fn says(text: &str, path: &str) -> bool {
    let opening = text.lines().skip(1).take_while(|l| l.starts_with('#'));
    let part = |c: char| !(c.is_ascii_alphanumeric() || "_./-".contains(c));
    opening.into_iter().any(|l| match l.strip_prefix(READS) {
        Some(read) => read
            .split_whitespace()
            .any(|r| r == path || r.ends_with('/') && path.starts_with(r)),
        None => {
            path.starts_with("scripts/")
                && path != LAUNCHER_AT
                && l.split(part).any(|w| w.trim_end_matches('.') == path)
        }
    })
}

// Whether `path` is of the own Rust module of `guard`, and not its tests or its pages.
fn module(path: &str, guard: &str) -> bool {
    let words = guard.replace('-', "_");
    let words = words.strip_suffix("_hooks").unwrap_or(&words);
    let tests = path
        .split('/')
        .any(|p| p == "tests" || p.ends_with("tests.rs"));
    let within = module_dirs()
        .iter()
        .find_map(|d| path.strip_prefix(d.as_str()));
    let entry = within.and_then(|r| r.split('/').next());
    let entry = entry.map(|e| e.strip_suffix(".rs").unwrap_or(e));
    let named = entry.is_some_and(|e| e == words || e.strip_suffix("_hooks") == Some(words));
    named && !tests && !path.ends_with(".md")
}

// The texts of the suites under `root`, by the name between `test-` and `.sh`.
#[must_use]
pub fn texts(root: &Path) -> BTreeMap<String, String> {
    let under = std::fs::read_dir(root.join("tests/hooks"));
    let files = under.into_iter().flatten().flatten();
    files
        .filter_map(|f| {
            let name = f.file_name().to_string_lossy().into_owned();
            let job = name.strip_prefix("test-")?.strip_suffix(".sh")?.to_owned();
            Some((job, std::fs::read_to_string(f.path()).ok()?))
        })
        .collect()
}

// The suites of `suites`, each its name and text, that the change of the files `changed` owes.
#[must_use]
pub fn owed(suites: &BTreeMap<String, String>, changed: &[String]) -> Vec<Owed> {
    let mut by: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for path in changed {
        let base = Path::new(path).file_name().and_then(|n| n.to_str());
        let base = base.unwrap_or_default();
        let hooks = path.strip_prefix("tests/hooks/") == Some(base);
        let shell = hooks || path.starts_with("scripts/");
        let mut jobs: Vec<&str> = Vec::new();
        for (job, text) in suites {
            let own = hooks
                && base
                    .strip_prefix("test-")
                    .and_then(|b| b.strip_suffix(".sh"))
                    == Some(job);
            let script =
                shell && base.strip_suffix(".sh") == Some(guard(job)) && guard(job) != LAUNCHER;
            if own || script || module(path, guard(job)) || says(text, path) {
                jobs.push(job);
            }
        }
        // a file of cases, where one suite alone sources it
        if jobs.is_empty() && hooks {
            let by_it = suites.iter().filter(|(_, text)| sources(text, base));
            let by_it: Vec<&str> = by_it.map(|(job, _)| job.as_str()).collect();
            let of: BTreeSet<&str> = by_it.iter().map(|j| guard(j)).collect();
            if of.len() == 1 {
                jobs = by_it;
            }
        }
        for job in jobs {
            by.entry(job).or_default().insert(path);
        }
    }
    by.into_iter()
        .map(|(job, by)| Owed {
            job: job.to_owned(),
            by: by.into_iter().map(str::to_owned).collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(changed: &[&str]) -> Vec<String> {
        let suites = [
            (
                "sync-with-main",
                "source \"$HERE/sync-cases.land.sh\"  # the push\n. \"$HERE/shared.sh\"\n",
            ),
            (
                "pool-idle-hooks",
                "# . \"$HERE/sync-cases.land.sh\"\n. \"$HERE/shared.sh\"\n",
            ),
            ("idle-hooks", "echo\n"),
            ("karo-gate.5", ". \"$HERE/fakes.sh\"\n"),
            ("karo-gate.6", "echo fakes.sh\n"),
            ("karo-guard", "echo\n"),
            ("parts.2", "echo\n"),
            ("parts.3", "echo\n"),
        ];
        let suites = suites.map(|(job, text)| (job.to_owned(), text.to_owned()));
        let changed: Vec<String> = changed.iter().map(|c| (*c).to_owned()).collect();
        let owed = owed(&suites.into_iter().collect(), &changed);
        owed.into_iter()
            .map(|o| format!("{} by {}", o.job, o.by.join(" ")))
            .collect()
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a shard's edit that owes the whole suite, a script's that owes one shard, and a file of cases that owes none.
    #[test]
    fn a_suites_own_files_its_script_and_its_cases_owe_it() {
        assert_eq!(
            ask(&["tests/hooks/test-karo-gate.5.sh"]),
            ["karo-gate.5 by tests/hooks/test-karo-gate.5.sh"]
        );
        let script = "scripts/parts.sh";
        assert_eq!(
            ask(&[script]),
            [
                format!("parts.2 by {script}"),
                format!("parts.3 by {script}")
            ]
        );
        assert_eq!(
            ask(&["tests/hooks/fakes.sh"]),
            ["karo-gate.5 by tests/hooks/fakes.sh"]
        );
        let both = ask(&[
            "tests/hooks/sync-cases.land.sh",
            "scripts/sync-with-main.sh",
        ]);
        assert_eq!(
            both,
            ["sync-with-main by scripts/sync-with-main.sh tests/hooks/sync-cases.land.sh"]
        );
        assert_eq!(ask(&["tests/hooks/pool-idle-hooks.sh"]).len(), 1);
        assert_eq!(ask(&["scripts/hooks/karo-guard.sh"]).len(), 1);
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a longer module's words taken for a shorter guard's, and a module's tests or page owing its suite.
    #[test]
    fn a_guards_own_module_owes_its_suite_and_no_other() {
        let dir = module_dirs()[0].as_str();
        for own in [
            "pool_idle_hooks.rs",
            "pool_idle_hooks/start.rs",
            "pool_idle.rs",
        ] {
            let path = format!("{dir}{own}");
            assert_eq!(ask(&[&path]), [format!("pool-idle-hooks by {path}")]);
        }
        for other in [
            "pool_idle_hooks/tests.rs",
            "pool_idle_hooks/tests/a.rs",
            "pool_idle_hooks/x_tests.rs",
            "pool_idle_hooks/CLAUDE.md",
            "idle_tests_hooks.rs",
        ] {
            assert!(ask(&[&format!("{dir}{other}")]).is_empty(), "{other}");
        }
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch check-5222's two reds let by again: a shard not owed by the library it says it tests, and a suite that looks over the
    // scripts not owed by a new one; and a suite owed by a longer path, by the launcher, or by a file named past its opening comment.
    #[test]
    fn a_suite_is_owed_by_what_its_opening_comment_says_it_tests() {
        let suites = [
            ("karo-gate.20", "#!/bin/sh\n# the side build (`side` in\n# scripts/hooks/lib/refresh.sh): off its lock\nset -u\n# scripts/late.sh\n"),
            ("one-build", "#!/bin/sh\n# One place.\n# Reads every file of: scripts/ Makefile\nset -u\n"),
            ("static-run", "#!/bin/sh\n# See scripts/gates/karo-gate.sh, and scripts/gates/placed/cargo.\n"),
        ];
        let suites = suites.map(|(job, text)| (job.to_owned(), text.to_owned()));
        let suites = suites.into_iter().collect();
        let jobs = |path: &str| -> Vec<String> {
            let owed = owed(&suites, &[path.to_owned()]);
            owed.into_iter().map(|o| o.job).collect()
        };
        assert_eq!(
            jobs("scripts/hooks/lib/refresh.sh"),
            ["karo-gate.20", "one-build"]
        );
        assert_eq!(
            jobs("scripts/gates/placed/cargo"),
            ["one-build", "static-run"]
        );
        for one in [
            "scripts/gates/new.sh",
            "Makefile",
            "scripts/late.sh",
            "scripts/gates/karo-gate.sh",
            "scripts/gates/placed/cargo.sh",
        ] {
            assert_eq!(jobs(one), ["one-build"], "{one}");
        }
        for none in ["Makefile.old", "docs/a.md", "rust/scripts/a.sh"] {
            assert!(jobs(none).is_empty(), "{none}");
        }
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    // Would catch a run of every suite for a file that several share.
    #[test]
    fn a_shared_file_owes_none() {
        let shared = [
            "scripts/gates/karo-gate.sh",
            "tests/hooks/shared.sh",
            "tests/hooks/hookrun.sh",
            "scripts/hooks/lib/engines.sh",
            "rust/guard/shared/os/src/tool.rs",
            "docs/a.md",
        ];
        assert!(ask(&shared).is_empty());
    }
}
