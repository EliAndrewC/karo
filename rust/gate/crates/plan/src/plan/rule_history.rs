// WHAT WAS TRIED BEFORE AT A PROCESS RULE: `make rule-history RULE=<IDENT>.<rule> [FILES="<paths>"]`. It prints the heading and the
// `Reopens` line of each history entry to look at, newest first, so that a further attempt at a rule is told from a first one, and learns
// why the one before was not enough. It judges nothing.
//
// TWO PARTS. To read first: each entry that names the rule, in its own decision or another's, and each of any decision that shares a
// reviewer note (`RN-253`) or a task with one of those, since an attempt at the same trouble often stands in another decision's history
// under a rule of its own; and each that an entry at the rule says it follows (`followed.rs`). Near: the decision's other entries, and those that name a rule cited in the files named.
//
// An entry's notes and tasks are those its heading names. Read from its whole text, they gave 24 entries for one
// rule in place of 14, the rest by tasks that an entry names only in passing.
//
// A shared note counts the tasks its own text names: without that, an attempt the note itself tells of is missed. ONE STEP is taken and no
// more: two reach entries that have nothing to do with the rule.
//
// A rule that no card names is looked for all the same, since a new one is asked about before it is written.
//
// WHAT AN ANSWER LEFT OUT (`left_out.rs`): asked by `make decide`, it gives of the same entries those that the answers do not name.
//
// Every asker is in the program (S2304): `make decide` once started the gate again for each rule, and each start read every history.
//
// WHOEVER ASKS OF THE TREE (no HISTORIES=) is a builder whose task named no rule at its start, for the most part, and has what
// `make plan-section` gives one whose task did: the card's words, the trigger's form, and the entries that name the rule whole while `ROOM`
// holds them. Given headings alone, 66 of 74 such builders then opened the rule's own pages (S2938, 2026-12-28 to 12-29).
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::checks::git_text;

use super::histories::{self, Texts};
use super::rule::{card, card_path, cited, split, HOME};

mod followed;
mod left_out;
mod places;
mod same_files;
mod trigger;
mod words;
pub(super) use left_out::{left_out, Left};
pub(super) use places::places;
pub use places::ENTRY_FORM;
pub(super) use same_files::same_files;
pub use trigger::trigger_form;
pub(super) use trigger::{owes, trigger};

// The most bytes of entries shown whole for one task, all its rules together: a GUESS, room for some seven of the middle entry's 783.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
pub(super) const ROOM: usize = 6_000;

// How `report` gives the entries to read first.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    // each by its heading and its `Reopens` lines
    Headings,
    // those that name the rule whole while `ROOM` holds them, below the card's words and the trigger's form
    Builder,
    // each with all its words
    Whole,
}

pub const USAGE: &str =
    "usage: make rule-history RULE=<IDENT>.<rule> [FILES=\"<the files the task names>\"] [HISTORIES=<a review bundle's folder of the decisions its change wrote in>]\n   or: make rule-history WORDS=\"<words>|<other words>\" [HISTORIES=<the same>]\n";

static NOTE: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"\bRN-\d+\b").unwrap_or_else(|e| unreachable!("{e}"))
});
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    karo_text::regex::build(r"\b20\d\d-\d\d-\d\d\b").unwrap_or_else(|e| unreachable!("{e}"))
});

// One entry of a decision's history: its decision, where it stands, its heading, its text whole, its `Reopens` lines, the last
// day its heading gives ("" where it gives none), and the reviewer notes and tasks its heading names, which are those it came from.
struct Entry {
    ident: String,
    at: String,
    heading: String,
    text: String,
    reopens: Vec<String>,
    day: String,
    sources: BTreeSet<String>,
}

// The reviewer notes `text` names.
fn notes(text: &str) -> impl Iterator<Item = String> + '_ {
    let found = NOTE.find_iter(text).map_while(Result::ok);
    found.map(|m| m.as_str().to_owned())
}

// Does `text` hold `cited`, no letter, digit or `_` on either side?
fn whole(text: &str, cited: &str) -> bool {
    let of = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    text.match_indices(cited).any(|(at, _)| {
        !of(text[..at].chars().next_back()) && !of(text[at + cited.len()..].chars().next())
    })
}

// Does `text` name `rule` of `ident`: cited whole anywhere, or bare in backticks where it is the decision's `own`?
fn named_in(text: &str, own: bool, (ident, rule): (&str, &str)) -> bool {
    whole(text, &format!("{ident}.{rule}")) || (own && text.contains(&format!("`{rule}`")))
}

impl Entry {
    fn new(ident: &str, at: String, heading: &str) -> Self {
        let days = DATE.find_iter(heading).map_while(Result::ok);
        let mut sources = tasks(heading);
        sources.extend(notes(heading));
        Self {
            ident: ident.to_owned(),
            at,
            heading: heading.to_owned(),
            text: heading.to_owned(),
            reopens: Vec::new(),
            day: days
                .map(|m| m.as_str())
                .max()
                .unwrap_or_default()
                .to_owned(),
            sources,
        }
    }

    // Does it name `rule` of `ident`, in its heading or below it?
    fn names(&self, ident: &str, rule: &str) -> bool {
        named_in(&self.text, self.ident == ident, (ident, rule))
    }
}

// What `make plan-section` shows of one rule: its words as its card has them, "" for one on no card; its entries to read first, those that
// name it whole as far as there was room and the rest by their headings; and how many others its decision holds.
pub(super) struct Shown {
    pub words: String,
    pub first: Vec<String>,
    pub others: usize,
}

// The tasks `text` names, `477 T486` or `S1509`.
fn tasks(text: &str) -> BTreeSet<String> {
    let all = histories::ids(text).into_iter();
    all.map(|(_, _, id)| id.trim_start_matches("standalone ").to_owned())
        .collect()
}

// The entries of the text of the file `at`, each from its `## ` heading to the next.
fn entries(ident: &str, at: &str, text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    // whether the line before is of a `Reopens` bullet, which a wrapped line goes on
    let mut open = false;
    for (n, line) in text.lines().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            open = false;
            out.push(Entry::new(ident, format!("{at}:{}", n + 1), heading.trim()));
            continue;
        }
        let Some(entry) = out.last_mut() else {
            continue;
        };
        let words = line.trim();
        entry.text.push('\n');
        entry.text.push_str(line.trim_end());
        if let Some(case) = words.strip_prefix("- **Reopens**:") {
            entry.reopens.push(case.trim().to_owned());
            open = true;
        } else if words.is_empty() || words.starts_with("- ") {
            open = false;
        } else if let Some(case) = entry.reopens.last_mut().filter(|_| open) {
            case.push(' ');
            case.push_str(words);
        }
    }
    out
}

// Every entry of every decision in `texts`, newest first; of one day, as their files have them.
fn all(texts: &Texts) -> Vec<Entry> {
    let mut out = Vec::new();
    for (path, text) in texts
        .iter()
        .filter(|(p, _)| **p != card_path(histories::ident_of(p)))
    {
        out.extend(entries(histories::ident_of(path), path, text));
    }
    out.sort_by(|a, b| b.day.cmp(&a.day));
    out
}

// The tree's own entries, read once in a call that holds its reads.
fn of_tree(root: &Path) -> Rc<Vec<Entry>> {
    super::once::made("history entries", root, || all(&histories::of(root)))
}

// The rules that `files`, paths or folders of `root`, cite on a `PROCESS:` line.
fn beside(root: &Path, files: &[String]) -> BTreeSet<(String, String)> {
    if files.is_empty() {
        return BTreeSet::new();
    }
    let mut args = vec!["grep", "-h", "-I", "--untracked", "PROCESS:", "--"];
    args.extend(files.iter().map(String::as_str));
    cited(&git_text(root, &args))
}

// The notes and tasks of the entries that name the rule, with the tasks those notes' own texts name.
fn shared(root: &Path, naming: &[&Entry]) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = naming.iter().flat_map(|e| e.sources.clone()).collect();
    let told: Vec<String> = out
        .iter()
        .filter(|id| id.starts_with("RN-"))
        .filter_map(|id| histories::note(root, id))
        .map(|(_, text)| text)
        .collect();
    for text in told {
        out.extend(tasks(&text));
    }
    out
}

// Why an entry of the rule's own decision is near.
const SAME: &str = "the same decision";

// One entry as it is printed, with why it is there.
fn printed(e: &Entry, why: &str) -> String {
    let mut md = format!("- {}: {} [{why}] {}\n", e.ident, e.heading, e.at);
    for case in &e.reopens {
        let _ = writeln!(md, "  Reopens: {case}");
    }
    md
}

// `--rule-history [--histories DIR] <IDENT>.<rule> ROOT [FILE ...]`: what it prints, None where the words are of no such form. The decisions
// that stand under DIR, a review bundle's folder, are read there in place of the root's, the others at the commit it names; all else is the root's.
// `--rule-history [--histories DIR] --words WORDS ROOT`: the entries and the rules that hold the words, read from the same places.
#[must_use]
pub fn cli(args: &[String]) -> Option<String> {
    let (from, args) = match args {
        [flag, dir, rest @ ..] if flag == "--histories" => (Some(Path::new(dir)), rest),
        _ => (None, args),
    };
    if let [flag, asked, root] = args {
        if flag == "--words" {
            let root = Path::new(root);
            return Some(words::search(root, from.unwrap_or(root), asked));
        }
    }
    let [cite, root, files @ ..] = args else {
        return None;
    };
    let rule = split(cite)?;
    let root = Path::new(root);
    let form = if from.is_some() {
        Form::Headings
    } else {
        Form::Builder
    };
    Some(report(root, from.unwrap_or(root), rule, files, form))
}

// The entries to read first and those near, each with why it is there.
type Parts<'e> = (Vec<(&'e Entry, String)>, Vec<(&'e Entry, String)>);

// `entries` parted for the rule: those to read first and those near.
fn parted<'e>(
    root: &Path,
    entries: &'e [Entry],
    (ident, rule): (&str, &str),
    files: &[String],
) -> Parts<'e> {
    let naming: Vec<&Entry> = entries.iter().filter(|e| e.names(ident, rule)).collect();
    let shared = shared(root, &naming);
    let followed = followed::followed(&naming, (ident, rule));
    let beside = beside(root, files);
    let (mut first, mut near) = (Vec::new(), Vec::new());
    for e in entries {
        let of: Vec<String> = e.sources.intersection(&shared).cloned().collect();
        let after: Vec<String> = e.sources.intersection(&followed).cloned().collect();
        if e.names(ident, rule) {
            first.push((e, "names the rule".to_owned()));
        } else if !of.is_empty() {
            first.push((e, format!("shares {}", of.join(", "))));
        } else if !after.is_empty() {
            let after = after.join(", ");
            first.push((e, format!("followed by one that names the rule: {after}")));
        } else if e.ident == ident {
            near.push((e, SAME.to_owned()));
        } else if let Some((i, r)) = beside.iter().find(|(i, r)| e.names(i, r)) {
            near.push((e, format!("names {i}.{r}, cited in the files")));
        }
    }
    (first, near)
}

// One entry with all its words, so that nobody opens its file for them.
fn whole_entry(e: &Entry, why: &str) -> String {
    let body = e.text.strip_prefix(&e.heading).unwrap_or_default().trim();
    format!("- {}: {} [{why}] {}\n{body}\n", e.ident, e.heading, e.at)
}

// One entry whole where it names the rule and `room`, in bytes, still holds it, which it is then taken from; else by its heading.
fn fitted(e: &Entry, why: &str, (ident, rule): (&str, &str), room: &mut usize) -> String {
    if !e.names(ident, rule) || e.text.len() > *room {
        return printed(e, why);
    }
    *room -= e.text.len();
    whole_entry(e, "whole")
}

// The words of `rule` on the card whose text is `text`, "" for one that is not there.
fn words_of(text: &str, rule: &str) -> String {
    let found = card(text).into_iter().find(|(name, _)| name == rule);
    found.map(|(_, words)| words).unwrap_or_default()
}

// What is shown of the rule, the entry of the task `own` left out; None where the tree holds no decisions. The entries that name the rule are
// given whole, the newest first, while `room`, in bytes, holds them; what they take is taken from it.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.earlier_attempts_printed
pub(super) fn first(
    root: &Path,
    (ident, rule): (&str, &str),
    own: &str,
    room: &mut usize,
) -> Option<Shown> {
    root.join(HOME).is_dir().then(|| {
        let entries = of_tree(root);
        let (first, near) = parted(root, &entries, (ident, rule), &[]);
        let others = |e: &Entry| !e.sources.contains(own);
        let first = first.iter().filter(|(e, _)| others(e));
        let first = first.map(|(e, why)| fitted(e, why, (ident, rule), room));
        let text = std::fs::read_to_string(root.join(card_path(ident))).unwrap_or_default();
        Shown {
            words: words_of(&text, rule),
            first: first.collect(),
            others: near.iter().filter(|(e, _)| others(e)).count(),
        }
    })
}

// What is printed of the earlier attempts at a rule, the decisions under `from` in place of the tree's where it is another folder; the entries
// to read first as `form` says.
pub(super) fn report(
    root: &Path,
    from: &Path,
    (ident, rule): (&str, &str),
    files: &[String],
    form: Form,
) -> String {
    let (texts, entries) = if from == root {
        (histories::of(root), of_tree(root))
    } else {
        let texts = histories::laid_over(root, from);
        let entries = all(&texts);
        (Rc::new(texts), Rc::new(entries))
    };
    let (first, near) = parted(root, &entries, (ident, rule), files);
    let mut md = format!(
        "rule-history: {ident}.{rule}\n{}",
        place(&texts, ident, rule)
    );
    if !entries.iter().any(|e| e.names(ident, rule)) {
        md.push_str("No history entry names it.\n");
    }
    // above the entries, since a long list is often cut at its end
    if form == Form::Builder {
        let text = texts.get(&card_path(ident)).map_or("", String::as_str);
        let words = words_of(text, rule);
        if !words.is_empty() {
            let _ = writeln!(md, "Its card says: {words}");
        }
        md += &owes("<task>", &[(ident, rule)]);
        md += &trigger("<task>", (ident, rule), true);
        md += &places(root, &[(ident, rule)]);
    }
    let mut room = ROOM;
    let mut one = |e: &Entry, why: &str| match form {
        Form::Headings => printed(e, why),
        Form::Builder => fitted(e, why, (ident, rule), &mut room),
        Form::Whole => whole_entry(e, why),
    };
    let to_read: String = first.iter().map(|(e, why)| one(e, why)).collect();
    let beside: String = near.iter().map(|(e, why)| printed(e, why)).collect();
    let _ = write!(md, "\nTO READ FIRST, the entries that name the rule or share a reviewer note or a task with one that does, and those one at the rule says it follows: {}\n{to_read}", first.len());
    let _ = write!(
        md,
        "\nNEAR, the decision's other entries and those naming a rule the files cite: {}\n{beside}",
        near.len()
    );
    md
}

// What is said of a rule that stands on no card, "" for one that does.
fn place(texts: &Texts, ident: &str, rule: &str) -> String {
    let path = card_path(ident);
    match texts.get(&path) {
        None => format!("No decision {HOME}/{ident}/ stands: a new one, or a wrong name.\n"),
        Some(text) if !card(text).iter().any(|(name, _)| name == rule) => {
            format!("{path} names no such rule: a new one, or a wrong name.\n")
        }
        Some(_) => String::new(),
    }
}

#[cfg(test)]
mod tests;
