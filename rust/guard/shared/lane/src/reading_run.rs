// A queue of page sessions (`make page-session`), told from outside: its runner by its command line, and what its run log says of a wait.

use std::path::{Path, PathBuf};

// The minutes the run log's line `line` says the runner waits before it resumes a session that failed; none for another line.
#[must_use]
pub fn retry_wait(line: &str) -> Option<f64> {
    let (_, wait) = line.strip_prefix("failed ")?.rsplit_once(" - waiting ")?;
    wait.split_once(" min")?.0.parse().ok()
}

// The tree that the queue writing the run log `log` works in, where `argv` is its runner's. Exactly its own command line, `<program>
// page-session --work <root> <name> <extra> <queue> <log>`, never a process that merely names the log. The program is not asked its
// name: `page-session` is a command its project hands over (`.settings/project/commands.toml`), run by a program of the project's own.
#[must_use]
pub fn works_in<'a>(argv: &'a [String], log: &Path) -> Option<&'a str> {
    // `/proc/<pid>/cmdline` ends each argument with a NUL, so its split ends with an empty one
    let argv = argv.strip_suffix(&[String::new()]).unwrap_or(argv);
    match argv {
        [_, verb, work, root, _, _, _, at]
            if verb == "page-session" && work == "--work" && real(Path::new(at)) == real(log) =>
        {
            Some(root)
        }
        _ => None,
    }
}

// A checkout has two names where its folder is mounted twice.
fn real(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

#[cfg(test)]
mod tests;
