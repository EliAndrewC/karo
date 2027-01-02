// What a command's own variables hold: each assignment read in order, a word with them substituted, and the path it comes to.

use std::collections::HashMap;

use fancy_regex::Captures;

use karo_text::regex::Lazy;
use karo_text::room::Room;
use karo_text::shape::strip_heredocs;

use super::posix::{join, normpath};
use super::quoted::{assigned_word, strip_quote_chars, unheld};
use super::{bind, marks, re};

// Each pattern of the walk is built only for a text that could match it (`Lazy`): its gate is a literal every match holds.
// `ASSIGN` is an assignment at a command's start, a loop's, an `if`'s and a function's body's too, behind `export`, `local`,
// `declare`, `typeset` or `readonly` alike. It should also ask that no `$` stands before its `{` and that `do`, `then` and `else` are
// whole words, but a lookaround or a word boundary would put it on fancy-regex's slow backtracking machine instead of the regex
// crate's automaton, so `assignments` asks both of each match (`tests/looks.rs` holds the two equal).
pub(super) static ASSIGN: Lazy = Lazy::new(
    |t| t.contains('='),
    || {
        re(
            r#"(?:^|[;&|\n(]|\{|(?:do|then|else)\s)\s*(?:(?:export|local|declare|typeset|readonly)\s+(?:-\w+\s+)*)?([A-Za-z_]\w*)=(?:"([^"\n]*)"|'([^'\n]*)'|([^\s;&|)]*))"#,
        )
    },
);

// Each assignment of `text`, in order: the leftmost match of `ASSIGN` from where the last ended. A match that the look before its
// start refuses is tried again a character on (its first character is a `{`, `d`, `t` or `e`, one byte).
pub(super) fn assignments(text: &str) -> impl Iterator<Item = Captures<'_>> {
    let r = ASSIGN.on(text);
    let mut at = 0;
    std::iter::from_fn(move || {
        while let Some(c) = r?.captures_from_pos(text, at).ok().flatten() {
            let whole = c.get(0).map_or(text.len()..text.len(), |m| m.range());
            if look_refuses(text, whole.start, true) {
                at = whole.start + 1;
                continue;
            }
            at = whole.end;
            return Some(c);
        }
        None
    })
}

// Whether what stands before a match's start refuses it, for a pattern that opens with a separator, a `{` or a `do`, `then` or
// `else`, told apart by the match's first character: a word is refused behind a word character, as `\b` would, and with `brace` a
// `{` is refused behind a `$`, as `(?<!\$)` would. The text's first character has nothing before it, so nothing refuses there.
pub(super) fn look_refuses(text: &str, start: usize, brace: bool) -> bool {
    let before = text[..start].chars().next_back();
    match text.as_bytes().get(start) {
        Some(b'{') => brace && before == Some('$'),
        Some(b'd' | b't' | b'e') => before.is_some_and(is_word),
        _ => false,
    }
}

// A word character as a pattern's `\w` and `\b` read it - Unicode's, so `é` and a combining mark are and `²` is not.
pub(super) fn is_word(c: char) -> bool {
    if c.is_ascii() {
        c.is_ascii_alphanumeric() || c == '_'
    } else {
        WORD.is_match(c.encode_utf8(&mut [0; 4]))
    }
}
// A word character beyond ASCII. It has no gate: `is_word` hands it a single character, so there is nothing to spare.
pub(super) static WORD: Lazy = Lazy::new(|_| true, || re(r"^\w$"));
// A read: `${NAME}`, `$NAME` or `${NAME<op>WORD}` with a default op `-`, `:-`, `=`, `:=` (groups 3 to 5). Its word is one the walk
// holds whole, with no brace, `$` or backquote, since a nested read is resolved by the pass before.
pub(super) static VAR: Lazy = Lazy::new(
    |t| t.contains('$'),
    || re(r"\$\{(\w+)\}|\$(\w+)|\$\{(\w+)(:?[-=])([^{}$`]*)\}"),
);
// A `\` and the newline after it, which bash drops so the line goes on, past an even run of `\` before it: an escaped backslash,
// after which the newline ends the command. Unread, `cp /tmp/a \` and the mirror's `b` on the next line are two commands, and the
// write of `b` is unseen. That no `\` precedes the match is read by `joined`, so the pattern stays on the regex crate's automaton.
pub(super) static CONTINUED: Lazy = Lazy::new(|t| t.contains("\\\n"), || re(r"((?:\\\\)*)\\\n"));
// An assignment's value that is a `$(mktemp ...)` (or backquoted), its arguments the capture. That `mktemp` ends its word is read by
// `mktemp_call`, so the pattern stays on the regex crate's automaton.
pub(super) static MKTEMP: Lazy = Lazy::new(
    |t| t.contains("mktemp"),
    || re(r#"^["']?(?:\$\(|`)\s*mktemp([^()`\n]*?)\s*(?:\)|`)"#),
);

// The `$(mktemp ...)` a value opens with, or None where a word character follows `mktemp`. The pattern can match at one place only,
// so a refused match needs no second try.
pub(super) fn mktemp_call(value: &str) -> Option<Captures<'_>> {
    let c = MKTEMP.captures(value)?;
    let after = c.get(1).and_then(|m| value[m.start()..].chars().next());
    (!after.is_some_and(is_word)).then_some(c)
}
// An assignment's value that is a `$(dirname ...)` or `$(basename ...)`, its text the capture.
pub(super) static DIR_BASE: Lazy = Lazy::new(
    |t| t.contains("dirname") || t.contains("basename"),
    || re(r#"^["']?(?:\$\(|`)\s*((?:dirname|basename)\s[^()`\n]*?)\s*(?:\)|`)"#),
);
pub(super) static FUNCTION_DEF: Lazy =
    Lazy::new(|t| t.contains('('), || re(r"^\s*[\w-]+\s*\(\s*\)"));
pub(super) static ASSIGNMENT_WORD: Lazy = Lazy::new(|t| t.contains('='), || re(r"^[A-Za-z_]\w*="));
// The text with each `\`-continued line joined to the next, as bash reads it: each match of `CONTINUED` with no `\` before it gives
// way to its run of escaped backslashes, and one with a `\` before it is tried again a character on.
pub(super) fn joined(text: &str) -> String {
    let Some(r) = CONTINUED.on(text) else {
        return text.to_owned();
    };
    let (mut out, mut from, mut at) = (String::new(), 0, 0);
    while let Some(c) = r.captures_from_pos(text, at).ok().flatten() {
        let whole = c.get(0).map_or(text.len()..text.len(), |m| m.range());
        if text[..whole.start].ends_with('\\') {
            at = whole.start + 1;
            continue;
        }
        out.push_str(&text[from..whole.start]);
        out.push_str(c.get(1).map_or("", |m| m.as_str()));
        (from, at) = (whole.end, whole.end);
    }
    out + &text[from..]
}

pub(super) type Env = HashMap<String, String>;

// Where `mktemp` with these arguments makes its file or directory, as coreutils does it: in the temp directory - `$TMPDIR`, the
// command's own or the process's, else `/tmp` - or in the one `-p DIR` or `--tmpdir=DIR` names (`-t` prefers `$TMPDIR` to `-p`); a
// template given without `-p`, `-t` or `--tmpdir`, bare or with a directory, is itself the path. None where that path is relative: it
// lands where the shell stands as mktemp runs, which the reading of an assignment does not know.
pub(super) fn mktemp_place(args: &str, env: &Env, home: &str) -> Option<String> {
    let mut words = args.split_whitespace().map(strip_quote_chars);
    let (mut dir, mut tmpdir, mut t_flag, mut template) = (None, false, false, None);
    while let Some(w) = words.next() {
        if let Some(d) = w.strip_prefix("--tmpdir=") {
            (dir, tmpdir) = (Some(d), true);
        } else if w == "--tmpdir" {
            tmpdir = true;
        } else if w.starts_with("--") {
        } else if let Some(cluster) = w.strip_prefix('-').filter(|c| !c.is_empty()) {
            t_flag |= cluster.contains('t');
            if let Some(k) = cluster.find('p') {
                let glued = &cluster[k + 1..];
                dir = if glued.is_empty() {
                    words.next()
                } else {
                    Some(glued)
                };
                tmpdir = true;
            }
        } else {
            template = Some(w);
        }
    }
    let temp = env
        .get("TMPDIR")
        .cloned()
        .or_else(|| karo_text::env::opt("TMPDIR"))
        .filter(|d| !d.is_empty());
    let dir = dir.map(str::to_owned);
    let base = if t_flag { temp.or(dir) } else { dir.or(temp) };
    let place = match template {
        Some(t) if !tmpdir && !t_flag => t.to_owned(),
        t => join(
            &base.unwrap_or_else(|| "/tmp".to_owned()),
            t.unwrap_or("tmp.XXXXXXXXXX"),
        ),
    };
    expand(&place, env, home)
        .filter(|p| p.starts_with('/'))
        .map(|p| normpath(&p))
}

// A token with its variables and `~` substituted, or None where something in it cannot be.
pub(super) fn expand(token: &str, env: &Env, home: &str) -> Option<String> {
    let token = substituted(token, env, home);
    (!token.contains('$') && !token.contains('`')).then_some(token)
}

// A token with every variable the command sets, and `~`, substituted; the rest left as written.
pub(super) fn substituted(token: &str, env: &Env, home: &str) -> String {
    let word = unheld(token);
    let word = marks::unmarked(&word); // drops the split marks of a bare read, which only `py_c` reads
    let token: &str = &word;
    let mut token = token
        .strip_prefix('~')
        .map_or_else(|| token.to_owned(), |rest| format!("{home}{rest}"));
    let mut room = Room::default();
    for _ in 0..6 {
        if !token.contains('$') {
            break;
        }
        token = VAR
            .replace_all(&token, |c: &Captures| {
                let read = c.get(0).map_or("", |m| m.as_str());
                // every reading of VAR names its variable in group 1, 2 or 3
                let name = c.get(1).or_else(|| c.get(2)).or_else(|| c.get(3));
                let Some(value) = name.and_then(|n| env.get(n.as_str())) else {
                    return read.to_owned();
                };
                // a default: `:-` and `:=` take it for an empty value, `-` and `=` only for an unset one, as bash does
                match (c.get(4), c.get(5)) {
                    (Some(op), Some(word)) if value.is_empty() && op.as_str().starts_with(':') => {
                        strip_quote_chars(word.as_str()).to_owned()
                    }
                    _ if room.fits(value.len()) => value.clone(),
                    _ => read.to_owned(),
                }
            })
            .into_owned();
    }
    token
}

// `NAME=value` assignments at command positions, resolved through each other in order.
pub(super) fn env_from(cmd: &str, start: Option<&str>, home: &str) -> Env {
    // `OLDPWD` is unset in the Bash tool's shell until a `cd` sets it, which the walk does
    let mut env = Env::from([
        ("HOME".to_owned(), home.to_owned()),
        ("OLDPWD".to_owned(), String::new()),
    ]);
    // the environment's `CDPATH`, which a `cd` reads as the command's own; an assignment below overrides it
    if let Some(cdpath) = karo_text::env::opt("CDPATH") {
        env.insert("CDPATH".to_owned(), cdpath);
    }
    if let Some(c) = start {
        env.insert("PWD".to_owned(), c.to_owned());
    }
    // the heredoc pattern is built only where a heredoc could open: every match of it holds `<<`
    let text = joined(&if cmd.contains("<<") {
        strip_heredocs(cmd)
    } else {
        cmd.to_owned()
    });
    for c in assignments(&text) {
        let Some(named) = c.get(1) else { continue };
        // the shell's word from the `=` on, its quoted parts held as the walk holds them, so a quoted blank does not cut it
        let value = assigned_word(&text[named.end() + 1..]);
        // a `$(mktemp ...)` is the place mktemp makes: unread, `T=$(mktemp -d); git clone -q . $T/clone` standing in the mirror
        // would be a write of the mirror
        let made = mktemp_call(&text[named.end() + 1..])
            .and_then(|k| mktemp_place(k.get(1).map_or("", |m| m.as_str()), &env, home))
            .or_else(|| {
                DIR_BASE
                    .captures(&text[named.end() + 1..])
                    .and_then(|k| bind::dir_base(k.get(1).map_or("", |m| m.as_str()), &env, home))
            });
        let expanded = made.unwrap_or_else(|| {
            expand(&value, &env, home).unwrap_or_else(|| unheld(&value).into_owned())
        });
        env.insert(named.as_str().to_owned(), expanded);
    }
    env
}

// Each `$(mktemp ...)`, `$(dirname ...)` or `$(basename ...)` that stands inside a word, its place under the name of the
// `$__sub_<n>__` that stands for it.
pub(super) fn mktemp_words(env: &mut Env, subs: &[String], home: &str) {
    for (n, sub) in subs.iter().enumerate() {
        let args = sub
            .trim_start()
            .strip_prefix("mktemp")
            .filter(|a| a.is_empty() || a.starts_with(char::is_whitespace));
        let place = args.map_or_else(
            || bind::dir_base(sub, env, home),
            |a| mktemp_place(a, env, home),
        );
        if let Some(place) = place {
            env.insert(format!("__sub_{n}__"), place);
        }
    }
}

// A path token as an absolute, normalized path, or None where it cannot be known.
pub(super) fn resolve(
    token: &str,
    env: &Env,
    home: &str,
    effective: Option<&str>,
) -> Option<String> {
    let expanded = expand(strip_quote_chars(token), env, home).filter(|e| !e.is_empty())?;
    if expanded.starts_with('/') {
        return Some(normpath(&expanded));
    }
    effective.map(|e| normpath(&join(e, &expanded)))
}

// The segment's words with leading wrappers and `VAR=value` prefixes removed.
pub(super) fn words(seg: &str) -> Vec<&str> {
    let mut toks: Vec<&str> = seg.split_whitespace().collect();
    while let Some(t) = toks.first() {
        // a loop's, an `if`'s or a `while`'s keyword leads its body's command (`bind::KEYWORDS`)
        // a wrapper spelled by its path is the wrapper (`/usr/bin/env git`)
        let name = karo_text::spelled::name_of(t);
        if karo_text::spelled::lookup(name, toks.get(1).copied()) {
            break;
        }
        // `xargs` too, past its options (`xargs -0 git add --`), and `flock` past its lock file
        if karo_text::spelled::WRAPPERS.contains(&name) {
            // with its own options (`env -i git`, `sudo -u x git`), and `timeout`'s duration
            let own = 1 + karo_text::spelled::own_words(name, &toks[1..]);
            toks.drain(..own);
        } else if ASSIGNMENT_WORD.is_match(t) || bind::KEYWORDS.contains(t) {
            toks.remove(0);
        } else {
            break;
        }
    }
    toks
}
