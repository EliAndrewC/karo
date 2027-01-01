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
// A `find /` is not refused but run over the folders that hold what such searches look for (`over_known`, S2831): by what 127 refused ones
// sought, 96 stand there within [`DEEP`], read in 2 s, and the refusal had stopped the rest of each command with the search.
//
// A `find` or an `rg` held to a depth of [`SHALLOW`] walks little and passes; `du -d 1` does not, since that shortens only its print.
// A `pkill -f` of a `find` is refused too: the shell of a session runs `find` as `bfs`, so the pattern stops nothing.
//
// Not read, each a limit: a string given to another shell (`bash -c '...'`), a place held in a variable, backquotes, and an `rg` that
// names no place after a `cd /`, which may be reading a pipe.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};
use karo_project::builds::{or_tools, TOOLS};
use karo_text::regex::build;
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
- a log or state file (`lane.jsonl`, `builder-pool.log`, a plan review's): `find {main}/.git -maxdepth 3 -name '<name>'`; the \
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
    refusals(cmd, base).into_iter().next()
}

// PROCESS: GUESS - a knob: how deep `over_known` searches each folder; 96 of 127 sought names stood within 4, 99 within 5.
const DEEP: usize = 4;

// `cmd` with each `find /` searching the known folders in place of the root, and what its session is told; None where a search of it is not
// written so plainly (a `-maxdepth` of its own gives way: at 6 to 8 such searches took 9 to 33 s where others took 2), or where the same words also stand in a text, which would be changed with them.
pub(super) fn over_known(cmd: &str, base: &Path) -> Option<(String, String)> {
    static ROOT: LazyLock<Regex> =
        LazyLock::new(|| build(r"\b(find|bfs) / +([-(!\\][^|;&\n]*)").expect("a pattern"));
    static DEPTH: LazyLock<Regex> =
        LazyLock::new(|| build(r"-maxdepth +\d+ *").expect("a pattern"));
    if ROOT.find_iter(cmd).map_while(Result::ok).count() != refusals(cmd, base).len() {
        return None;
    }
    let git = crate::guards::guard_file_hooks::main_checkout();
    let builds = or_tools(Path::new(""));
    let mut folders = vec![
        format!("{git}/.git"),
        format!("{git}/.tooling"),
        "/tmp".to_owned(),
        "~/.claude".to_owned(),
        "~/.cache/l7r-tools".to_owned(),
        format!("~/{TOOLS}"),
        format!("~/{}", builds.display()),
    ];
    folders.dedup();
    let folders = folders.join(" ");
    let over = ROOT.replace_all(cmd, |c: &Captures| {
        let rest = DEPTH.replace_all(&c[2], "");
        format!("{} {folders} -maxdepth {DEEP} {rest}", &c[1])
    });
    let told = format!(
        "shell-check: `find /` walks the whole container, so yours searched {folders} alone, {DEEP} levels deep. \
Nothing found means not there, NOT that no such file exists: a project file is found by `git ls-files '*<name>'`; else search the folder that \
holds it. The whole disk: `<your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>`"
    );
    Some((over.into_owned(), told))
}

// The refusal of each search in `cmd`, run from `base`, in the order they run.
fn refusals(cmd: &str, base: &Path) -> Vec<String> {
    let mut out = Vec::new();
    const PROGRAMS: [&str; 6] = ["find", "bfs", "du", "grep", "rg", "pkill"];
    if !PROGRAMS.iter().any(|p| cmd.contains(p)) {
        return out;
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
                    out.push(refused);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
