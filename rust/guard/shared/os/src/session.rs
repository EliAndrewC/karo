// The facts of one hook event's session, each read once a process and handed to every guard: the mirror ([`Session::main`], the
// repository's main checkout) and the session's tree ([`Session::clone_dir`]), the registry's coordinator tree.
//
// The gate's guard log names its session through this module too (`karo-gate log guard`).

use std::cell::{Cell, OnceCell};
use std::path::{Path, PathBuf};

use serde_json::Value;

// The `/proc` the session's process is read from; a test's own where set.
pub const PROC_ENV: &str = "KARO_SESSION_PROC";

// One event's session facts, read lazily and once.
pub struct Session {
    pub id: String,
    pub cwd: String,
    pub transcript: String,
    // The `CLONE_MAIN` and `CLONE_SESSIONS_DIR` test seams, read from the environment by `from_input`.
    pub main_seam: Option<String>,
    pub sessions_dir: PathBuf,
    main: OnceCell<PathBuf>,
    clone: OnceCell<Option<PathBuf>>,
    text: OnceCell<Option<String>>,
    messages: OnceCell<Vec<String>>,
    // The file reads made, for the tests that pin them.
    pub reads: Cell<u32>,
}

impl Session {
    // The facts of the hook `input`, with the test seams and `HOME` read through [`karo_text::env::opt`]: the process's own
    // environment, in a test build the test thread's map. So a test's `CLONE_MAIN` or `CLONE_SESSIONS_DIR` reaches it and the
    // host's never does. With the host's, a test's session would resolve to the host's own coordinator tree.
    #[must_use]
    pub fn from_input(input: &Value) -> Self {
        Self::with_env(input, karo_text::env::opt)
    }

    // The facts of `input` with the environment read through `env`.
    pub fn with_env(input: &Value, env: impl Fn(&str) -> Option<String>) -> Self {
        let field = |k: &str| {
            input
                .get(k)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        // `${CLONE_SESSIONS_DIR:-${HOME:-/home/agent}/.claude/sessions}`: an empty seam is no seam
        let home = home_or_default(env("HOME"));
        let sessions_dir = match env("CLONE_SESSIONS_DIR").and_then(non_empty) {
            Some(d) => PathBuf::from(d),
            None => Path::new(&home).join(".claude/sessions"),
        };
        Self {
            id: field("session_id"),
            cwd: field("cwd"),
            transcript: field("transcript_path"),
            main_seam: env("CLONE_MAIN").and_then(non_empty),
            sessions_dir,
            main: OnceCell::new(),
            clone: OnceCell::new(),
            text: OnceCell::new(),
            messages: OnceCell::new(),
            reads: Cell::new(0),
        }
    }

    // The mirror: `CLONE_MAIN`, else the main checkout of the work tree that `cwd` stands in. The tree is found by walking up for
    // `.git`, which gives the answer of `git rev-parse --show-toplevel` with no process started. The walk starts from the
    // directory's real path, as git's answer is one. A `cwd` that is no directory has no work tree, as `git -C` fails on it: an
    // empty one would otherwise be walked up from the process's own directory.
    // A scratch repository inside a tree is not the project: the project around it answers (`Layout::project_of`).
    pub fn main(&self) -> &Path {
        self.main.get_or_init(|| {
            if let Some(m) = &self.main_seam {
                return PathBuf::from(m);
            }
            let real = std::fs::canonicalize(&self.cwd).ok().filter(|p| p.is_dir());
            let top = real.as_deref().and_then(|r| {
                r.ancestors()
                    .find(|d| d.join(".git").exists())
                    .map(Path::to_path_buf)
            });
            match top {
                // the layout resolver's main checkout; for a `.git` that names no common directory, the tree itself
                Some(t) => karo_text::layout::Layout::project_of(&t)
                    .or_else(|| karo_text::layout::Layout::of(&t))
                    .filter(|l| l.common().is_dir())
                    .map_or(t, |l| l.main_checkout()),
                // no work tree: the tree the guard runs from (`karo_text::env`: a test reads its own environment, never the tree that a
                // session exports)
                None => karo_text::env::opt("KARO_GUARD_TREE")
                    .map_or_else(|| karo_text::layout::checkout(None), PathBuf::from),
            }
        })
    }

    // The session's tree: the coordinator's, where the registry names one. None with no session id, and in a repository with no pool: no
    // record of the session's own names a tree.
    pub fn clone_dir(&self) -> Option<&Path> {
        self.clone
            .get_or_init(|| {
                if self.id.is_empty() {
                    return None;
                }
                karo_text::layout::Layout::of(self.main())
                    .filter(karo_text::layout::Layout::has_coordinator)
                    .map(|l| l.coordinator())
            })
            .as_deref()
    }

    // That tree's directory name, which the guard log records as `session_name`, or "" where there is none.
    pub fn name(&self) -> String {
        self.clone_dir()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    // The transcript's text, read once; None where it cannot be read.
    pub fn transcript_text(&self) -> Option<&str> {
        self.text
            .get_or_init(|| self.read(Path::new(&self.transcript)))
            .as_deref()
    }

    // Every message the GM wrote in this session (`transcript::gm_messages`), read once.
    pub fn gm_messages(&self) -> &[String] {
        self.messages.get_or_init(|| {
            self.transcript_text()
                .map(super::transcript::gm_messages)
                .unwrap_or_default()
        })
    }

    fn read(&self, p: &Path) -> Option<String> {
        self.reads.set(self.reads.get() + 1);
        std::fs::read_to_string(p).ok()
    }
}

// `HOME`, else `/home/agent`, as the shell's `${HOME:-/home/agent}`. It stands outside the generic `with_env` so that its fallback
// is one line to cover, not one that some instantiation never reaches.
fn home_or_default(home: Option<String>) -> String {
    home.and_then(non_empty)
        .unwrap_or_else(|| "/home/agent".to_owned())
}

// `s`, unless it is empty (an exported but empty seam is no seam).
fn non_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

#[cfg(test)]
mod tests;
