// What becomes of each string that holds a name of the list, and of the constants such strings stand in.
//
// A CONSTANT'S VALUE is fixed when the code is compiled and the settings are read when it runs, so a constant that holds a name becomes a
// `static` whose value is made when it is first asked for (`karo_project::Kept`, which a made-up project of a test has its own of), and `*` is put before each use of it, in whatever package. A list
// behind a `&` becomes a `Vec`. One whose use is fixed too, in a pattern say, stays as it is, and so does what it holds.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::code::{is_string, Code, Const, Seat};
use super::list::{About, Hit, List};
use crate::ties::modules::Modules;

// The files read, by path.
pub type Files<'t> = BTreeMap<&'t str, Code<'t>>;

// One constant: its file and its number there.
type Id<'t> = (&'t str, usize);

// A name that could not be taken out: its line, the name as written and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Left {
    pub line: usize,
    pub name: String,
    pub why: String,
}

// The changes of a file, and what was left in it.
#[derive(Default, Debug)]
pub struct Change {
    // from, to and the new text
    pub edits: Vec<(usize, usize, String)>,
    pub left: Vec<Left>,
    // whether it now asks the settings' reader
    pub asks: bool,
}

struct Place {
    at: usize,
    pattern: bool,
    hits: Vec<Hit>,
    seat: Seat,
}

// How a constant's use is to be written.
struct Use<'t> {
    // as it is called there
    name: &'t str,
    file: &'t str,
    first: usize,
    at: usize,
    seat: Seat,
}

pub struct Planner<'t, 'm> {
    files: &'t Files<'t>,
    modules: &'m mut Modules,
    // where each constant's name is said
    said: HashMap<&'t str, Vec<(&'t str, usize)>>,
    // the other names that a `use` gives it
    renamed: BTreeMap<&'t str, BTreeSet<&'t str>>,
    uses: BTreeMap<Id<'t>, Vec<Use<'t>>>,
    // the constants that a string of the code looks for in a file's text, `"pub const OPERATIONS"`
    read: BTreeSet<&'t str>,
    // the constants that cannot change, each with why
    fixed: BTreeMap<Id<'t>, String>,
}

impl<'t, 'm> Planner<'t, 'm> {
    #[must_use]
    pub fn of(files: &'t Files<'t>, modules: &'m mut Modules) -> Self {
        let consts = files
            .values()
            .flat_map(|c| c.consts.iter().map(|k| c.said(k.name)));
        let consts: BTreeSet<&str> = consts.collect();
        let mut renamed: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for code in files.values() {
            for (at, token) in code.tokens.iter().enumerate() {
                if code.said(at + 1) == "as" && consts.contains(token.text) {
                    renamed
                        .entry(token.text)
                        .or_default()
                        .insert(code.said(at + 2));
                }
            }
        }
        let names: BTreeSet<&str> = renamed.values().flatten().chain(&consts).copied().collect();
        let mut read: BTreeSet<&str> = BTreeSet::new();
        let mut said: HashMap<&str, Vec<(&str, usize)>> = HashMap::new();
        for (file, code) in files {
            for (at, token) in code.tokens.iter().enumerate() {
                if names.contains(token.text) {
                    said.entry(token.text).or_default().push((file, at));
                }
                if is_string(token.text) && !token.test {
                    let sought = token.text.split("const ").skip(1);
                    let name = |c: char| c.is_alphanumeric() || c == '_';
                    read.extend(sought.filter_map(|s| s.split(|c| !name(c)).next()));
                }
                // `"{NAME} is"` in a macro's text
                if is_string(token.text) && token.text.contains('{') {
                    let inline = token
                        .text
                        .split('{')
                        .skip(1)
                        .filter_map(|p| p.split(['}', ':']).next());
                    for name in inline.filter_map(|n| names.get(n)) {
                        said.entry(name).or_default().push((file, at));
                    }
                }
            }
        }
        Self {
            files,
            modules,
            said,
            renamed,
            uses: BTreeMap::new(),
            read,
            fixed: BTreeMap::new(),
        }
    }

    // The changes that take the names of `list` out of the files `wanted`, by file: a constant's uses change in other files too.
    pub fn changes(&mut self, wanted: &[&'t str], list: &List) -> BTreeMap<&'t str, Change> {
        let places: Vec<(&str, Vec<Place>)> = wanted
            .iter()
            .map(|f| (*f, places(&self.files[f], list)))
            .collect();
        let mut asked: Vec<Id> = Vec::new();
        for (file, places) in &places {
            asked.extend(places.iter().filter_map(|p| match p.seat {
                Seat::Const(n) => Some((*file, n)),
                _ => None,
            }));
        }
        self.follow(asked);
        let mut out: BTreeMap<&str, Change> = BTreeMap::new();
        for (file, places) in places {
            let change = out.entry(file).or_default();
            let code = &self.files[file];
            for place in places {
                let fixed = match place.seat {
                    Seat::Const(n) => self.fixed.get(&(file, n)).cloned(),
                    Seat::Fixed(why) => Some(why.to_owned()),
                    _ => None,
                };
                if let Some(why) = fixed {
                    let token = code.tokens[place.at];
                    change.left.extend(place.hits.iter().map(|h| Left {
                        line: code.line(token.from + h.from),
                        name: h.form.clone(),
                        why: why.clone(),
                    }));
                } else {
                    call(code, &place, &mut change.edits);
                    change.asks = true;
                }
            }
        }
        for (id, uses) in &self.uses {
            if self.fixed.contains_key(id) {
                continue;
            }
            let code = &self.files[id.0];
            let change = out.entry(id.0).or_default();
            change.asks = true;
            let slice = late(code, &code.consts[id.1], &mut change.edits);
            for used in uses {
                let edits = &mut out.entry(used.file).or_default().edits;
                use_of(&self.files[used.file], used, slice, edits);
            }
        }
        out
    }

    // Reads the uses of each constant of `asked`, and of each that one is used in, and says which cannot change.
    fn follow(&mut self, mut asked: Vec<Id<'t>>) {
        // a constant, and one whose value it stands in
        let mut within: Vec<(Id, Id)> = Vec::new();
        while let Some(id) = asked.pop() {
            if self.uses.contains_key(&id) {
                continue;
            }
            let code = &self.files[id.0];
            let own = &code.consts[id.1];
            let sought = self.read.contains(code.said(own.name));
            let sought = sought.then_some("a constant that a check looks for in this file's text");
            if let Some(why) = stays(code, own).or(sought) {
                self.fixed.insert(id, why.to_owned());
            }
            let uses = self.uses_of(id);
            for used in &uses {
                match used.seat {
                    Seat::Const(n) => {
                        within.push((id, (used.file, n)));
                        asked.push((used.file, n));
                    }
                    Seat::Fixed(why) => {
                        let code = &self.files[used.file];
                        let line = code.line(code.tokens[used.at].from);
                        let why = format!("a constant used at {}:{line} {why}", used.file);
                        self.fixed.entry(id).or_insert(why);
                    }
                    _ => {}
                }
            }
            self.uses.insert(id, uses);
        }
        loop {
            let held = within.iter().find(|(one, other)| {
                !self.fixed.contains_key(one) && self.fixed.contains_key(other)
            });
            let Some((one, other)) = held else { break };
            let why = self.fixed[other].clone();
            self.fixed.insert(*one, why);
        }
    }

    fn uses_of(&mut self, id: Id<'t>) -> Vec<Use<'t>> {
        let (home, files) = (&self.files[id.0], self.files);
        let own = &home.consts[id.1];
        let mut all = vec![home.said(own.name)];
        all.extend(self.renamed.get(all[0]).into_iter().flatten());
        let said = |name| {
            let places = self.said.get(name).into_iter().flatten();
            places.map(move |(file, at)| (name, *file, *at))
        };
        let places: Vec<(&str, &str, usize)> = all.into_iter().flat_map(said).collect();
        let mut out = Vec::new();
        for (name, file, at) in places {
            let code = &files[file];
            let mut first = at;
            while first >= 2 && code.said(first - 1) == "::" {
                first -= 2;
            }
            let declared = code.consts.iter().any(|c| c.name == at);
            if declared || code.said(first.wrapping_sub(1)) == "." || imported(code, first) {
                continue;
            }
            let is = if let Some(open) = own.local {
                let mut within = code.tokens[at].within;
                while within.is_some_and(|w| w != open) {
                    within = within.and_then(|w| code.tokens[w].within);
                }
                file == id.0 && within.is_some()
            } else {
                let mut path: Vec<String> = (first..=at)
                    .step_by(2)
                    .map(|i| code.said(i).to_owned())
                    .collect();
                if is_string(&path[0]) {
                    path = vec![name.to_owned()];
                }
                !hidden(code, at, name)
                    && self.modules.leads(file, &code.inside(at), &path).as_deref() == Some(id.0)
            };
            if is {
                let seat = if is_string(code.said(at)) {
                    inline(code, at)
                } else {
                    code.seat(first, at)
                };
                out.push(Use {
                    name,
                    file,
                    first,
                    at,
                    seat,
                });
            }
        }
        out
    }
}

// The seat of a constant named inside a macro's text: only such a text can name one.
fn inline(code: &Code, at: usize) -> Seat {
    match code.seat(at, at) {
        Seat::Format(end) => Seat::Format(end),
        // a text that only looks like one, `"{NAME}"` to be replaced
        _ => Seat::Value,
    }
}

// Whether a constant of a function around `at` has the name too, which is then the one meant.
fn hidden(code: &Code, at: usize, name: &str) -> bool {
    let mut around = Vec::new();
    let mut within = code.tokens[at].within;
    while let Some(open) = within {
        around.push(open);
        within = code.tokens[open].within;
    }
    let local =
        |c: &Const| c.local.is_some_and(|l| around.contains(&l)) && code.said(c.name) == name;
    code.consts.iter().any(local)
}

// Whether the path that begins at `first` stands in a `use`.
fn imported(code: &Code, first: usize) -> bool {
    let mut at = first;
    loop {
        let before = (0..at)
            .rev()
            .take_while(|b| ![";", "}"].contains(&code.said(*b)));
        for b in before {
            if code.tokens[b].within == code.tokens[at].within {
                match code.said(b) {
                    "use" => return true,
                    "{" | "=" | "=>" => break,
                    _ => {}
                }
            }
        }
        match code.tokens[at].within {
            Some(open) if code.said(open) == "{" && code.said(open.wrapping_sub(1)) == "::" => {
                at = open;
            }
            _ => return false,
        }
    }
}

// Why a constant cannot be made a `static` at all.
fn stays(code: &Code, own: &Const) -> Option<&'static str> {
    if own.of_type {
        return Some("a constant of a type, which no `static` can be");
    }
    let value = own.equals + 1..own.end;
    let list = slice(code, own);
    let inner = value
        .clone()
        .any(|i| code.said(i) == "&" && code.said(i + 1) == "[" && !(list && i == value.start));
    if inner {
        return Some("a constant with a list inside a list");
    }
    let of_lists =
        (own.name + 2..own.equals).any(|i| code.said(i) == "&" && code.said(i + 1) == "[");
    (of_lists && !list).then_some("a constant of a type that this script does not know")
}

// Whether the constant is a list behind a `&`, `&[..]`.
fn slice(code: &Code, own: &Const) -> bool {
    let (kind, value) = (own.name + 2, own.equals + 1);
    let mut open = kind + 1;
    if code.said(open) == "'static" {
        open += 1;
    }
    let borrowed = |at: usize| code.said(at) == "&";
    let whole = code.said(open) == "[" && code.said(own.equals - 1) == "]";
    let sized =
        (open..own.equals).any(|i| code.said(i) == ";" && code.tokens[i].within == Some(open));
    let once = (open..own.equals).all(|i| !(code.said(i) == "&" && code.said(i + 1) == "["));
    borrowed(kind) && whole && !sized && once && borrowed(value) && code.said(value + 1) == "["
}

const LOCK: &str = "karo_project::Kept";

// The constant made one whose value is made when it is asked for; whether it is now a `Vec`.
fn late(code: &Code, own: &Const, edits: &mut Vec<(usize, usize, String)>) -> bool {
    let at = |i: usize| code.tokens[i];
    let list = slice(code, own);
    edits.push((at(own.word).from, at(own.word).to, "static".to_owned()));
    let (kind, value) = (own.name + 2, own.equals + 1);
    if list {
        let open = (kind..own.equals)
            .find(|i| code.said(*i) == "[")
            .unwrap_or(kind);
        edits.push((at(kind).from, at(open).to, format!("{LOCK}<Vec<")));
        edits.push((
            at(own.equals - 1).from,
            at(own.equals - 1).to,
            ">>".to_owned(),
        ));
        edits.push((at(value).from, at(value).to, format!("{LOCK}::new(|| vec!")));
    } else {
        edits.push((at(kind).from, at(kind).from, format!("{LOCK}<")));
        edits.push((at(own.equals - 1).to, at(own.equals - 1).to, ">".to_owned()));
        edits.push((at(value).from, at(value).from, format!("{LOCK}::new(|| ")));
    }
    edits.push((at(own.end).from, at(own.end).from, ")".to_owned()));
    list
}

fn use_of(code: &Code, used: &Use, slice: bool, edits: &mut Vec<(usize, usize, String)>) {
    if is_string(code.said(used.at)) {
        if let Seat::Format(end) = used.seat {
            let name = used.name;
            argument(code, end, &format!("{name} = *{name}"), edits);
        }
        return;
    }
    let next = code.said(used.at + 1);
    let from = code.tokens[used.first].from;
    // a method, a field and a place in a list are looked for in the value by the compiler itself
    let into = next == "." && code.said(used.at + 2) == "into";
    if into {
        edits.push((from, from, "(*".to_owned()));
        let to = code.tokens[used.at].to;
        edits.push((to, to, ")".to_owned()));
    } else if next != "." && next != "[" {
        let sign = if slice { "&**" } else { "*" };
        edits.push((from, from, sign.to_owned()));
    }
}

// `said` as one more argument of the macro that ends at the token `end`.
fn argument(code: &Code, end: usize, said: &str, edits: &mut Vec<(usize, usize, String)>) {
    let last = code.tokens[end - 1];
    let said = if last.text == "," {
        format!(" {said}")
    } else {
        format!(", {said}")
    };
    if !edits.iter().any(|e| {
        e.0 == last.to && e.2.trim_start_matches([',', ' ']) == said.trim_start_matches([',', ' '])
    }) {
        edits.push((last.to, last.to, said));
    }
}

// The strings of `code`, but for its tests, that hold a name of the list.
fn places(code: &Code, list: &List) -> Vec<Place> {
    let mut out = Vec::new();
    for (at, token) in code.tokens.iter().enumerate() {
        if !is_string(token.text) || token.test {
            continue;
        }
        let (open, body) = body(token.text);
        let before = |n: usize| at.checked_sub(n).map_or("", |b| code.said(b));
        let raw = token.text[..open].contains('r');
        let pattern = raw && body.contains(['\\', '^', '$', '(', '[', '|']);
        let place = before(1) == "["
            && (is_string(before(2)) || before(2) == "]" || before(2) == ")" || {
                before(2).ends_with(|c: char| c.is_alphanumeric() || c == '_')
            });
        let about = About {
            pattern,
            remote: before(1) == "," && before(2) == "\"origin\"",
            field: place || code.said(at + 1) == ":",
        };
        let hits = list.hits(body, about);
        if hits.is_empty() {
            continue;
        }
        let bytes = token.text.starts_with('b');
        let seat = if bytes {
            Seat::Fixed("bytes and no text")
        } else {
            code.seat(at, at)
        };
        let hits = hits.into_iter().map(|h| Hit {
            from: h.from + open,
            to: h.to + open,
            ..h
        });
        out.push(Place {
            at,
            pattern,
            hits: hits.collect(),
            seat,
        });
    }
    out
}

// Where the text of a string begins, and the text.
fn body(string: &str) -> (usize, &str) {
    let open = string.find('"').map_or(0, |q| q + 1);
    let end = string.rfind('"').unwrap_or(open);
    (open, &string[open..end])
}

// The string at `place` made a call of the settings' reader, or a macro's text that is given the names by one.
fn call(code: &Code, place: &Place, edits: &mut Vec<(usize, usize, String)>) {
    let token = code.tokens[place.at];
    let reader = if place.pattern { "pattern" } else { "text" };
    let mut said = token.text.to_owned();
    for hit in place.hits.iter().rev() {
        let (before, key, after) = hit.key();
        let new = match place.seat {
            Seat::Format(end) => {
                let mut name = key.rsplit('.').next().unwrap_or(key).replace('-', "_");
                // a name of the function's own that the text says too, or a word of the language
                let taken = |n: &str| {
                    token.text.contains(&format!("{{{n}}}"))
                        || token.text.contains(&format!("{{{n}:"))
                };
                if taken(&name) {
                    name.push_str("_name");
                }
                let given = format!("{name} = karo_project::{reader}(\"{{{key}}}\")");
                argument(code, end, &given, edits);
                format!("{before}{{{name}}}{after}")
            }
            _ => hit.form.clone(),
        };
        said.replace_range(hit.from..hit.to, &new);
    }
    if !matches!(place.seat, Seat::Format(_)) {
        said = format!("karo_project::{reader}({said})");
    }
    edits.push((token.from, token.to, said));
}

// `text` with the changes made in it.
#[must_use]
pub fn made(text: &str, edits: &[(usize, usize, String)]) -> String {
    let mut edits: Vec<_> = edits.iter().collect();
    // a constant's new value opens before what stands first in it
    edits.sort_by_key(|e| (e.0, e.1, !e.2.starts_with(LOCK)));
    let (mut out, mut at) = (String::with_capacity(text.len()), 0);
    for (from, to, new) in edits {
        out.push_str(&text[at..*from]);
        out.push_str(new);
        at = *to;
    }
    out + &text[at..]
}

#[cfg(test)]
mod tests;
