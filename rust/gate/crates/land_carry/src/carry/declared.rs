// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped
// What a Rust source declares in an order that says nothing, kept from both sides of a conflict: the names it imports and the modules it
// has, as a set ([`names`]), and whole items that each side added at one place ([`items`]). Two tasks that each took one more name from a
// module, or each wrote a test at the end of one file, stopped the second's hand-in though nobody had to choose (S3561).
//
// Any other passage of a source that both changed stops, the arms of a `match` and the lines of a function among them: their order can
// matter. So does one that holds a declaration right under an attribute or a comment, which belongs to it ([`HELD_BY`]).

use std::collections::{BTreeMap, BTreeSet};

// The longest line the format leaves whole.
// PROCESS: NONE
const WIDTH: usize = 100;

// Put before a declaration that stands right under an attribute or a comment while its file is merged. The passage git cuts does not show
// what stands above it, so a line put in there would take the attribute: `#[cfg(test)]` over `mod tests;` would go to another module.
const HELD_BY: char = '\u{1}';

// What one line declares: its opening, as `pub use a::b::` or `mod `, and each entry under it as it is written.
type Line = (String, Vec<String>);

// `list` cut at the commas that stand in no braces of its own.
fn parted(list: &str) -> Vec<String> {
    let mut depth = 0;
    let cut = list.split(move |c: char| {
        depth += i32::from(c == '{') - i32::from(c == '}');
        c == ',' && depth == 0
    });
    let cut = cut.map(str::trim).filter(|e| !e.is_empty());
    cut.map(str::to_owned).collect()
}

// A line at the left margin that imports names or names a module; `None` for any other.
fn line(text: &str) -> Option<Line> {
    let text = text.strip_suffix(';')?;
    let at = ["use ", "mod "].iter().find_map(|word| {
        let (open, _) = text.split_once(word)?;
        let seen = ["", "pub "].contains(&open) || open.starts_with("pub(");
        seen.then_some(open.len() + word.len())
    })?;
    let path = &text[at..];
    let plain = |c: char| c.is_alphanumeric() || "_:{}, *".contains(c);
    let (cut, entries) = match path.find('{') {
        Some(cut) => (cut, parted(path[cut + 1..].strip_suffix('}')?)),
        None => {
            let cut = path.rfind("::").map_or(0, |n| n + 2);
            (cut, vec![path[cut..].to_owned()])
        }
    };
    path.chars()
        .all(plain)
        .then(|| (text[..at + cut].to_owned(), entries))
}

// Each name that `entry` brings in under `open`, by its whole path.
fn leaves(open: &str, entry: &str) -> Vec<String> {
    let whole = format!("{open}{entry}");
    let Some((head, list)) = whole.split_once('{') else {
        return vec![whole];
    };
    let list = parted(list.strip_suffix('}').unwrap_or(list));
    list.iter().flat_map(|e| leaves(head, e)).collect()
}

// What the file calls the name of this whole path. A module is told apart from an import, since `mod walk` and `use walk::walk` both stand.
fn called(leaf: &str) -> String {
    let (path, word) = leaf.rsplit_once("::").unwrap_or(("", leaf));
    match word.rsplit(' ').next().unwrap_or(word) {
        "self" => path.rsplit("::").next().unwrap_or(path).to_owned(),
        "*" | "_" => leaf.to_owned(),
        name if leaf.contains("mod ") => format!("mod {name}"),
        name => name.to_owned(),
    }
}

// The order the format gives names: small ones, then types, then constants.
fn rank(entry: &str) -> (bool, bool, &str) {
    let big = entry.starts_with(char::is_uppercase);
    (big, big && !entry.contains(char::is_lowercase), entry)
}

// A declaration written out, over several lines where it is too long for one.
fn written(open: &str, entries: &[String]) -> String {
    let one = match entries {
        [entry] if entry != "self" => format!("{open}{entry};\n"),
        _ => format!("{open}{{{}}};\n", entries.join(", ")),
    };
    if one.len() <= WIDTH + 1 || entries.len() == 1 {
        return one;
    }
    let mut out = format!("{open}{{\n   ");
    let mut width = 3;
    for entry in entries {
        if width + entry.len() + 2 > WIDTH {
            out += "\n   ";
            width = 3;
        }
        out += &format!(" {entry},");
        width += entry.len() + 2;
    }
    out + "\n};\n"
}

// A passage that holds imports and modules alone, each side's put in or taken out, in our lines and their order; `None` where it holds
// anything else, where a name would stand twice or for two things, or where both sides changed one nested list.
pub(super) fn names(ours: &str, base: &str, theirs: &str) -> Option<String> {
    let read = |side: &str| -> Option<Vec<Line>> {
        // a blank line, which parts two groups of imports, declares nothing
        let blank = || Some((String::new(), Vec::new()));
        let one = |l: &str| if l.is_empty() { blank() } else { line(l) };
        side.lines().map(one).collect()
    };
    let (was, mine, yours) = (read(base)?, read(ours)?, read(theirs)?);
    let holds = |side: &[Line], open: &str, entry: &String| {
        side.iter().any(|(o, all)| o == open && all.contains(entry))
    };
    let mut kept = mine.clone();
    for (open, entries) in &mut kept {
        entries.retain(|e| holds(&yours, open, e) || !holds(&was, open, e));
    }
    for (open, entries) in &yours {
        for new in entries {
            if holds(&was, open, new) || holds(&mine, open, new) {
                continue;
            }
            // a module has a line of its own, an import stands with those of its opening
            let same = |(o, _): &Line| o == open && !open.ends_with("mod ");
            let at = kept.iter().position(same);
            let at = at.unwrap_or_else(|| {
                let line = (open.clone(), vec![new.clone()]);
                let module = |l: &Line| l.0.ends_with("mod ") == open.ends_with("mod ");
                let after = |l: &Line| !l.0.is_empty() && module(l) && *l < line;
                let after = kept.iter().rposition(after).map(|n| n + 1);
                let before = kept.iter().position(|l| *l > line);
                let at = after.or(before).unwrap_or(kept.len());
                kept.insert(at, (open.clone(), Vec::new()));
                at
            });
            let all = &mut kept[at].1;
            let before = all.iter().position(|e| rank(e) > rank(new));
            all.insert(before.unwrap_or(all.len()), new.clone());
        }
    }
    let flat = |side: &[Line]| -> Vec<String> {
        let all = side.iter();
        all.flat_map(|(o, es)| es.iter().flat_map(move |e| leaves(o, e)))
            .collect()
    };
    let out = flat(&kept);
    let called: BTreeSet<String> = out.iter().map(|l| called(l)).collect();
    let [was, mine, yours] =
        [was, mine, yours].map(|s| flat(&s).into_iter().collect::<BTreeSet<_>>());
    let wanted = mine.union(&yours);
    let wanted = wanted.filter(|l| !was.contains(*l) || (mine.contains(*l) && yours.contains(*l)));
    if called.len() != out.len() || out.iter().collect::<BTreeSet<_>>() != wanted.collect() {
        return None;
    }
    let lines = kept.iter().map(|(open, all)| match (&**open, &all[..]) {
        ("", _) => "\n".to_owned(),
        (_, []) => String::new(),
        _ => written(open, all),
    });
    Some(lines.collect())
}

// The names of the items that `side` is made of, each whole and at the left margin with the comments and attributes above it; `None`
// where it holds anything else, or ends or begins inside one. A macro is none: what stands above its definition cannot use it.
fn whole(side: &str) -> Option<Vec<&str>> {
    let kinds = [
        "fn", "struct", "enum", "trait", "type", "const", "static", "mod",
    ];
    let (mut named, mut within, mut ended) = (Vec::new(), false, false);
    for line in side.lines().filter(|l| !l.trim().is_empty()) {
        let line = line.trim_start_matches(HELD_BY);
        let last = line.ends_with([';', '}']);
        if within {
            let margin = !line.starts_with([' ', '\t']);
            if margin && !line.starts_with(['}', ')', ']', '{']) && !line.starts_with("where") {
                return None;
            }
            within = !(margin && last);
        } else if line.starts_with("//") || (line.starts_with("#[") && !line.contains("macro")) {
            ended = false;
            continue;
        } else {
            let words = line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
            let words: Vec<&str> = words.filter(|w| !w.is_empty()).collect();
            let opens = |w: &&str| ["pub", "crate", "super", "in", "async", "unsafe"].contains(w);
            let mut at = words.iter().skip_while(|w| opens(w)).peekable();
            if line.contains("const fn ") {
                at.next();
            }
            if line.starts_with([' ', '\t']) || !at.next().is_some_and(|w| kinds.contains(w)) {
                return None;
            }
            named.push(*at.next()?);
            within = !last;
        }
        ended = !within;
    }
    ended.then_some(named)
}

// Two sides' items added at one place, ours first and a blank line between; `None` where a side is not of whole items, or one name is on both.
pub(super) fn items(ours: &str, theirs: &str) -> Option<String> {
    let (mine, yours) = (whole(ours)?, whole(theirs)?);
    if yours.iter().any(|name| mine.contains(name)) {
        return None;
    }
    let apart = ours.ends_with("\n\n") || theirs.starts_with('\n');
    Some(format!("{ours}{}{theirs}", if apart { "" } else { "\n" }))
}

// `text` with each import that the format laid over several lines on one, and the lines that each of those was: cut by the text merge,
// such a list is a passage of names with no opening. One right under an attribute or a comment is marked ([`HELD_BY`]).
fn gathered(text: &str) -> (String, BTreeMap<String, String>) {
    let (mut out, mut was) = (String::new(), BTreeMap::new());
    let (mut rest, mut above) = (text, "");
    while !rest.is_empty() {
        let end = rest.find('\n').map_or(rest.len(), |n| n + 1);
        let first = &rest[..end];
        let opens =
            !first.starts_with([' ', '\t']) && first.contains("use ") && first.ends_with("{\n");
        let whole = rest
            .find("\n};\n")
            .filter(|_| opens)
            .map(|n| &rest[..n + 4]);
        let one = whole.map(|w| {
            let one: Vec<&str> = w.lines().map(str::trim).collect();
            let one = one.join(" ").replace("{ ", "{").replace(", }", "}");
            one.replace(" }", "}")
        });
        let one = one.filter(|one| line(one).is_some());
        let held = above.starts_with("//") || above.starts_with('#') || above.ends_with([']', '/']);
        if held && (one.is_some() || line(first.trim_end()).is_some()) {
            out.push(HELD_BY);
        }
        above = first.trim();
        match (whole, one) {
            (Some(whole), Some(one)) => {
                out += &one;
                out.push('\n');
                was.insert(one, whole.to_owned());
                rest = &rest[whole.len()..];
            }
            _ => {
                out += first;
                rest = &rest[end..];
            }
        }
    }
    (out, was)
}

// How often `text` says each word outside its comments and imports, and what it calls the names it imports.
fn said(text: &str) -> (BTreeMap<&str, usize>, BTreeSet<String>) {
    let (mut words, mut known) = (BTreeMap::new(), BTreeSet::new());
    for l in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
        if let Some((open, all)) = line(l.trim_start_matches(HELD_BY)) {
            known.extend(
                all.iter()
                    .flat_map(|e| leaves(&open, e))
                    .map(|l| called(&l)),
            );
            continue;
        }
        for word in l.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            *words.entry(word).or_default() += 1;
        }
    }
    (words, known)
}

// A name whose import one side took out, as it used it no more, where the other side wrote a further use of it: the merge holds the use
// and no import (S2428's `Ran`, which the merge by hand had kept).
fn unmet(sides: &[String], text: &str) -> Option<String> {
    let (was, now) = (said(&sides[0]), said(text));
    let count = |of: &BTreeMap<&str, usize>, name: &str| of.get(name).copied().unwrap_or(0);
    let gone = was.1.difference(&now.1);
    let mut used = gone.filter(|name| {
        let mut took = sides[1..]
            .iter()
            .map(|s| said(s))
            .filter(|s| !s.1.contains(*name));
        took.any(|s| count(&now.0, name) > count(&s.0, name))
    });
    used.next().cloned()
}

// A Rust source's three sides (base, ours, theirs) merged by `merge` with each import on one line, and those no side's conflict took
// laid out again as they were.
pub(super) fn merged(
    sides: &[String],
    merge: &dyn Fn(&[String]) -> Result<(String, &'static str), String>,
) -> Result<(String, &'static str), String> {
    let (sides, was): (Vec<String>, Vec<_>) = sides.iter().map(|s| gathered(s)).unzip();
    let (text, rule) = merge(&sides)?;
    if let Some(name) = unmet(&sides, &text) {
        return Err(format!(
            "one side took out the import of `{name}`, which the other names anew"
        ));
    }
    let laid = |line: &str| {
        let found = was
            .iter()
            .rev()
            .find_map(|w| w.get(line.trim_end_matches('\n')));
        found.cloned().unwrap_or_else(|| line.to_owned())
    };
    let text = text.replace(HELD_BY, "");
    Ok((text.split_inclusive('\n').map(laid).collect(), rule))
}

#[cfg(test)]
mod tests;
