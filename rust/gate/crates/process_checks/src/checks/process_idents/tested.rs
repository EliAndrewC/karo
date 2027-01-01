// The checked rule `tested_behaviors_stated`: each test of the code citing a new-layout ident says which rule of the ident's card it
// tests. It does so on a comment line opening `Asserts` (`// Asserts <IDENT>.<rule>.`): a Rust `#[test]` in its doc comment or a body
// comment, a guard suite's case (`tested/suite.rs`) in a `#` comment of its section or, under no heading, directly above it. Or the
// test names a rule of another decision so, the one it does assert: a file often cites several, and a test of it seldom holds a rule of
// each (S2309: of 153 older tests refused in four hours, 99 named another decision's rule already). Else the test must be listed in the ident's `untested_by_design` in `ident.json` (`{"tests": "<file>", "<file>::<test>" or "<directory>/",
// "why": ...}`, which covers every test under it: `untested.rs`; one covering no test that owes a rule is refused). The check refuses a file with any
// other test, naming each. A program checks this, and not the `process-format` agent, because the tests' text would be most of the
// bundle the agent reads, for this one rule.
//
// It is asked of the tests a change adds or edits and of no other, so by `--delta` alone, which has a base to tell them by ([`Stood`]). A
// test that stood is not read again because its code gained a citation: of 143 so refused in eleven hours, one came to name a rule of
// the decision (S2736). The whole check asks the form of the entries and of the names, and no test for a rule.
//
// A test that names a card's rule on no `Asserts` line is refused, whatever entry covers it. A builder who converts a decision
// may change a test file only where the file cites the decision, tests code that cites it or states a rule of it on an `Asserts` line
// (`karo_gate_comments::ident_scope`, whose `asserted` is read here too). If a bare name passed here, the hand-in could refuse the file as
// out of scope. A comment that only mentions a rule and does not test it must name the decision alone, without `.<rule>`.
//
// The tests are found from the code files citing the ident as the tree stands (`refs.rs`'s `Scan::code`: its citations and its rules'
// files), never from the stored `refs.json`. A file that names the ident on `Asserts` lines alone is no such code file. In a builder's tree that file stays as the base had it until the hand-in writes it again,
// so a test the work had just brought in would pass unread. `karo_gate_comments::test_files` finds them, as it does for a conversion's
// scope: a `.rs` file's own `#[test]`s, its module's `tests.rs` and `tests/` directory, its parent's `tests/<stem>.rs`, and for a
// guard's file, one under the `src/guards/` of a crate of `rust/guard/` or of the project's own guards, its suite `tests/hooks/test-<guard>.sh`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use karo_gate_comments::{comment_form, ident_scope, test_files};
use karo_gate_core::record::repo::cat_blobs;
use karo_gate_process_claims::process::each::each;
use serde_json::Value;

use super::format::rule;
use super::place;

mod suite;

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
// The ident.json key listing tests untested by design.
pub(super) const DESIGN: &str = "untested_by_design";

// One test of the code citing an ident: its file, its name (a suite case's label) and the words a citation of a rule is read from, a
// line each: a Rust test's doc and body comments; a suite case's section heading and that section's comments, or under no heading the
// comment directly above it. And what it is told by from the test as it stood: its code, and what its `Asserts` lines say.
#[derive(Clone)]
pub(super) struct Listed {
    pub file: String,
    pub name: String,
    pub text: String,
    code: String,
}

impl Listed {
    // The test `name` of `file`, its comments `text`, its code the lines `code`. Its other comments are left out of what it is told by,
    // so that one reworded makes no edited test.
    fn new(file: &str, name: String, text: String, code: &[&str]) -> Self {
        let said = text.lines().filter_map(ident_scope::asserted);
        let told: Vec<&str> = code.iter().copied().chain(said).map(str::trim).collect();
        Self {
            code: told.join("\n"),
            file: file.to_owned(),
            name,
            text,
        }
    }
}

// The tests of each test file, parsed once a run: many decisions cite the code of the same files, and the whole-tree check parsed
// each of those files again for each of them.
// PROCESS: TARGET_TIME_RATCHETED.quick_on_the_run
#[derive(Default)]
pub(super) struct Parsed(Mutex<HashMap<String, Arc<OnceLock<Vec<Listed>>>>>);

impl Parsed {
    // The tests of the file `rel` under `root`. One that several decisions ask for at once is parsed by the first, and no other
    // file waits on it.
    pub(super) fn of(&self, root: &Path, rel: &str) -> Vec<Listed> {
        let held = {
            let mut files = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            Arc::clone(files.entry(rel.to_owned()).or_default())
        };
        held.get_or_init(|| tests_of(root, rel)).clone()
    }
}

// The tests a change leaves as they stood: every test of a file it does not hold, and each its files held at the base by the same name
// with the same code, in whichever of them, so that a test moved with its file is no new one.
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
pub(super) struct Stood<'a> {
    changed: &'a [String],
    was: HashSet<(String, String)>,
    // The test files a judgment of the change can turn on: its own, those gone among them, and those of the code it holds.
    near: BTreeSet<String>,
    // The tests of each of those as it stands, read once: several decisions cite the code of one file, and each asked for its tests.
    now: BTreeMap<String, Vec<Listed>>,
}

impl<'a> Stood<'a> {
    // Those of the change `changed`, its test files read at the base by one git process.
    pub(super) fn at(root: &Path, changed: &'a [String]) -> Self {
        let files: Vec<&String> = changed.iter().filter(|f| test_files::may_be(f)).collect();
        let mut was = Vec::new();
        if !files.is_empty() {
            let base = crate::checks::delta_base(root);
            let asks: Vec<String> = files.iter().map(|f| format!("{base}:{f}")).collect();
            for (file, text) in files.iter().zip(cat_blobs(root, &asks)) {
                tests_in(file, &text, &mut was);
            }
        }
        let near: BTreeSet<String> = files
            .into_iter()
            .cloned()
            .chain(test_files::of(root, changed))
            .collect();
        let paths: Vec<&String> = near.iter().collect();
        let now = each(&paths, |f| ((*f).clone(), tests_of(root, f)));
        Self {
            changed,
            was: was.into_iter().map(|t| (t.name, t.code)).collect(),
            now: now.into_iter().collect(),
            near,
        }
    }

    pub(super) fn near(&self) -> &BTreeSet<String> {
        &self.near
    }

    // Whether the change holds `file`.
    pub(super) fn changes(&self, file: &str) -> bool {
        self.changed.iter().any(|f| f == file)
    }

    fn holds(&self, t: &Listed) -> bool {
        !self.changed.contains(&t.file) || self.was.contains(&(t.name.clone(), t.code.clone()))
    }
}

// Each `#[test]` of a Rust file's `text`: its name and its doc and body comments.
fn rust_tests(rel: &str, text: &str, out: &mut Vec<Listed>) {
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        if line.trim_ascii() != "#[test]" {
            continue;
        }
        // its doc: the comment run above it, in any comment form
        let mut said: Vec<&str> = comment_form::item_doc(&lines, at)
            .into_iter()
            .map(str::trim)
            .collect();
        let Some((head, sig)) = lines
            .iter()
            .enumerate()
            .skip(at + 1)
            .find(|(_, l)| l.contains("fn "))
        else {
            continue;
        };
        let name = sig
            .split_once("fn ")
            .and_then(|(_, r)| r.split('(').next())
            .unwrap_or_default()
            .trim();
        let close = format!("{}}}", &sig[..sig.len() - sig.trim_start().len()]);
        // its body to its closing brace at its own indent, none where it closes on its signature's line, and never past the
        // next test: read on past a one-line test, the body would take the next test's doc as its own
        let end = if sig.trim_end().ends_with('}') {
            head + 1
        } else {
            lines
                .iter()
                .skip(head + 1)
                .position(|l| *l == close || l.trim_ascii() == "#[test]")
                .map_or(lines.len(), |n| head + 1 + n)
        };
        said.extend(
            lines[head + 1..end]
                .iter()
                .filter_map(|l| comment_form::text(l))
                .map(str::trim),
        );
        let code: Vec<&str> = lines[at..end]
            .iter()
            .filter(|l| comment_form::text(l).is_none())
            .copied()
            .collect();
        out.push(Listed::new(rel, name.to_owned(), said.join("\n"), &code));
    }
}

// Whether `file` names the ident `name`'s rules on `Asserts` lines alone and cites it nowhere: tests of some other code, one of which
// states a rule of it. Taken for code citing the ident, it would owe a rule from every other test it holds (S2312).
fn asserts_alone(root: &Path, name: &str, file: &str) -> bool {
    let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
    // the text searched once, not each of its lines
    let lines = super::rules::spans(name, &text).into_iter().map(|s| {
        let from = text[..s.start].rfind('\n').map_or(0, |n| n + 1);
        text[from..].lines().next().unwrap_or_default()
    });
    let mut naming = lines.peekable();
    naming.peek().is_some()
        && naming.all(|l| ident_scope::asserted(l).is_some())
        && !ident_scope::cites(&text, name)
}

// The test files that owe a rule of the ident `name`: those of `code`, less the files there that name its rules in a test's own
// statement alone ([`asserts_alone`]).
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
fn owing(root: &Path, name: &str, code: &[String]) -> Vec<String> {
    let cites = |f: &&String| !asserts_alone(root, name, f);
    let citing: Vec<String> = code.iter().filter(cites).cloned().collect();
    test_files::of(root, &citing)
}

// Each test of the file `rel`, whose text is `text`: a script's cases, else its `#[test]`s.
fn tests_in(rel: &str, text: &str, out: &mut Vec<Listed>) {
    if Path::new(rel)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("sh"))
    {
        suite::cases(rel, text, out);
    } else {
        rust_tests(rel, text, out);
    }
}

// Each test of the file `rel` as it stands under `root`.
fn tests_of(root: &Path, rel: &str) -> Vec<Listed> {
    let text = std::fs::read_to_string(root.join(rel)).unwrap_or_default();
    let mut out = Vec::new();
    tests_in(rel, &text, &mut out);
    out
}

// Those of `code` with a test file that `near` holds, told by their paths: to look each one's test files up on the disk, for every
// decision, cost more than reading those that matter. One that holds its own tests is its own test file.
// PROCESS: GATE_PREFLIGHT_FIRST.builder_checks_cheap_first
fn beside(code: &[String], near: &BTreeSet<String>) -> Vec<String> {
    let files: BTreeSet<&str> = near.iter().map(String::as_str).collect();
    let tested = |f: &&String| {
        near.contains(*f) || !test_files::among(&files, std::slice::from_ref(*f)).is_empty()
    };
    code.iter().filter(tested).cloned().collect()
}

// The tests of `code`, the files citing an ident, in the order found; of the test files `near` holds alone, where it is given. Those
// that `stood` has read are taken from it, the others from `parsed`.
pub(super) fn listed(
    root: &Path,
    code: &[String],
    near: Option<&BTreeSet<String>>,
    stood: Option<&Stood<'_>>,
    parsed: &Parsed,
) -> Vec<Listed> {
    let mut out = Vec::new();
    let mut files = test_files::of(root, code);
    files.retain(|f| near.is_none_or(|near| near.contains(f)));
    for rel in files {
        match stood.and_then(|s| s.now.get(&rel)) {
            Some(read) => out.extend(read.iter().cloned()),
            None => out.extend(parsed.of(root, &rel)),
        }
    }
    out
}

// The first rule of the ident `name`, whose card names `card`, that `text` names.
fn named(name: &str, card: &[(String, usize)], text: &str) -> Option<String> {
    super::rules::in_line(name, text)
        .into_iter()
        .find(|r| card.iter().any(|(c, _)| *r == format!("{name}.{c}")))
}

// Whether the test `t` states a rule of the ident `name`, whose card names `card`: names it on an `Asserts` line.
pub(super) fn stated(name: &str, card: &[(String, usize)], t: &Listed) -> bool {
    t.text
        .lines()
        .filter_map(ident_scope::asserted)
        .any(|said| named(name, card, said).is_some())
}

// Whether the test `t` states a rule of any decision whose card, as it stands under `root`, names it, or that the list of those
// standing elsewhere gives it: a name neither has is no rule.
fn states_another(root: &Path, t: &Listed) -> bool {
    let word = |c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.');
    let far = super::elsewhere::read(root, &mut Vec::new());
    t.text
        .lines()
        .filter_map(ident_scope::asserted)
        .flat_map(|said| said.split(word))
        .filter_map(|w| Some((w.split_once('.')?.0, w)))
        .filter(|(name, _)| crate::checks::process_coverage::ledger::ident_form(name))
        .any(|(name, w)| {
            if far.has_rule(w) {
                return true;
            }
            let card = super::rules::card(root, name, &mut Vec::new());
            named(name, &card, w).is_some()
        })
}

// The line stating `rule` in the test file `file`, a comment of its kind.
fn form(file: &str, rule: &str) -> String {
    let marker = if file.ends_with(".rs") { "//" } else { "#" };
    format!("`{marker} Asserts {rule}.`")
}

// The refusal of each file of `tests` whose tests name a rule of the card on no `Asserts` line, each test with the line to write.
fn bare(name: &str, card: &[(String, usize)], tests: &[Listed], problems: &mut Vec<String>) {
    let mut found: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for t in tests.iter().filter(|t| !stated(name, card, t)) {
        if let Some(r) = named(name, card, &t.text) {
            let fix = format!("{} ({})", t.name, form(&t.file, &r));
            found.entry(&t.file).or_default().push(fix);
        }
    }
    for (file, fixes) in found {
        problems.push(format!(
            "{file}: a rule of {name} named on no comment line opening `Asserts`, the one form a test states a rule in - write each test's line: {}; a test that only mentions the rule names {name} without it {}",
            fixes.join(", "),
            rule("tested_behaviors_stated")
        ));
    }
}

// An entry of the ident's `untested_by_design`: the tests it names, whether it gives a why, whether it covers a test found, and
// whether one it covers stands in a file that owes the ident a rule ([`owing`]).
struct Entry {
    tests: String,
    why: bool,
    found: bool,
    owed: bool,
}

// Whether the entry naming `tests` covers a test file `near` holds: that file, a test of it, or a directory above it.
fn reaches(tests: &str, near: &BTreeSet<String>) -> bool {
    let place = tests.split("::").next().unwrap_or(tests);
    near.iter().any(|f| super::untested::covers(place, f, ""))
}

// `near` with every test file of `code` under an entry of the ident.json `v` that [`reaches`] it: read in part, a directory whose one
// test the change took would be called empty while another stands there.
fn widened(root: &Path, code: &[String], v: &Value, near: &BTreeSet<String>) -> BTreeSet<String> {
    let entries = v.get(DESIGN).and_then(Value::as_array);
    let reached: Vec<&str> = entries
        .into_iter()
        .flatten()
        .filter_map(|e| e.get("tests").and_then(Value::as_str))
        .filter(|tests| reaches(tests, near))
        .collect();
    let mut wide = near.clone();
    if !reached.is_empty() {
        let mut files = test_files::of(root, code);
        files.retain(|f| reached.iter().any(|e| super::untested::covers(e, f, "")));
        wide.extend(files);
    }
    wide
}

// The refusal of each entry of `design`, the list in `json`, that nothing asks for: it covers no test found, or tests only of files
// that owe the ident `name` no rule. Left in silence, the second kind had grown to 193 of 2,208 entries (S2322, S2353).
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
fn unasked(json: &str, name: &str, design: &[Entry], problems: &mut Vec<String>) {
    for e in design.iter().filter(|e| !e.owed) {
        let why = if e.found {
            format!("covers only tests that owe {name} no rule, their files naming it on `Asserts` lines alone")
        } else {
            format!("names no test of the code citing {name}")
        };
        problems.push(format!(
            "{json}: the {DESIGN} entry {} {why} - take it out {}",
            e.tests,
            rule("tested_behaviors_stated")
        ));
    }
}

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
// `tested_behaviors_stated` of the new-layout ident `name`, cited by the files `code`, its `ident.json` `v`; `stood` the tests a change
// leaves as they were, none given by a check of no change, which asks no test for a rule. With `near`, the change leaves the ident's own
// files alone, and only the test files it holds are read, with the rest of a directory an entry names above one of them ([`widened`]): an
// entry of any other covers what it did.
pub(super) fn check(
    root: &Path,
    name: &str,
    code: &[String],
    v: &Value,
    (stood, near, parsed): (Option<&Stood<'_>>, Option<&BTreeSet<String>>, &Parsed),
    problems: &mut Vec<String>,
) {
    let mut scratch = Vec::new();
    let card = super::rules::card(root, name, &mut scratch);
    let rules: Vec<String> = card.iter().map(|(r, _)| format!("{name}.{r}")).collect();
    let wide = near.map(|near| widened(root, code, v, near));
    let beside = wide.as_ref().map(|wide| beside(code, wide));
    let code = beside.as_deref().unwrap_or(code);
    let tests = listed(root, code, wide.as_ref(), stood, parsed);
    let owing = owing(root, name, code);
    bare(name, &card, &tests, problems);
    // the entries listed untested by design
    let json = format!("{}ident.json", place(name));
    let mut design: Vec<Entry> = Vec::new();
    for entry in v
        .get(DESIGN)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(tests) = entry.get("tests").and_then(Value::as_str) else {
            problems.push(format!("{json}: an {DESIGN} entry names no tests - write {{\"tests\": \"<file>\", \"<file>::<test>\" or \"<directory>/\", \"why\": \"<why>\"}} {}", rule("tested_behaviors_stated")));
            continue;
        };
        let why = entry
            .get("why")
            .and_then(Value::as_str)
            .is_some_and(|w| !w.trim().is_empty());
        if !why {
            problems.push(format!("{json}: the {DESIGN} entry {tests} gives no why - say why its tests state no rule of the card (a seam, a parser's corner, plumbing) {}", rule("tested_behaviors_stated")));
        }
        design.push(Entry {
            tests: tests.to_owned(),
            why,
            found: false,
            owed: false,
        });
    }
    // the unstated tests, by file
    let mut unstated: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for t in &tests {
        // a bare name is refused above, in its own words
        if named(name, &card, &t.text).is_some() {
            continue;
        }
        let owes = owing.contains(&t.file);
        let mut covered = false;
        for e in &mut design {
            if super::untested::covers(&e.tests, &t.file, &t.name) {
                e.found = true;
                e.owed |= owes;
                covered |= e.why;
            }
        }
        let asked = stood.is_some_and(|s| !s.holds(t));
        if asked && !covered && owes && !states_another(root, t) {
            unstated
                .entry(t.file.clone())
                .or_default()
                .push(t.name.clone());
        }
    }
    // an entry none of whose files the change can move says nothing here
    design.retain(|e| near.is_none_or(|near| reaches(&e.tests, near)));
    unasked(&json, name, &design, problems);
    let cite = |file: &str| {
        rules.first().map_or_else(
            || {
                format!(
                    "its card names no rule - name the rule each states on {}CLAUDE.md",
                    place(name)
                )
            },
            |first| {
                format!(
                    "state the rule each asserts on a comment line of its own, {} (one of {}), in a Rust test's doc or body, a suite case's section or, under no heading, the comment directly above it, or the rule of another decision it does assert",
                    form(file, first),
                    rules.join(", ")
                )
            },
        )
    };
    for (file, names) in &unstated {
        let count = names.len();
        let plural = if count == 1 { "test" } else { "tests" };
        problems.push(format!(
            "{file}: {count} {plural} of the code citing {name} names no rule of its card: {} - new or edited here: {}, or list it in {json}'s {DESIGN} with why {}",
            names.join(", "),
            cite(file),
            rule("tested_behaviors_stated")
        ));
    }
}
