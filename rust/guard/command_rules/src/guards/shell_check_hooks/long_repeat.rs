// PROCESS: SHELL_COMMAND_CHECKED_FIRST.long_repeat
//
// A `grep` whose pattern repeats a part more than [`MOST`] times (`.{0,2600}`) is refused, with the same command under `-P`. Without `-P`
// grep turns the whole pattern into a table of states, which grows with the count: 411 MB for each of eight such greps on 2027-01-02, and
// 2.7 GB for one on 2026-12-22, which stopped every container until memguard ended it. Under `-P` it tries the pattern at each place and
// keeps next to nothing. It fills in a second or two, and the memory sampler, which ends a call past its bound (`measure_sampler`'s
// `calls.rs`), looks every ten, so the refusal stands before it (S1121).
//
// The `grep` of a session's shell is a function around a grep of Claude Code's own, and `xargs` starts the machine's; both are read by name.
// `rg` and `grep -F` have no such table.
//
// Not read, each a limit that the sampler's bound is for: a pattern held in a variable or a file, a string given to another shell
// (`bash -c '...'`), a script's own grep, and a count made of two (`(.{100}){30}`).

use std::sync::LazyLock;

use fancy_regex::Regex;

use super::disk_walk::command_words;
use karo_text::regex::build;
use karo_text::spelled;
use karo_tree_walk::disk::Given;
use karo_tree_walk::tree::{steps, Step};

// PROCESS: SHELL_COMMAND_CHECKED_FIRST.long_repeat
// PROCESS: GUESS - a knob: the most times a part may be repeated.
const MOST: usize = 200;

// The tests of `find` that run a program.
const EXEC: [&str; 4] = ["-exec", "-execdir", "-ok", "-okdir"];

// The one-letter options of grep that take a value.
const VALUED: &str = "efmABCdD";

static COUNT: LazyLock<Regex> = LazyLock::new(|| build(r"\{\d*,?(\d*)\\?\}").expect("a pattern"));
static EXTENDED: LazyLock<Regex> = LazyLock::new(|| {
    build(r"(?<=\s)(?:--extended-regexp(?=\s)|-([A-DF-OQ-Za-df-z]*)E(?=[A-Za-z]*(?:\s|$)))")
        .expect("a pattern")
});
static BASIC: LazyLock<Regex> =
    LazyLock::new(|| build(r"(?<=\s)(?:--basic-regexp\s|-G\s)").expect("a pattern"));
static NAME: LazyLock<Regex> = LazyLock::new(|| build(r"\b(?:e?grep)(?=\s)").expect("a pattern"));

// Whether `pattern` holds a count past [`MOST`], its braces bare (an extended pattern) or behind a backslash (a basic one).
fn repeats(pattern: &str, extended: bool) -> bool {
    COUNT.find_iter(pattern).flatten().any(|m| {
        let escaped = pattern[..m.start()]
            .bytes()
            .rev()
            .take_while(|b| *b == b'\\')
            .count()
            % 2
            == 1;
        let counts = m.as_str().split(|c: char| !c.is_ascii_digit());
        escaped != extended && counts.flat_map(str::parse::<usize>).any(|n| n > MOST)
    })
}

// `pattern` as `-P` reads it: a basic pattern's brackets, bars and counts lose their backslash and its bare ones get one, and a word's
// edge (`\<`, `\>`) is `\b` there. What stands in `[...]` is left as it is, but for a backslash, which is a plain letter there and not under `-P`.
fn for_perl(pattern: &str, extended: bool) -> String {
    let mut out = String::new();
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('<' | '>') => out.push_str(r"\b"),
                Some(n) if !extended && "(){}|+?".contains(n) => out.push(n),
                Some(n) => out.extend(['\\', n]),
                None => out.push('\\'),
            },
            '[' => {
                out.push('[');
                out.extend(chars.next_if_eq(&'^'));
                // a `]` that comes first is a letter of the set
                out.extend(chars.next_if_eq(&']'));
                while let Some(n) = chars.next() {
                    out.push(n);
                    match n {
                        // `\n` and `\t` are meant as `-P` reads them
                        '\\' if !chars.peek().is_some_and(|p| "\\nrt".contains(*p)) => {
                            out.push('\\');
                        }
                        '\\' => out.extend(chars.next()),
                        // a class of letters, `[:alpha:]`, closes with its own bracket
                        '[' if chars.peek() == Some(&':') => {
                            for l in chars.by_ref() {
                                out.push(l);
                                if l == ']' {
                                    break;
                                }
                            }
                        }
                        ']' => break,
                        _ => {}
                    }
                }
            }
            c if !extended && "(){}|+?".contains(c) => out.extend(['\\', c]),
            c => out.push(c),
        }
    }
    out
}

// The command `text` with its grep under `-P`; None where it has several patterns, or its one does not stand in it as grep is given it.
fn under_perl(text: &str, patterns: &[&String], extended: bool) -> Option<String> {
    // the machine's grep takes one pattern under `-P`
    let [p] = patterns else { return None };
    if !text.contains(p.as_str()) {
        return None;
    }
    let out = text.replacen(p.as_str(), &for_perl(p, extended), 1);
    // the words before the first pattern alone, so that a pattern that reads like an option is not taken for one
    let named = NAME.find(&out).ok()??;
    let (before, after) = out.split_at(named.end());
    let before = format!("{}grep", &before[..named.start()]);
    if !extended {
        return Some(format!("{before} -P{}", BASIC.replace(after, "")));
    }
    Some(match EXTENDED.find(after).ok().flatten() {
        Some(at) => {
            let letters = at.as_str().strip_suffix('E').unwrap_or("-");
            format!(
                "{before}{}{letters}P{}",
                &after[..at.start()],
                &after[at.end()..]
            )
        }
        None => format!("{before} -P{after}"),
    })
}

// The refusal of the command `text` of `cmd`, or None.
fn judged(text: &str, cmd: &str) -> Option<String> {
    let mut words = command_words(text);
    // `find ... -exec grep ...`
    if matches!(
        words.first().map(|w| spelled::name_of(w)),
        Some("find" | "bfs")
    ) {
        let at = words.iter().position(|w| EXEC.contains(&w.as_str()))?;
        words.drain(..=at);
        words.drain(..spelled::command_at(&words));
    }
    let (program, rest) = words.split_first()?;
    let name = spelled::name_of(program);
    if !matches!(name, "grep" | "egrep") {
        return None;
    }
    let given = Given::of(rest, VALUED);
    if given.has(&["P", "--perl-regexp", "F", "--fixed-strings"]) {
        return None;
    }
    let extended = name == "egrep" || given.has(&["E", "--extended-regexp"]);
    let mut patterns: Vec<&String> = given
        .options
        .iter()
        .filter(|(n, _)| matches!(n.as_str(), "e" | "--regexp"))
        .map(|(_, v)| v)
        .collect();
    if patterns.is_empty() && !given.has(&["f", "--file"]) {
        patterns.extend(given.operands.first());
    }
    if !patterns.iter().any(|p| repeats(p, extended)) {
        return None;
    }
    // a `$(...)` in it is read out of its text, so that the text is no longer what was typed
    let typed = Some(text.trim()).filter(|t| cmd.contains(t));
    let run = typed.and_then(|t| under_perl(t, &patterns, extended));
    let run = run.map_or_else(
        || "Give it `-P` in place of `-E`, where `{}`, `()`, `|`, `+` and `?` need no backslash, and several `-e` patterns joined by `|` into one.".to_owned(),
        |run| format!("The same under -P, which holds next to nothing:\n\n    {run}\n"),
    );
    Some(format!(
        "BLOCKED: this `{name}` repeats a part more than {MOST} times, for which it fills hundreds of megabytes in seconds, and every session's \
work can stop. {run}\nEscape: `<your command>  # SHELL_CHECK_OK: <reason: 2+ words, 8+ characters>`"
    ))
}

// The rule's problem with `cmd`, or None.
pub(super) fn long_repeat(cmd: &str) -> Option<String> {
    if !cmd.contains("grep") || !cmd.contains('{') {
        return None;
    }
    steps(cmd).iter().find_map(|step| match step {
        Step::Run { text, .. } => judged(text, cmd),
        Step::Open | Step::Close => None,
    })
}

#[cfg(test)]
mod tests;
