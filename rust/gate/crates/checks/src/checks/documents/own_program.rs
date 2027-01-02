// No code under `rust/` starts the running program by its bare path, but through `karo_os::own_program`, which gives a test binary none.
//
// In a test the running program is the test binary, which runs its tests again, and each copy starts the next: 456 of them filled the
// containers' memory on 2026-12-31 (S3351, S3423). Whether a path is started is often decided two crates from where it is read, so every
// bare read outside a test is refused, and one whose path is only looked at is a row of [`READS`]. Passed over: what `tree_paths.rs` passes over
// as a test's. NOT SEEN: a test that starts itself, which may on purpose.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::re;
use super::tree_paths::{library, NO_SOURCE};

// The function's own file, by which a project is known to have it.
pub(in crate::checks) const HOME: &str = "rust/guard/shared/os/src/own_program.rs";

static BARE: LazyLock<Regex> = LazyLock::new(|| re(r#"\bcurrent_exe\b|"/proc/self/exe""#));

// The reads let be: the file, words of the line, and what it does with the path in place of starting it.
const READS: &[(&str, &str, &str)] = &[
    (HOME, "", "the function itself"),
    (
        "rust/gate/crates/task_brief/src/builder_queue/waits_by_kind.rs",
        "std::fs::metadata",
        "its size and time, which tell one build from another",
    ),
    (
        "rust/gate/crates/checks/src/checks/documents/own_program.rs",
        "",
        "this scan, whose pattern and rows name it",
    ),
    (
        "rust/guard/shared/os/src/testkit.rs",
        "current_exe().unwrap())",
        "the tests' own: it names one test by `--exact`, with the variable that stops a second copy",
    ),
    (
        "rust/gate/crates/core/src/lib.rs",
        "current_exe().unwrap())",
        "the tests' own, as the one above",
    ),
    (
        "rust/gate/crates/lane_base/src/program.rs",
        "RUNNING",
        "its bytes compared with a build's",
    ),
    (
        "rust/gate/crates/checkpoint/src/checkpoint.rs",
        "let me = ",
        "compared with the build that is asked",
    ),
    (
        "rust/gate/crates/cohort/src/push.rs",
        "binary: ",
        "the file's inode and time, which a kept pass is kept by",
    ),
    (
        "rust/gate/crates/lane_watch/src/watchdog/overload/who.rs",
        "first.contains(",
        "the words of another program's command line, told as one of our own tools",
    ),
    (
        "rust/gate/crates/land_run/src/lib.rs",
        "scripts_for(",
        "the scripts beside it",
    ),
    (
        "rust/gate/crates/lane/src/segment/reused.rs",
        "std::fs::metadata",
        "the file's metadata",
    ),
    (
        "rust/gate/programs/rest/src/layout/kept.rs",
        "program: ",
        "printed, for `make where`",
    ),
    (
        "rust/guard/shared/base/src/kept_tree.rs",
        "",
        "the kept build it stands in",
    ),
    (
        "rust/guard/shared/hooks/src/worked.rs",
        "let exe = ",
        "the mark beside it",
    ),
    (
        "rust/guard/shared/lane/src/tiers.rs",
        "served_by(",
        "the kept build it stands in",
    ),
    (
        "rust/guard/shared/project/src/settings.rs",
        "let build = ",
        "named in a message",
    ),
    (
        "rust/guard/shared/queue/src/builder_queue/policy/kept.rs",
        "and_then(stat)",
        "the file's metadata",
    ),
    (
        "rust/guard/shared/text/src/layout.rs",
        "served_from(",
        "the kept build it stands in",
    ),
];

// Every bare read of the running program's path under the tree's `rust/`, and every row of [`READS`] that lets nothing be.
// PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    judged(root, READS)
}

fn judged(root: &Path, reads: &[(&str, &str, &str)]) -> Vec<String> {
    let Some(held) = library(root, &BARE) else {
        return vec![NO_SOURCE.to_owned()];
    };
    let mut out = Vec::new();
    let mut used = vec![false; reads.len()];
    for (file, code) in &held {
        for (i, line) in code.lines().enumerate() {
            if !BARE.is_match(line).unwrap_or(true) {
                continue;
            }
            let mut rows = reads.iter();
            if let Some(row) = rows.position(|(of, words, _)| of == file && line.contains(words)) {
                used[row] = true;
                continue;
            }
            out.push(format!(
                "{file}:{}: reads the running program's path bare: started in a test it is the test binary, which runs its tests again, \
                 each copy starting the next - fix: `karo_os::own_program::path()` (`exe()` for none in a test, `running()` for a process that \
                 outlives its build); a path that is only looked at, never started, gets a row in `READS` of \
                 rust/gate/crates/checks/src/checks/documents/own_program.rs",
                i + 1
            ));
        }
    }
    let idle = reads.iter().zip(used).filter(|(_, used)| !used);
    out.extend(idle.map(|((file, words, _), _)| {
        format!("{file}: no line of it with `{words}` reads the running program's path - take its row out of `READS`")
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::tests::put;

    // Catches a bare start let through, by either name of the running program and in a `testkit` module; a test's own start or a comment
    // refused; a listed read refused, or another line of its file let be with it; and a row that lets nothing be kept.
    // Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
    #[test]
    fn a_bare_start_is_refused_and_a_test_s_or_a_listed_read_is_let_be() {
        let dir = crate::checks::scratch("own-program");
        assert_eq!(judged(&dir, &[]), [NO_SOURCE]);
        let bare = "let a = Command::new(std::env::current_exe().unwrap());\n";
        let tests = format!("// {bare}#[cfg(test)]\nmod tests {{\n    {bare}}}\n");
        put(&dir, "rust/a/src/lib.rs", &format!("{bare}{tests}"));
        put(
            &dir,
            "rust/a/src/testkit.rs",
            "const A: &str = \"/proc/self/exe\";\n",
        );
        put(&dir, "rust/a/src/x/tests.rs", bare);
        put(
            &dir,
            "rust/a/src/read.rs",
            &format!("let size = current_exe();\n{bare}"),
        );
        let rows = [
            ("rust/a/src/read.rs", "let size", "its size"),
            ("rust/a/src/gone.rs", "let b", "gone"),
        ];
        let said = judged(&dir, &rows);
        let at: Vec<&str> = said
            .iter()
            .filter_map(|l| Some(l.split_once(": reads the running")?.0))
            .collect();
        let want = [
            "rust/a/src/lib.rs:1",
            "rust/a/src/read.rs:2",
            "rust/a/src/testkit.rs:1",
        ];
        assert_eq!(at, want);
        assert!(said[0].contains("`karo_os::own_program::path()`"));
        assert!(said[3].starts_with("rust/a/src/gone.rs: no line of it with `let b`"));
        assert_eq!(said.len(), 4);
        // the table itself, over a tree with none of its files
        assert_eq!(scan(&dir).len(), 4 + READS.len());
    }
}
