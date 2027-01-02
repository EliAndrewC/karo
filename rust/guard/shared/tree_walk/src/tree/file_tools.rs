// The writes of one segment: the files that a program's words name and those its redirects open.

use karo_text::regex::Lazy;

use super::env::{expand, resolve, substituted, words, Env};
use super::known::{known_place, Known};
use super::posix::normpath;
use super::python::{program_reads, python_c, Program, PYTHON};
use super::quoted::strip_quote_chars;
use super::redirect::redirects;
use super::{git, make_dir, options, py_c, re};

pub(super) const FILE_TOOLS_ALL: [&str; 12] = [
    "vim", "vi", "nano", "emacs", "tee", "touch", "mkdir", "rmdir", "rm", "mv", "chmod", "chown",
];
// The tools that change a file's mode, times or directory but never its text: a guard file `chmod +x`ed is not rewritten.
pub const NOT_TEXT: [&str; 5] = ["chmod", "chown", "touch", "mkdir", "rmdir"];
// The tools that write where they put what they copy, and none of their sources (`options`).
pub(super) const FILE_TOOLS_LAST: [&str; 4] = ["cp", "ln", "install", "rsync"];

// A chmod mode: octal, or symbolic clauses (`u+x`, `go-w,a+r`, `-x`). It has no gate: only a chmod's words reach it.
pub(super) static CHMOD_MODE: Lazy = Lazy::new(
    |_| true,
    || re(r"^(?:[0-7]{1,4}|[ugoa]*[-+=][rwxXstugo]*(?:,[ugoa]*[-+=][rwxXstugo]*)*)$"),
);
// A write's target, whether the command named it (`named`) or it lands where the shell stands (`shell`), and what the walk knows of a
// target it cannot resolve.
pub(super) type Write = (Option<String>, &'static str, Known);

// The paths a file tool writes: the files its words name (`options`), its redirects' apart.
pub(super) fn tool_paths<'a>(tool: &str, toks: &[&'a str]) -> Vec<&'a str> {
    // a redirect's words are the redirect's (`redirects` reads them), no file of the tool's: an operator, with its target the next
    // word where the operator stands alone (`tee -a a >> b` writes no file named `>>`)
    let mut target_next = false;
    let args: Vec<&str> = toks[1..]
        .iter()
        .copied()
        .filter(|t| {
            if std::mem::replace(&mut target_next, false) {
                return false;
            }
            let op = t.trim_start_matches(|c: char| c.is_ascii_digit());
            let op = op.strip_prefix('&').unwrap_or(op);
            let rest = op
                .strip_prefix(">>")
                .or_else(|| op.strip_prefix(">|"))
                .or_else(|| op.strip_prefix('>'))
                .or_else(|| op.strip_prefix('<').filter(|r| !r.starts_with('<')));
            match rest {
                Some("") => {
                    target_next = true;
                    false
                }
                Some(_) => false,
                None => !t.contains("<<"),
            }
        })
        .collect();
    options::written(tool, &args)
}

pub(super) fn path_write(p: &str, env: &Env, home: &str, eff: Option<&str>) -> Write {
    let bare = strip_quote_chars(p);
    match expand(bare, env, home) {
        Some(e) if e.starts_with('/') => (Some(normpath(&e)), "named", Known::Shell),
        // a word whose known part is absolute names its place, a variable the command sets included (`$R/out.$n`)
        None => (
            None,
            if substituted(bare, env, home).starts_with('/') {
                "named"
            } else {
                "shell"
            },
            known_place(bare, env, home, eff),
        ),
        Some(_) => (resolve(bare, env, home, eff), "shell", Known::Shell),
    }
}

// Whether a perl switch cluster edits in place (`-i`, `-pi`, `-i.bak`, `-pi.orig`): the switches before its `i` take no argument, so
// `-Ilib` (an include path) and `-Mstrict` (a module) are not one; `-0` and `-l` may hold an octal number (`-0777pi`).
pub(super) fn perl_in_place(token: &str) -> bool {
    let Some(cluster) = token.strip_prefix('-').filter(|c| !c.starts_with('-')) else {
        return false;
    };
    cluster
        .trim_start_matches(|c| "pnlaswWtTcuU01234567".contains(c))
        .starts_with('i')
}

// Whether a sed option edits in place, alone or in a cluster (`-i`, `-i.bak`, `-Ei`, `-ni`, `--in-place=.bak`): the switches before
// its `i` take no argument, so `-ei` (a script) is not one.
pub(super) fn sed_in_place(token: &str) -> bool {
    token.starts_with("--in-place")
        || token.strip_prefix('-').is_some_and(|c| {
            c.trim_start_matches(|c| "nErsuz".contains(c))
                .starts_with('i')
        })
}

// Whether the program `tool`, handed `args`, writes files it is told of by name: `sed` and `perl` only in place.
pub(super) fn writes_files(tool: &str, args: &[&str]) -> bool {
    match tool {
        "sed" => args.iter().any(|t| sed_in_place(t)),
        "perl" => args.iter().any(|t| perl_in_place(t)),
        _ => {
            tool == "truncate" || FILE_TOOLS_ALL.contains(&tool) || FILE_TOOLS_LAST.contains(&tool)
        }
    }
}

// Every write in one segment.
pub(super) fn writes_in(
    seg: &str,
    programs: &[Program],
    env: &Env,
    home: &str,
    eff: Option<&str>,
) -> Vec<Write> {
    let mut found_writes = Vec::new();
    let toks = words(seg);
    if let Some(head) = toks.first() {
        // the program by its name, however the command spells it: read by its bare word alone, `/usr/bin/git worktree add` and
        // `\git checkout` would pass every guard
        let base = karo_text::spelled::name_of(head);
        if base == "git" {
            found_writes.extend(git::git_write(&toks, env, home, eff));
        } else if base == "make" {
            // where its own `-C`s put it
            found_writes.push(make_dir::make_place(&toks, env, home, eff));
        } else if let Some(at) = python_c(&toks).filter(|_| PYTHON.is_match(base)) {
            // a program that only reads stays in the walk marked "read": no guard's verdict counts it as a write, but the guards that
            // read a walk's targets for where a command lands (house style, gm-tree) still see it. `walk` makes it a write again beside
            // a stdin program it cannot read
            let how = if program_reads(toks.get(at + 1), programs, eff) {
                "read"
            } else {
                "shell"
            };
            // a program writing only through `sys.argv` reads where it stands and writes each word it names
            let placed = (how == "shell")
                .then(|| py_c::argv_places(&toks, at, programs, env, home, eff))
                .flatten();
            let how = if placed.is_some() { "read" } else { how };
            found_writes.push((eff.map(str::to_owned), how, Known::Shell));
            found_writes.extend(placed.into_iter().flatten());
        } else if base == "dd" {
            // `dd of=F` writes F, named in its operand
            found_writes.extend(
                toks[1..]
                    .iter()
                    .filter_map(|t| t.strip_prefix("of="))
                    .map(|p| path_write(p, env, home, eff)),
            );
        } else if writes_files(base, &toks[1..]) {
            found_writes.extend(
                tool_paths(base, &toks)
                    .into_iter()
                    .map(|p| path_write(p, env, home, eff)),
            );
        }
    }
    for target in redirects(seg) {
        found_writes.push(path_write(target, env, home, eff));
    }
    found_writes
}
