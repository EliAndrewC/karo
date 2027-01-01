// THE RULES A CHANGE MAY HAVE MADE UNTRUE, asked in one line. The comments of our functions name the rules they carry out. A task answers for
// the rule it names itself (`questions/answers/change.rs`); this finds the others, those cited at the functions whose bodies its tree alters,
// and asks its builder whether any of them stopped holding. No agent is started, and nothing is said where there is none.
//
// WHERE IT IS ASKED: `make decide` prints it beside its dispatch or in its refusal, `make builder-checks` tells it again, and the hand-in
// refuses while the line is not written. Once written it is asked no more, whatever the work alters later. No review reads the answer, so it
// voids no verdict ([`with_line_of`]).
//
// WHAT COUNTS AS ALTERED: a function of Rust or shell (in a script or a make file), outside the tests, that stood before and whose body reads otherwise now. One moved, renamed or
// formatted reads the same: bodies are compared by their tokens over all the changed files, a renamed item's old name read as its new one. A new
// function is left out, since its builder has just written what it cites; so is one renamed and altered at once, which looks new.
//
// A CLOSING HALF's tree holds none of its build half's code, so each build half's commit is read beside the tree, apart from it: what others
// landed since in the same files is none of this task's.
//
// A TRIAL (the GM, 2026-12-30): `make cited-rules` gives its figures, and once [`TRIAL`] tasks have answered and none named a rule, nothing is
// asked any more.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::checks::git_text;
use karo_gate_core::codeid::rust_tokens;
use karo_gate_process_claims::items::rust_items;
use karo_records::features::lookup::{features, At, Which};
use karo_records::features::task_file::listed;

use super::lint::task_line::line_of;
use super::rule::{self, FIELD};
use super::sections::re;
use super::{checklist, inside, once, said, small};

// How many tasks the trial asks.
// PROCESS: GUESS
const TRIAL: usize = 40;
// Past this many rules their names stand without their sentences.
// PROCESS: GUESS
const WORDED: usize = 5;
// How many landed commits of tasks `make cited-rules` looks back over.
// PROCESS: GUESS
const BACK: usize = 50;
// The task that wrote the question. Its own answer is no part of the trial.
const AUTHOR: &str = "S3197";
// Characters to a token, near enough for a cost.
// PROCESS: GUESS
const TOKEN: usize = 4;
// What opens the answer.
const LINE: &str = "**Cited rules.**";

type Rule = (String, String);

// The line that opens a shell function: its indent, its name and what opens its body.
static SHELL: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\s*)(?:function\s+)?([A-Za-z_][A-Za-z0-9_-]*)\s*\(\)\s*([{(])"));

// A file the change touches: its text before and after, "" where it did not stand.
struct Changed {
    path: String,
    was: String,
    now: String,
}

// An item of a file: whether it is a function, its name, its tokens less that name, its body's tokens, and the rules it cites.
struct Unit {
    function: bool,
    at: (String, String),
    name: String,
    unnamed: String,
    body: String,
    cites: BTreeSet<Rule>,
}

// The tokens of `text`, less the comma that formatting puts after a list's last item.
fn tokens(text: &str) -> Vec<String> {
    let read = rust_tokens(text.as_bytes());
    let read = String::from_utf8_lossy(&read).into_owned();
    let mut out: Vec<String> = Vec::new();
    for token in read.split('\0') {
        if matches!(token, ")" | "]" | "}") && out.last().is_some_and(|t| t == ",") {
            out.pop();
        }
        out.push(token.to_owned());
    }
    out
}

// The tokens of the shell in `lines`, its words and every other sign, the lines that are comments left out.
fn shell_tokens(lines: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    let code = lines.iter().filter(|l| !l.trim_start().starts_with('#'));
    for c in code.flat_map(|l| l.chars().chain(['\n'])) {
        let word = c.is_alphanumeric() || c == '_' || c == '-';
        match out.last_mut().filter(|_| word && open) {
            Some(last) => last.push(c),
            None if !c.is_whitespace() => out.push(c.to_string()),
            None => {}
        }
        open = word;
    }
    out
}

// An item as it is read from a file: its name with those it stands in, whether it is a function, the comment above it, its text, and its
// tokens with the place where its body opens.
struct Item {
    whole: String,
    function: bool,
    doc: String,
    text: String,
    tokens: Vec<String>,
    open: usize,
}

// The functions of the shell `text`: each ends at the line that closes it at its own indent, or on the line that opens it. One within another
// is read on its own too.
fn shell_items(text: &str) -> Vec<Item> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let Some(head) = SHELL.captures(line).ok().flatten() else {
            continue;
        };
        let close = format!("{}{}", &head[1], if &head[3] == "{" { '}' } else { ')' });
        let ends = |l: &str| l.trim_end().ends_with(close.trim_start());
        let to = if ends(line) {
            at
        } else {
            let below = lines[at + 1..].iter().position(|l| l.starts_with(&close));
            below.map_or(at, |n| at + 1 + n)
        };
        let above = lines[..at].iter().rev();
        let above = above.take_while(|l| l.trim_start().starts_with('#'));
        let tokens = shell_tokens(&lines[at..=to]);
        out.push(Item {
            whole: head[2].to_owned(),
            function: true,
            doc: above.copied().collect::<Vec<_>>().join("\n"),
            text: lines[at..=to].join("\n"),
            open: tokens.iter().position(|t| t == ")").map_or(0, |n| n + 1),
            tokens,
        });
    }
    out
}

// The items of the file `path`, whose text is `text`.
fn items(path: &str, text: &str) -> Vec<Item> {
    if !is_rust(path) {
        return shell_items(text);
    }
    let read = rust_items(text).into_iter();
    read.map(|(whole, kind, _, _, doc, text)| {
        let tokens = tokens(&text);
        Item {
            function: kind == "function" || kind == "method",
            open: tokens.iter().position(|t| t == "{").unwrap_or(tokens.len()),
            whole,
            doc,
            text,
            tokens,
        }
    })
    .collect()
}

// The items of the file `path` whose text is `text`, each name in `renamed` read as the one it has now.
fn units(path: &str, text: &str, renamed: &BTreeMap<String, String>) -> Vec<Unit> {
    let now = |t: &String| renamed.get(t).unwrap_or(t).clone();
    let read = items(path, text).into_iter();
    read.map(|item| {
        let all: Vec<String> = item.tokens.iter().map(now).collect();
        let bare = item.whole.rsplit('.').next().unwrap_or_default();
        let name = now(&bare.to_owned());
        let named = item.doc.lines().chain(item.text.lines());
        let named = named.filter_map(|l| l.split_once("PROCESS:"));
        let unnamed = all.iter().filter(|t| **t != name);
        Unit {
            function: item.function,
            at: (path.to_owned(), item.whole.replace(bare, &name)),
            unnamed: unnamed.map(String::as_str).collect::<Vec<_>>().join(" "),
            body: all[item.open..].join(" "),
            cites: named.flat_map(|(_, cited)| rule::cited(cited)).collect(),
            name,
        }
    })
    .collect()
}

// The names that items had before and what each is called now: one gone from every file of `files`, and one come that reads the same but for it.
fn renamed(files: &[Changed]) -> BTreeMap<String, String> {
    let none = BTreeMap::new();
    let was: Vec<Unit> = files
        .iter()
        .flat_map(|f| units(&f.path, &f.was, &none))
        .collect();
    let now: Vec<Unit> = files
        .iter()
        .flat_map(|f| units(&f.path, &f.now, &none))
        .collect();
    let names = |all: &[Unit]| -> BTreeSet<String> { all.iter().map(|u| u.name.clone()).collect() };
    let (before, after) = (names(&was), names(&now));
    let come: BTreeMap<&str, &str> = now
        .iter()
        .filter(|u| !before.contains(&u.name))
        .map(|u| (u.unnamed.as_str(), u.name.as_str()))
        .collect();
    was.iter()
        .filter(|u| !after.contains(&u.name))
        .filter_map(|u| Some((u.name.clone(), (*come.get(u.unnamed.as_str())?).to_owned())))
        .collect()
}

// The rules cited, before the change, at the functions whose bodies `files` alter.
fn altered(files: &[Changed]) -> BTreeSet<Rule> {
    let renamed = renamed(files);
    let functions = |path: &str, text: &str, names: &BTreeMap<String, String>| {
        let mut all = units(path, text, names);
        all.retain(|u| u.function);
        all
    };
    let was: Vec<Unit> = files
        .iter()
        .flat_map(|f| functions(&f.path, &f.was, &renamed))
        .collect();
    let now: Vec<Unit> = files
        .iter()
        .flat_map(|f| functions(&f.path, &f.now, &BTreeMap::new()))
        .collect();
    let stood: BTreeSet<&str> = was.iter().map(|u| u.body.as_str()).collect();
    let places: BTreeSet<&(String, String)> = now.iter().map(|u| &u.at).collect();
    let mut out = BTreeSet::new();
    for unit in now.iter().filter(|u| !stood.contains(u.body.as_str())) {
        let same = was.iter().find(|u| u.at == unit.at);
        // one moved to another file is the one of its name that stands no more where it was
        let moved = || {
            let mut gone = was.iter().filter(|u| !places.contains(&u.at));
            gone.find(|u| u.at.1 == unit.at.1)
        };
        out.extend(
            same.or_else(moved)
                .into_iter()
                .flat_map(|u| u.cites.clone()),
        );
    }
    out
}

fn is_rust(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == "rs")
}

// Those of `paths` whose functions are looked at: Rust, make files, and scripts, some of which have no extension.
fn looked_at(paths: impl IntoIterator<Item = String>) -> BTreeSet<String> {
    let read = |p: &String| {
        let kind = Path::new(p).extension();
        let shell = kind.is_none_or(|e| e == "sh" || e == "mk");
        (is_rust(p) || shell) && !small::is_test(p)
    };
    paths.into_iter().filter(read).collect()
}

// The work of the tree `root` against its HEAD.
fn in_tree(root: &Path) -> Vec<Changed> {
    let paths = looked_at(checklist::changed(root)).into_iter();
    paths
        .map(|path| Changed {
            was: git_text(root, &["show", &format!("HEAD:{path}")]),
            now: std::fs::read_to_string(root.join(&path)).unwrap_or_default(),
            path,
        })
        .collect()
}

// The change of the commit `sha` against its first parent.
fn in_commit(root: &Path, sha: &str) -> Vec<Changed> {
    let show = |rev: String| git_text(root, &["show", &rev]);
    looked_at(checklist::commit_paths(root, sha))
        .into_iter()
        .map(|path| Changed {
            was: show(format!("{sha}^:{path}")),
            now: show(format!("{sha}:{path}")),
            path,
        })
        .collect()
}

// The rules cited at the functions that the held task's work alters, its build halves' commits and the tree `root` itself.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked
fn of_work(root: &Path) -> BTreeSet<Rule> {
    let mut out = altered(&in_tree(root));
    for sha in checklist::held_halves(root) {
        out.extend(altered(&in_commit(root, &sha)));
    }
    out
}

// Each of `rules` that stands on its card in the tree `root` and is not among `named`, with its sentence.
fn standing(root: &Path, rules: BTreeSet<Rule>, named: &BTreeSet<Rule>) -> Vec<(String, String)> {
    let asked = rules.into_iter().filter(|r| !named.contains(r));
    asked
        .filter_map(|(ident, name)| {
            let card = once::text(&root.join(rule::card_path(&ident)));
            let (_, sentence) = rule::card(&card).into_iter().find(|(n, _)| *n == name)?;
            Some((format!("{ident}.{name}"), sentence))
        })
        .collect()
}

// The question about `rules`, in one line.
fn question(rules: &[(String, String)]) -> String {
    let listed: Vec<String> = rules
        .iter()
        .map(|(name, sentence)| {
            if rules.len() > WORDED {
                name.clone()
            } else {
                format!("{name}: {sentence}")
            }
        })
        .collect();
    let (n, listed) = (rules.len(), listed.join(" | "));
    format!("the functions this work alters cite {n} rule(s) that its task does not name. Does the work make any of them untrue? Read the card of one in doubt; start no agent. Answer once the code is written, in the section, above its question lists and not while a review runs (it voids no verdict), by a line of its own: `{LINE} none`, or `{LINE} <IDENT>.<rule>: <what you put right, its text or the code>`. They are: {listed}")
}

// The answer that `text` holds, None where there is none yet.
fn answer(text: &str) -> Option<&str> {
    let said = text.lines().find_map(|l| l.strip_prefix(LINE))?.trim();
    (!said.is_empty() && !said.starts_with('<')).then_some(said)
}

// Does the answer `said` name a rule that no longer held? One that opens with `none` does not, whatever rules it goes on to name as holding.
fn found(said: &str) -> bool {
    let none = said.to_lowercase().starts_with("none");
    !none && !rule::cited(said).is_empty()
}

// Each answer of the trial, from the task files of the tree `root`, open and closed.
fn answers(root: &Path) -> Vec<String> {
    let homes = features(At::Tree(root), Which::All).unwrap_or_default();
    let homes = std::iter::once(None).chain(homes.iter().map(Some));
    let files = homes.flat_map(|home| listed(At::Tree(root), home).unwrap_or_default());
    let texts = files.filter_map(|f| f.task.ok());
    texts
        .filter(|t| t.id != AUTHOR)
        .filter_map(|t| answer(&t.text).map(str::to_owned))
        .collect()
}

// Is the trial over, its tasks all asked and no rule found that stopped holding?
fn over(answers: &[String]) -> bool {
    answers.len() >= TRIAL && !answers.iter().any(|a| found(a))
}

// The question that the builder of `task`, whose section stands in the feature at `dir`, has still to answer of the work in the tree `root`;
// None where nothing is asked: no builder's tree, the line written, no such rule, or the trial over.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.cited_rules_asked
#[must_use]
pub fn unanswered(root: &Path, dir: &Path, task: &str) -> Option<String> {
    let sections = once::sections(dir);
    let section = sections.get(task)?;
    if answer(section).is_some() || !checklist::builders(root) {
        return None;
    }
    let boxes = once::text(&dir.join("tasks.md"));
    let held = karo_text::layout::common_dir(root).map(|c| karo_text::builder_pool::read(&c));
    let held = held.into_iter().flatten().filter(|t| t.tree == root);
    let own = std::iter::once(task.to_owned())
        .chain(inside::named(section).into_iter().map(|(_, t, _)| t))
        .chain(held.flat_map(|t| t.tasks));
    let named = own
        .filter_map(|t| rule::of_line(line_of(&boxes, &t)?).map(rule::cited))
        .flatten()
        .collect();
    let rules = standing(root, of_work(root), &named);
    (!rules.is_empty() && !over(&answers(root))).then(|| question(&rules))
}

// The section `now` with its answer as the reviewed text `was` has it, so that writing it changes nothing a review read.
pub(super) fn with_line_of(was: &str, now: &str) -> String {
    let line = |text: &str| {
        let found = text.lines().find(|l| l.starts_with(LINE));
        found.map(str::to_owned)
    };
    let Some(own) = line(now) else {
        return now.to_owned();
    };
    let Some(then) = line(was) else {
        let apart = format!("{own}\n\n");
        let gone = if now.contains(&apart) { &apart } else { &own };
        return now.replacen(gone.as_str(), "", 1);
    };
    now.replacen(&own, &then, 1)
}

// What the commit `sha` would have been asked, its task's rule read from the task's file that it changed.
fn of_commit(root: &Path, sha: &str) -> Vec<(String, String)> {
    let show = |rev: &str, path: &str| git_text(root, &["show", &format!("{rev}:{path}")]);
    let paths = git_text(
        root,
        &[
            "diff",
            "--no-renames",
            "--name-only",
            &format!("{sha}^"),
            sha,
        ],
    );
    let filed = paths.lines().filter(|p| p.starts_with("specs/"));
    let named: BTreeSet<Rule> = filed
        .filter(|p| Path::new(p).extension().is_some_and(|e| e == "md"))
        .flat_map(|p| {
            let text = show(sha, p);
            let field = text
                .lines()
                .find_map(|l| l.strip_prefix(FIELD)?.strip_prefix(": "));
            field.map(rule::cited).unwrap_or_default()
        })
        .collect();
    standing(root, altered(&in_commit(root, sha)), &named)
}

// Does the subject `line` open with a task's id, `S3197: ...` or `534 T03: ...`?
fn of_task(line: &str) -> bool {
    let id = line.split_once(':').map_or("", |(id, _)| id);
    let task = id.rsplit(' ').next().unwrap_or_default();
    let digits = task.trim_start_matches(['S', 'T']);
    task.len() == digits.len() + 1 && digits.starts_with(|c: char| c.is_ascii_digit())
}

// The figures of `make cited-rules`: of the trial, and of what the last `back` landed tasks would have been asked.
fn figures(root: &Path, back: usize) -> String {
    let answers = answers(root);
    let named = answers.iter().filter(|a| found(a)).count();
    let log = git_text(root, &["log", "--no-merges", "--format=%H %s", "-3000"]);
    let landed = log.lines().filter_map(|l| l.split_once(' '));
    let landed: Vec<(&str, &str)> = landed
        .filter(|(_, subject)| of_task(subject))
        .take(back)
        .collect();
    let asked = landed
        .iter()
        .map(|(sha, line)| (*line, of_commit(root, sha)));
    let asked: Vec<(&str, Vec<(String, String)>)> =
        asked.filter(|(_, rules)| !rules.is_empty()).collect();
    let rows: String = asked
        .iter()
        .map(|(line, rules)| {
            let id = line.split(':').next().unwrap_or_default();
            let names: Vec<&str> = rules.iter().map(|(name, _)| name.as_str()).collect();
            format!("\n  {id}: {} - {}", names.len(), names.join(", "))
        })
        .collect();
    let mean = |chars: usize, n: usize| chars / TOKEN / n.max(1);
    let told = asked.iter().map(|(_, r)| question(r).len()).sum();
    let said = answers.iter().map(|a| LINE.len() + a.len()).sum();
    let end = if over(&answers) {
        "\nthe trial is over and nothing is asked any more: take the question out"
    } else {
        ""
    };
    format!(
        "ANSWERED {} of the {TRIAL} tasks of the trial\nNAMED {named} of them a rule that no longer held\nTOKENS {} a task: the question {} each time it is printed, the answer {} ({TOKEN} characters each, a guess)\nASKABLE {} of the last {} landed commits of tasks, with the rules of each{rows}{end}\n",
        answers.len(),
        mean(told, asked.len()) + mean(said, answers.len()),
        mean(told, asked.len()),
        mean(said, answers.len()),
        asked.len(),
        landed.len(),
    )
}

// `karo-gate plan cited-rules [<how many landed commits of tasks>]`; None for other words.
pub(super) fn cli(words: &[String], root: &Path) -> Option<crate::Reply> {
    let (verb, rest) = words.split_first()?;
    let back = rest.first().map_or(Some(BACK), |n| n.parse().ok())?;
    (verb == "cited-rules").then(|| said(figures(root, back)))
}

#[cfg(test)]
mod tests;
