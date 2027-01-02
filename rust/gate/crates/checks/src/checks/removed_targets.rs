// The second ask of `karo-gate check make-lists --delta`: a make target the change takes away is looked for in the messages, briefs, pages
// and code that still name it, and each line found is refused until it is mended. A command removed had been met one stale message at a
// time, by whoever ran it and failed. Read: `make <target>`, and for a name of more than one word also the name quoted whole or beside
// another target in a list. Records of what was so on a date are left out; a line that must keep the name says `removed-name-ok: <why>`.
// PROCESS: DISAGREEING_DOCUMENTS_SETTLED.wrong_one_corrected

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use karo_gate_core::make_files::target;

// Where a name is looked for, and the records left out of it.
const SEARCHED: &[&str] = &[
    "Makefile",
    "CLAUDE.md",
    "rust",
    "scripts",
    "tests",
    "docs",
    ".settings",
    ".claude",
    ".tooling/templates",
    ":(exclude,glob)**/history.md",
    ":(exclude,glob)**/history/**",
    ":(exclude,glob)**/measurements/**",
    ":(exclude,glob)**/request.md",
    ":(exclude,glob)**/*.jsonl",
    ":(exclude,glob)docs/records/**",
    ":(exclude,glob)docs/generated/**",
    // written by a command from the decisions and the code
    ":(exclude,glob)docs/process/claims-*.json",
    ":(exclude,glob)docs/process/reviewer-notes*",
    ":(exclude,glob)docs/process/reviewer-notes/**",
];
// An audit is dated text, but for the command its reviewer runs at each review date.
const AUDITS: &str = "docs/process/audits/";
const MARK: &str = "removed-name-ok";

// A `git grep` that could not be started, said.
fn not_run(e: impl std::fmt::Display) -> String {
    format!("git grep: {e}")
}

// `git grep` of the tree, its new files too: the lines found, none where nothing matched.
fn grep(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut git = Command::new("git");
    git.arg("-C").arg(root);
    git.args(["grep", "-I", "--untracked", "--no-color"])
        .args(args);
    let done = karo_os::spawn::output(&mut git).map_err(not_run)?;
    match done.status.code() {
        Some(0 | 1) => Ok(String::from_utf8_lossy(&done.stdout).into_owned()),
        _ => Err(format!(
            "git grep: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        )),
    }
}

// The byte of a target's name.
fn of_a_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

// Whether the words before a name make it a command: `make` or `$(MAKE)`, with options and variables between.
fn run_by_make(before: &str) -> bool {
    if !before.ends_with([' ', '\t']) {
        return false;
    }
    let mut words = before.split_ascii_whitespace().rev().peekable();
    while let Some(word) = words.next() {
        if word.ends_with("$(MAKE)") || word.rsplit(|c| !of_a_name(c)).next() == Some("make") {
            return true;
        }
        // an option, a variable, or the folder `-C` takes
        if !(word.starts_with('-') || word.contains('=') || words.peek() == Some(&"-C")) {
            break;
        }
    }
    false
}

// Whether `beside`, the text on one side of a name read outward from it, opens with a list's separator and then another target.
fn listed<'a>(
    mut beside: impl Iterator<Item = char> + 'a,
    targets: &BTreeSet<String>,
    back: bool,
) -> bool {
    let mut parted = false;
    let first = beside.by_ref().find(|&c| {
        parted |= c == ',' || c == '|';
        !matches!(c, ' ' | ',' | '|' | '`' | '"' | '\'')
    });
    let mut word: Vec<char> = first
        .into_iter()
        .chain(beside)
        .take_while(|&c| of_a_name(c))
        .collect();
    if back {
        word.reverse();
    }
    parted && targets.contains(&word.into_iter().collect::<String>())
}

// Whether `line` names the target `name`; `targets` are those a list may hold beside it.
fn names(line: &str, name: &str, targets: &BTreeSet<String>) -> bool {
    // a name of one word is a word of the language too
    let compound = name.contains(['-', '_']);
    line.match_indices(name).any(|(at, _)| {
        let (before, after) = (&line[..at], &line[at + name.len()..]);
        let (last, next) = (before.chars().next_back(), after.chars().next());
        if last.is_some_and(of_a_name) || next.is_some_and(of_a_name) {
            return false;
        }
        let quoted = last == next && matches!(last, Some('`' | '"' | '\''));
        run_by_make(before)
            || compound
                && (quoted
                    || listed(before.chars().rev(), targets, true)
                    || listed(after.chars(), targets, false))
    })
}

// A finding for each line that still names a target of `taken`, the targets on lines the change removes, that no make file holds now.
pub(super) fn named(root: &Path, taken: &BTreeSet<String>) -> Result<Vec<String>, String> {
    if taken.is_empty() {
        return Ok(Vec::new());
    }
    let made = grep(
        root,
        &[
            "-h",
            "-E",
            "^[a-z_][^ =]*:",
            "--",
            "Makefile",
            "scripts/make/*.mk",
        ],
    )?;
    let mut targets: BTreeSet<String> =
        made.lines().filter_map(target).map(str::to_owned).collect();
    let gone: Vec<String> = taken.difference(&targets).cloned().collect();
    if gone.is_empty() {
        return Ok(Vec::new());
    }
    targets.extend(gone.iter().cloned());
    let mut args = vec!["-n", "-F"];
    for name in &gone {
        args.extend(["-e", name.as_str()]);
    }
    args.push("--");
    args.extend(SEARCHED);
    let mut out = Vec::new();
    let rows = grep(root, &args)?;
    let found = rows.lines().filter_map(|row| {
        let mut parts = row.splitn(3, ':');
        Some((parts.next()?, parts.next()?, parts.next()?))
    });
    for (path, at, line) in found {
        if line.contains(MARK) || path.starts_with(AUDITS) && !line.starts_with("command:") {
            continue;
        }
        for name in gone.iter().filter(|n| names(line, n, &targets)) {
            out.push(format!("{path}:{at}: names `{name}`, a make target this change removes: put what replaced it or take the name out; a line that must keep it says `{MARK}: <why>`"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
