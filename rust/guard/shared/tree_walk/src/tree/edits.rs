// PROCESS: GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused
//
// The `sed` and `perl` edits of a command as a guard can try them on a copy of the file: each with its words made plain, its in-place flag
// taken out, and none where trying it could do more than edit the text it is given.

use karo_text::shape::shlex;
use karo_text::spelled;

use super::written::unredirected;
use super::{steps, Step};

// Stands for a character the shell would expand: a word that holds one is not known.
const UNREAD: char = '\u{F8FF}';

// One `sed` or `perl` of a command.
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub tool: String,
    // Its options and its script, the file left out, as it prints what it would write; None where it cannot be tried.
    pub args: Option<Vec<String>>,
    // The files it is given, as written; None for one the shell would expand.
    pub files: Vec<Option<String>>,
    pub in_place: bool,
    // The file its output goes to by `> f`.
    pub out: Option<String>,
}

// The `sed` and `perl` edits of `cmd`, in its order.
#[must_use]
pub fn edits(cmd: &str) -> Vec<Edit> {
    let runs = steps(cmd).into_iter().filter_map(|s| match s {
        Step::Run { text, .. } => Some(text),
        Step::Open | Step::Close => None,
    });
    runs.filter_map(|text| edit(&text)).collect()
}

// The words of a step from its command on, past the keyword of a loop or an `if` and its wrappers.
pub(super) fn from_command(text: &str) -> Option<Vec<String>> {
    let mut words = shlex(text)?;
    let keyword = |w: &String| {
        [
            "do", "then", "else", "if", "elif", "while", "until", "!", "{",
        ]
        .contains(&w.as_str())
    };
    let leads = words.iter().take_while(|w| keyword(w)).count();
    words.drain(..leads);
    words.drain(..spelled::command_at(&words));
    Some(words)
}

fn edit(text: &str) -> Option<Edit> {
    let words = from_command(&marked(text))?;
    let tool = spelled::name_of(words.first()?).to_owned();
    let read = match tool.as_str() {
        "sed" => sed,
        "perl" => perl,
        _ => return None,
    };
    let known = |w: &str| (!w.contains(UNREAD)).then(|| w.to_owned());
    let out = words.iter().enumerate().find_map(|(i, w)| {
        let to = w.trim_start_matches('1').strip_prefix('>')?;
        if to.is_empty() {
            words.get(i + 1)?.as_str()
        } else {
            to
        }
        .into()
    });
    let mut given = Given::default();
    let whole = read(unredirected(words[1..].iter().cloned()), &mut given).is_some();
    let plain = whole && !given.args.iter().any(|a| a.contains(UNREAD));
    Some(Edit {
        tool,
        args: plain.then_some(given.args),
        files: given.files.iter().map(|f| known(f)).collect(),
        // one not read to its end may be one
        in_place: given.in_place || !whole,
        out: out.and_then(known),
    })
}

// `text` with [`UNREAD`] for each character of it that the shell expands, or reads otherwise than `shlex` does.
fn marked(text: &str) -> String {
    let (mut out, mut quote, mut chars) = (String::new(), None, text.chars());
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => quote = None,
            (None, '\'' | '"') => quote = Some(c),
            (Some('\''), _) => {}
            (_, '\\') => {
                let next = chars.next();
                if quote.is_some() && matches!(next, Some('$' | '`')) {
                    out.push(UNREAD);
                } else {
                    out.push(c);
                    out.extend(next);
                }
                continue;
            }
            (_, '$' | '`') | (None, '{') => {
                out.push(UNREAD);
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    out
}

// What the words of an edit give.
#[derive(Default)]
struct Given {
    args: Vec<String>,
    files: Vec<String>,
    in_place: bool,
}

impl Given {
    // The switches `kept` of one cluster.
    fn switches(&mut self, kept: &str) {
        if !kept.is_empty() {
            self.args.push(format!("-{kept}"));
        }
    }

    fn script(&mut self, text: String) {
        self.args.extend(["-e".to_owned(), text]);
    }
}

// The words of a `sed` read into `to`; None at an option that is not read here, a script file's among them.
fn sed(words: Vec<String>, to: &mut Given) -> Option<()> {
    let long = [
        "--regexp-extended",
        "--quiet",
        "--silent",
        "--null-data",
        "--posix",
    ];
    let (mut it, mut scripted) = (words.into_iter(), false);
    while let Some(w) = it.next() {
        if w == "--" {
            to.files.extend(it.by_ref());
        } else if w.starts_with("--in-place") {
            to.in_place = true;
        } else if let Some(script) = w.strip_prefix("--expression=") {
            to.script(script.to_owned());
            scripted = true;
        } else if long.contains(&w.as_str()) {
            to.args.push(w);
        } else if let Some(cluster) = w.strip_prefix('-') {
            let kept = cluster.len() - cluster.trim_start_matches(|c| "nErsuz".contains(c)).len();
            let (kept, rest) = cluster.split_at(kept);
            to.switches(kept);
            match rest.chars().next() {
                None => {}
                Some('i') => to.in_place = true,
                Some('e') => {
                    let glued = Some(rest[1..].to_owned()).filter(|r| !r.is_empty());
                    to.script(glued.or_else(|| it.next())?);
                    scripted = true;
                }
                Some(_) => return None,
            }
        } else {
            to.files.push(w);
        }
    }
    if !scripted {
        (!to.files.is_empty()).then_some(())?;
        let script = to.files.remove(0);
        to.script(script);
    }
    Some(())
}

// The words of a `perl` read into `to`; None at an option that is not read here, where no `-e` gives its program, and for a program that
// may do more than edit its text ([`substitutes`]).
fn perl(words: Vec<String>, to: &mut Given) -> Option<()> {
    let (mut it, mut scripted) = (words.into_iter(), false);
    while let Some(w) = it.next() {
        if w == "--" {
            to.files.extend(it.by_ref());
        } else if w == "-Mutf8" || unicode(&w) {
            to.args.push(w);
        } else if let Some(cluster) = w.strip_prefix('-') {
            let plain = |c| "pnlaw01234567".contains(c);
            let kept = cluster.len() - cluster.trim_start_matches(plain).len();
            let (kept, rest) = cluster.split_at(kept);
            to.switches(kept);
            match rest.chars().next() {
                None => {}
                Some('i') => to.in_place = true,
                Some('e' | 'E') => {
                    let glued = Some(rest[1..].to_owned()).filter(|r| !r.is_empty());
                    let code = glued.or_else(|| it.next()).filter(|c| substitutes(c))?;
                    to.script(code);
                    scripted = true;
                }
                Some(_) => return None,
            }
        } else {
            to.files.push(w);
        }
    }
    scripted.then_some(())
}

// Whether `w` is perl's `-C` with its own letters alone: any other letter in the cluster is a switch of its own (`-CSe`).
fn unicode(w: &str) -> bool {
    w.strip_prefix("-C")
        .is_some_and(|l| l.chars().all(|c| "IOEioADSLa".contains(c)))
}

// Whether a perl program is `s` and `tr` commands alone with no code in them, so that running it only edits the text it reads: no `e`
// flag, no variable but `$1` and `$&`, no array, whose index may hold code, and no `(?{`.
fn substitutes(code: &str) -> bool {
    let mut rest = code.trim_start_matches(|c: char| c.is_whitespace() || c == ';');
    while !rest.is_empty() {
        let Some(after) = command(rest) else {
            return false;
        };
        rest = after.trim_start_matches(|c: char| c.is_whitespace() || c == ';');
    }
    true
}

// What stands after the `s` or `tr` command that `code` opens with; None for any other.
fn command(code: &str) -> Option<&str> {
    let (flags, rest) = ["tr", "y"]
        .iter()
        .find_map(|t| Some(("cds", code.strip_prefix(t)?)))
        .or_else(|| Some(("gimsx", code.strip_prefix('s')?)))?;
    // no `=` or `:`: perl reads `s=>` as the word `s`, and `s::f` as a name, with code after it
    let open = rest.chars().next().filter(|c| "/|#!,{".contains(*c))?;
    let mut rest = part(&rest[1..], open)?;
    if open == '{' {
        rest = rest.trim_start().strip_prefix('{')?;
    }
    let rest = part(rest, open)?;
    let rest = rest.trim_start_matches(|c| flags.contains(c));
    let end = rest.trim_start();
    (end.is_empty() || end.starts_with(';')).then_some(end)
}

// What stands after the part of a command that runs to its `open`'s close; None where no close is found or the part may hold code.
fn part(text: &str, open: char) -> Option<&str> {
    let close = if open == '{' { '}' } else { open };
    let (mut depth, mut chars) = (0, text.char_indices());
    while let Some((i, c)) = chars.next() {
        let rest = &text[i..];
        if c == '\\' {
            chars.next();
        } else if c == close && depth == 0 {
            return Some(&rest[c.len_utf8()..]);
        } else if c == '@'
            || ["(?{", "(??{", "(*"]
                .iter()
                .any(|code| rest.starts_with(code))
        {
            return None;
        } else if c == '$' {
            let after = &rest[1..];
            // `$` alone is a line's end, before the close, a `)` or a `|`
            if !after.starts_with(close) {
                let digits =
                    after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
                let name = if after.starts_with(['&', ')', '|']) {
                    1
                } else {
                    digits
                };
                // no array's name (`$1[...]`, `$)[...]`), nor with a `\` that perl drops before a brace
                if name == 0 || after[name..].starts_with(['[', '{', '-', '\\']) {
                    return None;
                }
            }
        } else if open == '{' {
            depth += i32::from(c == '{') - i32::from(c == '}');
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::edits;

    // The edits of a command, each as `args -> files`, `?` for one that cannot be tried, `!` before one that writes its files.
    fn read(cmd: &str) -> Vec<String> {
        let shown = |f: &Option<String>| f.clone().unwrap_or("$".to_owned());
        edits(cmd)
            .iter()
            .map(|e| {
                let args = e.args.as_ref().map_or("?".to_owned(), |a| a.join(" "));
                let files: Vec<String> = e.files.iter().chain([&e.out]).map(shown).collect();
                let place = if e.in_place { "!" } else { "" };
                format!("{place}{args} -> {}", files.join(" "))
            })
            .collect()
    }

    // Catches an edit tried with other words than the shell gives it, or one tried whose words are not known.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn an_edits_words_are_read_as_the_shell_gives_them() {
        for (cmd, got) in [
            (
                "sed -i 's/a\\.b$/c `d`/' f g",
                "!-e s/a\\.b$/c `d`/ -> f g $",
            ),
            (
                "cd x && timeout 5 sed -Ei.bak -e 1d -es/a/b/ -- f",
                "!-E -e 1d -e s/a/b/ -> f $",
            ),
            (
                "sed --in-place --quiet --expression=p f",
                "!--quiet -e p -> f $",
            ),
            (
                "sed -E 's/a/b/g;s/c/d/' /a > /b",
                "-E -e s/a/b/g;s/c/d/ -> /a /b",
            ),
            ("sed 1d /a >/b 2>&1", "-e 1d -> /a /b"),
            ("for f in a b; do sed -i 1d $f; done", "!-e 1d -> $ $"),
            ("sed -i \"s/a/$X/\" f", "!? -> f $"),
            ("sed -i \"s/a\\$/b/\" f", "!? -> f $"),
            ("sed -i s/{a,b}/c/ f", "!? -> f $"),
            ("sed -i -f s.sed f", "!? -> $"),
            ("sed -i", "!? -> $"),
            ("perl -0777pi.bak -e 's/a/b/' f", "!-0777p -e s/a/b/ -> f $"),
            (
                "perl -Mutf8 -CSD -i -pe 's/a/b/' -- f",
                "!-Mutf8 -CSD -p -e s/a/b/ -> f $",
            ),
            ("perl -pi -MFoo -e 's/a/b/' f", "!? -> $"),
            ("perl -CSe 'unlink 1' -pi -e 's/a/b/' f", "!? -> $"),
            ("perl x.pl f", "!? -> x.pl f $"),
            ("sed -i 1d a\\ b", "!-e 1d -> a b $"),
            ("perl -p -i -e 's/a/b/' f", "!-p -e s/a/b/ -> f $"),
        ] {
            assert_eq!(read(cmd), [got], "{cmd}");
        }
        assert!(read("grep sed f; echo 'sed -i d f'; git diff").is_empty());
    }

    // Catches a perl program run by the guard that does anything but edit its text.
    // Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
    #[test]
    fn a_perl_program_with_code_in_it_is_not_tried() {
        for plain in [
            "s/a/b/",
            "s/^(a|b$)c$/$1 $& \\@x \\$y/gmsix; tr/a-z/A-Z/; y/a/b/;",
            "s|a\\|b$|c|;\n s{a{2}(b)} {$1}g",
            "s#(a)#$1x#",
        ] {
            assert!(super::substitutes(plain), "{plain}");
        }
        for code in [
            "s/a/b/e",
            "s/a/$1[unlink 'f']/",
            "s/a/$&{x}/",
            // perl drops the backslash before its delimiter, and reads a subscript
            "s{(a)}{$1\\{system(q(touch ran))\\}}",
            "s{(a)}{$&\\{system(q(touch ran))\\}}",
            "s/a/$)[unlink 'f']/",
            "s/a/$|[unlink 'f']/",
            "s/a/$1->[0]/",
            "s/a/@{[unlink 'f']}/",
            "s/a/${\\ unlink 'f'}/",
            "s/$x/b/",
            "s/(?{unlink 'f'})/b/",
            "s/(??{unlink 'f'})/b/",
            "s/a\\\\@{[1]}/b/",
            "s/a/b/ if unlink 'f'",
            "s/a/b/; unlink 'f'",
            "s'a'b'",
            // a word and a name, with code after them
            "s=>system(q(touch ran))==x;",
            "y=>system(q(touch ran))==;",
            "tr=>system(q(touch ran))==;",
            "s::f(unlink 'f')::",
            "s =a=b=",
            "s{a}[b]",
            "s/a/b",
            "s/a$",
            "print",
        ] {
            assert!(!super::substitutes(code), "{code}");
        }
    }
}
