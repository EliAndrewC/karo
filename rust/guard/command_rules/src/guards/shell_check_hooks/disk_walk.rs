// PROCESS: SHELL_COMMAND_CHECKED_FIRST.whole_disk
//
// A search over the whole container is refused: `find` or `bfs` from `/`, `du` of it, a recursive `grep` or an `rg` over it, and the
// same from `.` after a `cd /`. It reads the metadata of every file on the disk, so the kernel drops the programs the sessions run from
// memory to hold it, and every session slows while they are read back. The refusal names the folders that hold what the walks looked for
// (S2043, 240 of them read 2026-12-28): a test program or a tool's build, a log or state file, a task's output, an archived source.
//
// What a search is and where it starts is read by `karo_tree_walk::disk`, which the memory sampler asks of a running process too, since an
// agent without hooks and a script of its own pass this guard (S3481).
//
// A `find` or an `rg` held to a depth of [`SHALLOW`] walks little and passes; `du -d 1` does not, since that shortens only its print.
// A `pkill -f` of a `find` is refused too: the shell of a session runs `find` as `bfs`, so the pattern stops nothing.
//
// Not read, each a limit: a string given to another shell (`bash -c '...'`), a place held in a variable, backquotes, and an `rg` that
// names no place after a `cd /`, which may be reading a pipe.

use std::path::Path;

use karo_project::builds::{or_tools, TOOLS};
use karo_text::shape::shlex;
use karo_text::spelled;
use karo_tree_walk::disk::{is_root, walks, Given, SHALLOW};
use karo_tree_walk::tree::{steps, Step};

// The words a command can stand behind in a script's own grammar.
pub(super) const KEYWORDS: [&str; 9] = [
    "if", "then", "elif", "else", "do", "while", "until", "!", "{",
];

// The refusal of a walk by `program`.
fn walk_refusal(program: &str) -> String {
    let builds = or_tools(Path::new(""));
    let builds = builds.display();
    let main = crate::guards::guard_file_hooks::main_checkout();
    format!(
        "BLOCKED: this `{program}` walks the whole container, which pushes every session's programs out of memory. Search the folder \
that holds the file:
- a test program `make rust-test` built: `ls -t ~/{builds}/<tree>/debug/deps/<crate>-* | grep -v '[.]d$' | head -1`, <tree> the worktree's name, in another project than karo `<project>.<name>`
- a tool's build (`karo-gate`, `karo-guard`): `~/{TOOLS}/<tree>/{{tool,debug}}/`; the shared copies, `~/.cache/l7r-tools/good/`
- a log or state file (`lane.jsonl`, `builder-pool.log`, a plan review's): `find {main}/.git/[bl]* -maxdepth 3 -name '<name>'`; the \
hooks', `~/.claude/guard-log/`
- a background task's or workflow's output: `ls /tmp/claude-*/*/*/tasks/<id>.output`, a workflow's there once it ends
- an archived source: `make archive-find KEY=<key>`; by its hash, `{main}/.tooling/{{source-archive,page-cache}}/<its first 2>/<hash>`
- a project file: `find {main}/.worktrees/<tree> -name '<name>'`
- folder unknown: `find / -maxdepth {SHALLOW}` passes; go down from there.
Escape: `<your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>`"
    )
}

const KILL_REFUSAL: &str = "BLOCKED: this shell runs `find` as `bfs`, so a `pkill -f` of `find ...` stops nothing. List them with \
`pgrep -af '^bfs '`, then `kill <pid>` your own. Escape: `<your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>`";

// Whether a `pkill` with words `rest` looks for a `find` by its command line.
fn kills_find(rest: &[String]) -> bool {
    let given = Given::of(rest, "gGPrstuUF");
    let of_find = |pattern: &String| {
        // `[f]ind` is the spelling that keeps a pattern from matching its own shell
        let plain = pattern.replace(['[', ']', '^'], "");
        let after = plain.strip_prefix("find");
        after.is_some_and(|a| a.is_empty() || a.starts_with([' ', '.', '\\', '$']))
    };
    given.has(&["f", "--full"]) && given.operands.iter().any(of_find)
}

// `words` with the redirects left out: `2>/dev/null`, or `>` and the file after it.
fn unredirected(words: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut words = words.iter();
    while let Some(w) = words.next() {
        let past = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '&');
        if !past.starts_with(['>', '<']) {
            out.push(w.clone());
        } else if past.ends_with(['>', '<']) {
            words.next();
        }
    }
    out
}

// The words of the command `text` from the program it runs: its redirects, a script's own words before it and its wrappers left out.
pub(super) fn command_words(text: &str) -> Vec<String> {
    let mut words = unredirected(&shlex(text).unwrap_or_default());
    let grammar = |w: &&String| KEYWORDS.contains(&w.as_str());
    words.drain(..words.iter().take_while(grammar).count());
    words.drain(..spelled::command_at(&words));
    words
}

// The refusal the program `name` with words `rest` earns.
fn judged(name: &str, rest: &[String], at_root: bool) -> Option<String> {
    if name == "pkill" {
        return kills_find(rest).then(|| KILL_REFUSAL.to_owned());
    }
    walks(name, rest, at_root).then(|| walk_refusal(name))
}

// The rule's problem with `cmd`, run from `base`, or None.
pub(super) fn whole_disk(cmd: &str, base: &Path) -> Option<String> {
    const PROGRAMS: [&str; 6] = ["find", "bfs", "du", "grep", "rg", "pkill"];
    if !PROGRAMS.iter().any(|p| cmd.contains(p)) {
        return None;
    }
    let mut at_root = base == Path::new("/");
    // where the shell stood as each open subshell began, since a subshell's `cd` ends with it
    let mut outer = Vec::new();
    for step in steps(cmd) {
        match step {
            Step::Open => outer.push(at_root),
            Step::Close => at_root = outer.pop().unwrap_or(at_root),
            Step::Run { text, .. } => {
                let command = command_words(&text);
                let name = command.first().map_or("", |w| spelled::name_of(w));
                let rest = command.get(1..).unwrap_or_default();
                if name == "cd" {
                    at_root = rest.last().is_some_and(|to| is_root(to, at_root));
                } else if let Some(refused) = judged(name, rest, at_root) {
                    return Some(refused);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
