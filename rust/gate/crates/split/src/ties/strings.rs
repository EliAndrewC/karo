// A Rust file's tokens with the bracket each stands in and which of them are tests, and whether a string is one that something is compared
// with or looked for by, by which the count tells a name that acts from a message.

use std::sync::LazyLock;

use fancy_regex::Regex;

// A comment, a string, a character, a lifetime, a word, then the marks of more than one sign that this reading asks for, then any other.
// It asks for no word's beginning, for the reason that [`crate::ties::code`]'s gives.
const TOKEN_IS: &str = r###"(?s)//[^\n]*|/\*.*?\*/|b?r"[^"]*"|b?r#".*?"#|b?r##".*?"##|b?"(?:\\.|[^"\\])*"|'(?:\\[^\n]+?|[^'\\\n])'|'\w+|\w+|::|=>|->|\.\.|\|\||&&|==|\S"###;
static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(TOKEN_IS).expect("a fixed pattern"));

#[derive(Debug, Clone, Copy)]
pub struct Token<'t> {
    pub from: usize,
    pub to: usize,
    pub text: &'t str,
    // the bracket it stands in, by its place among the tokens; an opening one stands outside itself
    pub within: Option<usize>,
    pub test: bool,
}

pub struct Code<'t> {
    pub tokens: Vec<Token<'t>>,
    // the closing bracket of each opening one
    closed: Vec<usize>,
    // where each line begins
    lines: Vec<usize>,
}

// The macros that read their text when the code is compiled.
const EARLY: &[&str] = &[
    "concat",
    "env",
    "option_env",
    "include",
    "include_str",
    "include_bytes",
    "stringify",
    "compile_error",
];

// The calls that compare a text with the one they are given, or look for it.
const SEARCHES: [&str; 22] = [
    "contains",
    "contains_key",
    "ends_with",
    "eq",
    "eq_ignore_ascii_case",
    "find",
    "get",
    "match_indices",
    "matches",
    "replace",
    "replacen",
    "rfind",
    "rsplit",
    "rsplit_once",
    "split",
    "split_inclusive",
    "split_once",
    "starts_with",
    "strip_prefix",
    "strip_suffix",
    "trim_end_matches",
    "trim_start_matches",
];

fn is_word(text: &str) -> bool {
    text.starts_with(|c: char| c.is_alphabetic() || c == '_')
}

#[must_use]
pub fn is_string(text: &str) -> bool {
    text.trim_end_matches('#').ends_with('"')
}

impl<'t> Code<'t> {
    #[must_use]
    pub fn of(text: &'t str) -> Self {
        let mut tokens: Vec<Token> = Vec::new();
        let mut open: Vec<usize> = Vec::new();
        let mut closed = Vec::new();
        for found in TOKEN.find_iter(text).map_while(Result::ok) {
            let said = found.as_str();
            if said.starts_with("//") || said.starts_with("/*") {
                continue;
            }
            let at = tokens.len();
            if ["}", ")", "]"].contains(&said) {
                if let Some(opener) = open.pop() {
                    closed[opener] = at;
                }
            }
            tokens.push(Token {
                from: found.start(),
                to: found.end(),
                text: said,
                within: open.last().copied(),
                test: false,
            });
            closed.push(at);
            if ["{", "(", "["].contains(&said) {
                open.push(at);
            }
        }
        let mut out = Self {
            tokens,
            closed,
            lines: text
                .split_inclusive('\n')
                .scan(0, |at, l| Some(std::mem::replace(at, *at + l.len())))
                .collect(),
        };
        out.tests();
        out
    }

    #[must_use]
    pub fn said(&self, at: usize) -> &'t str {
        self.tokens.get(at).map_or("", |t| t.text)
    }

    fn before(&self, at: usize) -> &'t str {
        at.checked_sub(1).map_or("", |b| self.said(b))
    }

    // Marks what stands after a `#[cfg(test)]`, or one of the kind for a test's kit: the whole item.
    fn tests(&mut self) {
        for at in 0..self.tokens.len() {
            let attribute =
                self.said(at) == "#" && self.said(at + 1) == "[" && self.said(at + 2) == "cfg";
            if !attribute {
                continue;
            }
            let close = self.closed[at + 1];
            let inside = &self.tokens[at + 2..close];
            if !inside.iter().any(|t| t.text == "test") || inside.iter().any(|t| t.text == "not") {
                continue;
            }
            let end = self.item_end(close + 1);
            self.tokens[at..=end].iter_mut().for_each(|t| t.test = true);
        }
    }

    // The last token of the item that begins at `at`, its other attributes passed.
    fn item_end(&self, at: usize) -> usize {
        let mut at = at;
        while at < self.tokens.len() {
            match self.said(at) {
                ";" => return at,
                "{" => {
                    // `use a::{b, c};` goes on
                    let close = self.closed[at];
                    if self.said(close + 1) != ";" {
                        return close;
                    }
                    at = close;
                }
                "(" | "[" => at = self.closed[at],
                _ => {}
            }
            at += 1;
        }
        self.tokens.len() - 1
    }

    // The macro whose bracket `open` is, where it is one's.
    fn macro_of(&self, open: usize) -> Option<&'t str> {
        (open >= 2 && self.said(open - 1) == "!").then(|| self.said(open - 2))
    }

    // How many commas of its own the bracket `open` has before `at`.
    fn commas(&self, open: usize, at: usize) -> usize {
        let own = self.tokens[open..at].iter();
        own.filter(|t| t.text == "," && t.within == Some(open))
            .count()
    }

    // Whether the string at `at` stands in a pattern that a value is matched with.
    fn in_pattern(&self, at: usize) -> bool {
        // a field's name in `json!`
        if self.said(at + 1) == ":" {
            return false;
        }
        let (mut from, mut to) = (at, at);
        let mut within = self.tokens[at].within;
        loop {
            if self.matched(from, to) {
                return true;
            }
            let Some(open) = within else { return false };
            let end = self.closed[open];
            match (self.said(open), self.macro_of(open)) {
                // `#![..]` reads as a macro called `#`
                ("[", name) if name == Some("#") || self.before(open) == "#" => return false,
                (_, Some(name)) if EARLY.contains(&name) => return false,
                (_, Some("matches")) if self.commas(open, at) > 0 => return true,
                ("{", _) => return self.said(end + 1) == "=>",
                _ => {}
            }
            (from, to) = (open, end);
            within = self.tokens[open].within;
        }
    }

    // Whether what stands from `from` to `to` is matched with a value: an arm's or a `let`'s own pattern.
    fn matched(&self, from: usize, to: usize) -> bool {
        // `Some("a")`: the word belongs to the bracket
        let mut first = from;
        if first > 0 && self.said(from) == "(" && is_word(self.before(first)) {
            first -= 1;
            while self.before(first) == "::" {
                first = first.saturating_sub(2);
            }
        }
        let next = self.said(to + 1);
        let either = self.before(first) == "|" && {
            let other = first.checked_sub(2).map_or("", |o| self.said(o));
            is_string(other) || other == ")"
        };
        next == "=>" || next == "|" || either || (next == "if" && self.said(to) != "}") || {
            next == "=" && self.before(first) == "let"
        }
    }

    // Whether something is compared with the string at `at`, or looked for by it: it stands in a pattern, beside `==`, in a call that
    // searches, or in a list that is itself gone through.
    #[must_use]
    pub fn looked_for(&self, at: usize) -> bool {
        let equals = |sign: usize| {
            self.said(sign) == "==" || (self.said(sign - 1) == "!" && self.said(sign) == "=")
        };
        if self.in_pattern(at) || self.said(at + 1) == "==" {
            return true;
        }
        if at > 1 && equals(at - 1) || self.said(at + 1) == "!" && self.said(at + 2) == "=" {
            return true;
        }
        let around = |t: usize| self.tokens[t].within;
        std::iter::successors(around(at), |open| around(*open))
            .take_while(|open| self.said(*open) != "{")
            .any(|open| {
                if self.said(open) == "(" {
                    return SEARCHES.contains(&self.before(open));
                }
                // a `[`: the only other bracket before a `{`
                let end = self.closed[open];
                let next = self.said(end + 2);
                self.said(end + 1) == "." && !["join", "concat"].contains(&next)
            })
    }

    // The tokens that stand on the line `line`, a string over many lines among them.
    pub fn on(&self, line: usize) -> impl Iterator<Item = (usize, &Token<'t>)> {
        let first = self.tokens.partition_point(|t| self.line(t.to - 1) < line);
        let all = self.tokens.iter().enumerate().skip(first);
        all.take_while(move |(_, t)| self.line(t.from) <= line)
    }

    // The line that the byte `at` is on.
    #[must_use]
    pub fn line(&self, at: usize) -> usize {
        self.lines.partition_point(|start| *start <= at)
    }
}

#[cfg(test)]
mod tests;
