// What a function's body names (`Said`), and how it meets the names a crate passes to it.

use super::*;

// What a function's body names: every word, those its format strings capture among them; the words called (`x(`, `x::<`); each word named
// through a path or a method with what it was named through - the path's segment before it (`plan` of `plan::x`), or `.` for a method
// (`.x`); and each call as written - bare (`x(`), a method's (`.x(`) or through its path's segments (`a::b::x(`, a segment no word, as `>`
// of `T<u8>::x(`, as `<`). A function handed on by its path (`a::x`, in a table or as an argument) is a call too, since whoever is handed it
// calls it where no name of it stands; by its bare name (`map(x)`) it is one of `handed`, but for a name the body itself binds. And the files
// it compiles in as text, by their whole paths.
#[derive(Default)]
pub(super) struct Said {
    pub(super) words: BTreeSet<String>,
    pub(super) calls: BTreeSet<String>,
    pub(super) through: BTreeMap<String, BTreeSet<String>>,
    pub(super) called: BTreeSet<Call>,
    pub(super) handed: BTreeSet<String>,
    pub(super) texts: Vec<String>,
}

// One call as written: its path's segments before the name (none for a bare call), or a method's.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Call {
    Bare(String),
    Method(String),
    Path(Vec<String>, String),
}

// Is `c` a character of a word?
pub(super) fn ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// The segments of the path that `text` ends in, its last `::` included: each word before a `::`, outermost first; a segment that is no
// word (`T<u8>::x`) is `<`.
fn segments(mut text: &str) -> Vec<String> {
    let mut segs = Vec::new();
    while let Some(rest) = text.strip_suffix("::") {
        let Some(word) = word_before(rest) else {
            segs.push("<".to_owned());
            break;
        };
        text = &rest[..rest.len() - word.len()];
        segs.push(word.to_owned());
    }
    segs.reverse();
    segs
}

// The word `text` ends in, where it ends in one.
fn word_before(text: &str) -> Option<&str> {
    let word = &text[text.trim_end_matches(ident).len()..];
    (!word.is_empty()).then_some(word)
}

// Does the word between `before` and `after` name a variable there - a `let`'s, a loop's, a parameter's or a closure's? A name taken out
// of a pattern (`let (x, y)`) is not seen to, which errs toward running more; a function handed on in a body that binds its name too is lost.
fn binds(before: &str, after: &str) -> bool {
    let before = before.trim_end().trim_end_matches('&').trim_end();
    let typed = after.starts_with(':') && !after.starts_with("::");
    matches!(word_before(before), Some("let" | "mut" | "for"))
        || before.ends_with('|')
        || (typed || after.starts_with('|')) && (before.is_empty() || before.ends_with(['(', ',']))
}

// `word` put in `set`, copied only where it is new there: a body says most of its words many times.
fn put(set: &mut BTreeSet<String>, word: &str) {
    if !set.contains(word) {
        set.insert(word.to_owned());
    }
}

// The lines of `source` with their comments alone blanked, its strings as written.
pub(super) fn written(source: &Source) -> Vec<String> {
    let text = uncommented(&source.lines.join("\n"));
    text.lines().map(str::to_owned).collect()
}

// The names a line's format strings capture: a `{NAME}`'s, and a width's or a precision's (`{:>WIDE$}`); a doubled brace opens none. The
// code's own braces are read too, as what they hold is a word of the line already.
fn captures(line: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = line;
    while let Some((_, past)) = rest.split_once('{') {
        if let Some(doubled) = past.strip_prefix('{') {
            rest = doubled;
            continue;
        }
        let body = past.split(['{', '}']).next().unwrap_or_default();
        let (name, spec) = body.split_once(':').unwrap_or((body, ""));
        names.extend(word_before(name).filter(|word| *word == name));
        let sized = spec.split_inclusive('$');
        names.extend(sized.filter_map(|part| word_before(part.strip_suffix('$')?)));
        rest = past;
    }
    names
}

impl Said {
    // This with what the strings of the lines `start` to `end` of the source at `file` say (`written`), which its blanked code lacks: the
    // names its format strings capture, and the files it compiles in.
    pub(super) fn with(
        mut self,
        file: &Path,
        written: &[String],
        (start, end): (usize, usize),
    ) -> Self {
        let lines = &written[start.min(written.len())..written.len().min(end + 1)];
        for line in lines {
            for name in captures(line) {
                put(&mut self.words, name);
            }
        }
        // a path may stand on the line below its macro's; most texts hold no such macro
        if lines.iter().any(|line| line.contains("include")) {
            self.texts = compiled_in(&file.display().to_string(), &lines.join("\n")).0;
        }
        self
    }

    pub(super) fn of(lines: &[String]) -> Self {
        let mut said = Said::default();
        let mut bound: BTreeSet<&str> = BTreeSet::new();
        for line in lines {
            let mut at = 0;
            while let Some(start) = line[at..].find(ident).map(|n| at + n) {
                let end = line[start..]
                    .find(|c| !ident(c))
                    .map_or(line.len(), |n| start + n);
                let (before, word, after) =
                    (&line[..start], &line[start..end], line[end..].trim_start());
                said.word(before, word, after);
                if binds(before, after) {
                    bound.insert(word);
                }
                at = end;
            }
        }
        said.handed.retain(|word| !bound.contains(word.as_str()));
        said
    }

    // One word of a line, between the text `before` it and the text `after` it.
    fn word(&mut self, before: &str, word: &str, after: &str) {
        put(&mut self.words, word);
        let method = before.ends_with('.');
        let path = before.strip_suffix("::");
        let called = after.starts_with('(') || after.starts_with("::<");
        // a function's name: no type, variant or constant, no segment of a path and no macro
        let handed = !called
            && !method
            && !word.starts_with(|c: char| c.is_uppercase() || c.is_numeric())
            && !after.starts_with("::")
            && !after.starts_with('!');
        if called || handed && path.is_some() {
            put(&mut self.calls, word);
            let name = word.to_owned();
            self.called.insert(if method {
                Call::Method(name)
            } else if path.is_some() {
                Call::Path(segments(before), name)
            } else {
                Call::Bare(name)
            });
        } else if handed && !after.starts_with(':') {
            put(&mut self.handed, word);
        }
        if let Some(by) = method.then_some(".").or_else(|| word_before(path?)) {
            put(self.through.entry(word.to_owned()).or_default(), by);
        }
    }

    // Does this body meet the name `name` that a crate it builds on passes to it - a function called, an item named: through a path
    // naming that crate (`quals`), a method, or an import from it - for an item any word of a `use` naming that crate (`imported`), for
    // a function a call its own module's `use` resolves into that crate (`called`).
    pub(super) fn meets(&self, (name, kind): (&String, &Kind), outside: Outside) -> bool {
        let Outside {
            quals,
            imported,
            called,
            named_by,
        } = outside;
        let met = if kind.func {
            self.calls.contains(name)
        } else {
            self.words.contains(name)
        };
        // a passed function by the words naming where it is, an item by any word its crate is named by
        let words = named_by.get(name).unwrap_or(quals);
        let by_path = met
            && self
                .through
                .get(name)
                .is_some_and(|by| by.contains(".") && !kind.selfless || !by.is_disjoint(words));
        by_path
            || if kind.func {
                called.get(name).is_some_and(|w| !w.is_disjoint(words))
            } else {
                met && imported.contains(name)
            }
    }
}

// How a function meets another crate's names: the words that crate is named by, every word of a `use` naming it, the names its
// own calls resolve to there with the words of their paths, and each passed function's own words - its module path's segments and
// its crate's names.
#[derive(Clone, Copy)]
pub(super) struct Outside<'a> {
    pub(super) quals: &'a BTreeSet<String>,
    pub(super) imported: &'a BTreeSet<String>,
    pub(super) called: &'a BTreeMap<String, BTreeSet<String>>,
    pub(super) named_by: &'a BTreeMap<String, BTreeSet<String>>,
}
