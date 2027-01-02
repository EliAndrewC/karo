// A SCRIPT'S CARGO GOES ROUND NEITHER CHECK OF OURS (S3797). Two places ask what a cargo compiles and refuse a copy of the tools:
// `scripts/gates/placed/cargo`, which a script meets by the name `cargo`, and the compiler wrapper `scripts/gates/rustc-placed.sh`, which a
// cargo called by its full path meets. Two forms meet neither: a full path where the script sets a compiler wrapper, or drops ours from the
// environment, since cargo then asks ours nothing; and any cargo under a `KARO_BUILD_SLOT_HELD` set by hand, which both take for a build that
// was asked already. Of 4,668 scripts kept on 2027-01-02 this stops 6: three renamed copies of a launcher, which compile the tools, and two
// trials of the places themselves, on toy crates.
//
// EVERY SESSION IS HELD TO IT, a builder or not: the two checks are everybody's, and two of those three copies were a coordinator's.
//
// WHAT IS BUILT IS NOT JUDGED HERE: the form is refused, and the plain `cargo` it is told to call judges that, by `tool-compile.sh`. So a toy
// crate's build is asked the same rewrite, and passes after it with its own wrapper still set. A plain `test` or `check` passes, as it does there.
//
// READ: each script a call runs, as it stands on the disk or as the call writes it, and each script that one runs. A cargo typed in the
// command is refused by the make-only guard. The project's own scripts ([`OURS`]) are not read: a launcher holds its place by that mark.
// Not seen: a script named by no ending that this call did not write, one fed to an interpreter as a heredoc, and a call a program
// puts together from parts. The escape, recorded: `BUILDER_CONFINE_OK`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_text::regex::{build, Lazy};
use karo_text::shape::strip_heredocs;

use super::trial::{runs, CD, WROTE};

// Where the project's own scripts stand, in a tree or a copy of one.
const OURS: [&str; 3] = ["scripts/gates/", "scripts/hooks/", "tests/hooks/"];

// Cargo's words that build a program, and those that only test or check, which the two checks refuse optimized alone.
const BUILDS: [&str; 7] = ["b", "build", "r", "run", "rustc", "install", "bench"];
const CHECKS: [&str; 9] = [
    "t", "test", "c", "check", "clippy", "d", "doc", "rustdoc", "fix",
];

// What stands before a script that a command starts.
const STARTERS: [&str; 14] = [
    ".", "source", "exec", "nohup", "setsid", "nice", "ionice", "timeout", "time", "env",
    "command", "then", "do", "else",
];

// A compiler wrapper set, to nothing too, or ours taken from the environment.
static WRAPS: Lazy = Lazy::new(
    |t| t.contains("RUSTC_WRAPPER") || t.contains("rustc-wrapper"),
    || {
        build(r"(?<!\$)\b(?:CARGO_BUILD_)?RUSTC_WRAPPER(?:\s*=(?!=)|:\s*[^\s\-+=?])|(?:-u\s*|--unset=|\bpop\(|\b(?:unset|del)\b[^\n;&|]*\s)CARGO_BUILD_RUSTC_WRAPPER|rustc-wrapper\s*=")
            .expect("the wrapper's pattern")
    },
);
// The mark of a build that has its place, set to something.
static HOLDS: Lazy = Lazy::new(
    |t| t.contains("KARO_BUILD_SLOT_HELD"),
    || {
        build(r"(?<!\$)\bKARO_BUILD_SLOT_HELD(?:=[^=\s;&|)]|\s+=\s*[^=\s]|:\s*[^\s\-+=?])")
            .expect("the mark's pattern")
    },
);

// Each name of `text` that is given a word, and that word. Split by hand: a pattern took most of the time of a long script.
fn named(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.match_indices('=').filter_map(|(at, _)| {
        let left = text[..at].trim_end_matches([' ', '\t']);
        let name = &left[left
            .trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_')
            .len()..];
        let right = text[at + 1..].trim_start_matches([' ', '\t']);
        let ends = |c: char| c.is_whitespace() || ";&|()".contains(c);
        let word = right.split(ends).next()?;
        (!name.is_empty() && !word.is_empty()).then_some((name, word))
    })
}

// Each script that `text` names.
fn scripts(text: &str) -> impl Iterator<Item = &str> {
    let words = text.split(|c: char| c.is_whitespace() || ";&|<>()=".contains(c));
    words
        .map(|w| w.trim_end_matches([':', '.', '`', '"', '\'']))
        .filter(|w| [".sh", ".py", ".pl"].iter().any(|e| w.ends_with(e)))
}

// `text` as its words are read: no comment line, no text that only a heredoc or a Python string of lines holds, a line carried on joined,
// no quotes or braces, a list's words apart, and a name that opens a path in place of its value.
fn clean(text: &str) -> String {
    let own = strip_heredocs(&text.replace("\"\"\"", "'''"));
    let own: Vec<&str> = own.split("'''").step_by(2).collect();
    let kept: Vec<&str> = own
        .iter()
        .flat_map(|part| part.lines())
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect();
    let said = kept
        .join("\n")
        .replace("\\\n", " ")
        .replace(",\n", " ")
        .replace(['"', '\'', '{', '}'], "")
        .replace([',', '[', ']'], " ");
    if !said.contains('$') {
        return said;
    }
    let values: BTreeMap<&str, &str> = named(&said).collect();
    let mut parts = said.split('$');
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let value = part
            .split_once('/')
            .and_then(|(name, _)| Some((name, values.get(name)?)));
        match value {
            Some((name, value)) => out.extend([value, &part[name.len()..]]),
            None => out.extend(["$", part]),
        }
    }
    out
}

// What a script finds set around it: a compiler wrapper not ours, and the mark of a place held.
#[derive(Clone, Copy, Default)]
struct Set {
    wraps: bool,
    holds: bool,
}

impl Set {
    // With what `text`, read by [`clean`], sets besides.
    fn with(self, text: &str) -> Set {
        Set {
            wraps: self.wraps || WRAPS.is_match(text),
            holds: self.holds || HOLDS.is_match(text),
        }
    }

    // The first cargo of `text` that compiles and meets neither check, as it is written there.
    fn past(self, text: &str) -> Option<String> {
        if !(self.holds || self.wraps || text.contains(" -i ")) || !text.contains("cargo") {
            return None;
        }
        let paths: BTreeSet<&str> = named(text)
            .filter(|(_, word)| word.ends_with("/cargo"))
            .map(|(name, _)| name)
            .collect();
        // the account's own folder put ahead of ours, or its toolchain's
        let ahead = text.contains(".cargo/bin:") || text.contains("rustup run");
        text.split(['\n', ';', '&', '|', '(', ')', '`'])
            .find_map(|part| {
                let words: Vec<&str> = part.split_whitespace().collect();
                let at = words.iter().position(|w| {
                    *w == "cargo"
                        || w.ends_with("/cargo")
                        || paths.contains(w.trim_start_matches('$'))
                })?;
                let full = (words[at] != "cargo" || ahead) && !words[at].ends_with("placed/cargo");
                let bare = words[..at].contains(&"env") && words[..at].contains(&"-i");
                // one that is only said
                let said = matches!(words[0], ":" | "echo" | "printf");
                let goes = self.holds || (full && (self.wraps || bare));
                (goes && !said && compiles(&words[at + 1..])).then(|| words.join(" "))
            })
    }
}

// Whether cargo's words `args` compile what the two checks may refuse, by the first that is no option and no option's value.
fn compiles(args: &[&str]) -> bool {
    let mut rest = args.iter();
    while let Some(w) = rest.next() {
        if ["-Z", "-C", "--config", "--color"].contains(w) {
            rest.next();
        } else if !w.starts_with(['-', '+']) {
            let mut own = args.iter().take_while(|a| **a != "--");
            let optimized =
                own.any(|a| matches!(*a, "--release" | "-r") || a.starts_with("--profile"));
            return BUILDS.contains(w) || (CHECKS.contains(w) && optimized);
        }
    }
    false
}

// Whether a command of `body` starts the script at `path`, or sources it: its first word that is no starter, no starter's option or number, and
// no assignment.
fn starts(body: &str, path: &str) -> bool {
    body.split(['\n', ';', '&', '|', '(', ')', '`'])
        .any(|part| {
            let mut words = part.split_whitespace();
            let first = words.find(|w| {
                let plain = STARTERS.contains(w) || w.contains('=') || w.starts_with('-');
                !plain && !w.starts_with(|c: char| c.is_ascii_digit())
            });
            first == Some(path)
        })
}

// The script that `cmd`, typed in `dir`, runs or has run, and its first cargo that meets neither check.
pub(super) fn found(cmd: &str, dir: &Path) -> Option<(PathBuf, String)> {
    let mut seen = BTreeSet::new();
    let mut open = vec![(cmd.to_owned(), Set::default(), dir.to_path_buf())];
    while let Some((text, set, mut dir)) = open.pop() {
        let body = clean(&text);
        let set = set.with(&body);
        if let Some(to) = CD.captures(&body).filter(|to| !to[1].starts_with('$')) {
            dir = dir.join(&to[1]);
        }
        let wrote: Vec<(String, String)> = WROTE
            .captures_iter(&text)
            .map_while(Result::ok)
            .map(|c| (clean(&format!("{text}\n{}", &c[1])), c[3].to_owned()))
            .filter_map(|(path, text)| Some((path.lines().last()?.to_owned(), text)))
            .collect();
        let named: BTreeSet<&str> = scripts(&body)
            .chain(wrote.iter().map(|(p, _)| p.as_str()))
            .collect();
        for path in named {
            let file = dir.join(path);
            if OURS.iter().any(|o| path.contains(o)) || seen.contains(&file) {
                continue;
            }
            let own = wrote.iter().rfind(|(p, _)| p == path);
            let Some(text) = own.map_or_else(
                || std::fs::read_to_string(&file).ok(),
                |(_, t)| Some(t.clone()),
            ) else {
                continue;
            };
            if !runs(&body, path) && !starts(&body, path) {
                continue;
            }
            seen.insert(file.clone());
            // nothing in it to judge, nor to go on to
            if !text.contains("cargo") && scripts(&text).next().is_none() {
                continue;
            }
            let read = clean(&text);
            if let Some(call) = set.with(&read).past(&read) {
                return Some((file, call));
            }
            open.push((text, set, dir.clone()));
        }
    }
    None
}

// PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
// The refusal of a call `cmd`, any session's, that runs a script whose cargo meets neither check; None passes it.
pub(super) fn verdict(event: &Event, session: &Session, cmd: &str) -> Option<Vec<Answer>> {
    if scripts(cmd).next().is_none() && !cmd.contains("<<") {
        return None;
    }
    let (file, call) = found(cmd, Path::new(field(&event.input, "cwd")))?;
    let rules = ["own-cargo-ok", "BUILDER_CONFINE_OK-no-reason", "own-cargo"];
    let text = refusal(&file, &call);
    super::unless_escaped(event, session, (cmd, super::TOKEN), rules, text)
}

fn refusal(file: &Path, call: &str) -> String {
    format!(
        "BLOCKED (builder-confine): {} runs `{call}` past the checks that keep the tools compiled for develop alone: a cargo by its full path with a compiler wrapper set or ours dropped, or any under a KARO_BUILD_SLOT_HELD set by hand.\n\nCall plain `cargo` there and leave KARO_BUILD_SLOT_HELD unset: it may keep a RUSTC_WRAPPER of its own, and waits for its place by itself.\n\nAnother need: {}=\"<reason: 2+ words, 8+ characters>\" in the command.",
        file.display(),
        super::TOKEN
    )
}
