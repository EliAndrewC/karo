// A SMALL CHANGE THAT MAKES A GUARD, or gives one a refusal it did not have, answers questions 4 and 6 of
// `docs/process/question-lists/hooks.md` in one line of its section, `**Guard.** (4) ... (6) ...`. No plan review reads such a change, so
// nobody else would ask. The tree's diff says whether it is one; a small change to a guard that adds no refusal is asked nothing here.
//
// WHAT IS READ. A guard made: a new file standing directly in a `guards/` directory, where the change takes none out of one (a rename). A
// refusal given: a rule name of a `"blocked"` entry of the guard log that no changed guard file held before. About a third of the entries
// take their rule from a variable, and its name then stands elsewhere in the guard: in a guard with such an entry every new name of two
// words or more joined by hyphens counts, but one that another entry (`"escaped"`, `"passed"`) is given itself and one in a list of strings.
// Not seen: a new name of one word handed over so, and a refusal widened under the name it had. Seen where there is none: a new hyphened word
// of such a guard that is no rule's. A replay over 208 small changes to guards (2027-01-02, S2250) is in the decision's history.
//
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.new_guard_asked_two

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::checks::git_text;

use super::super::sections::re;
use super::{code_lines, is_test, tracked};

// A file of a guard, its directory and the guard's name.
static GUARD: LazyLock<Regex> = LazyLock::new(|| re(r"^(.*/guards)/([^/]+?)(\.rs$|/)"));
// Where an entry of the guard log names its event.
static ENTRY: LazyLock<Regex> =
    LazyLock::new(|| re(r#""(blocked|escaped|passed|rewrote|reminded|permitted)",\s*"#));
// A rule given as a literal, `.to_owned()` or the like after it.
static NAMED: LazyLock<Regex> = LazyLock::new(|| re(r#"^"([^"\s]+)"(?:\.\w+\(\))?$"#));
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r#""([A-Za-z_]+(?:-[A-Za-z_]+)*)""#));

// A list of strings and names alone: a command's words or the targets a guard knows, and no rule's name.
static LIST: LazyLock<Regex> =
    LazyLock::new(|| re(r#"\[\s*(?:"[^"\n]*"|&?\w+)(?:\s*,\s*(?:"[^"\n]*"|&?\w+))*\s*,?\s*\]"#));

// The quoted names in `text`.
fn words(text: &str) -> BTreeSet<String> {
    let found = WORD.captures_iter(text).flatten();
    found.map(|m| m[1].to_owned()).collect()
}

// The code of `text`, the file `path`, its tests and comments left out.
fn code(path: &str, text: &str) -> String {
    let kept = code_lines(path, text);
    let lines = (1..).zip(text.lines()).filter(|(n, _)| kept.contains(n));
    lines.map(|(_, l)| l.trim().to_owned() + "\n").collect()
}

// The arguments of a call after the one that ends at the head of `rest`, up to its closing bracket.
fn arguments(rest: &str) -> Vec<String> {
    let (mut depth, mut quoted, mut escaped) = (0_usize, false, false);
    let mut out = vec![String::new()];
    for c in rest.chars() {
        match c {
            _ if quoted => {
                quoted = escaped || c != '"';
                escaped = !escaped && c == '\\';
            }
            '"' => quoted = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => break,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(String::new());
                continue;
            }
            _ => {}
        }
        out.last_mut().into_iter().for_each(|last| last.push(c));
    }
    out.retain(|a| !a.trim().is_empty());
    out
}

// What `code` gives the guard log: the rules its `"blocked"` entries name outright, those its other entries do, and whether a `"blocked"`
// one takes its rule from elsewhere. An entry is `"<event>", <detail>, <rule>, ..`, or `"<event>", <rule>`.
#[derive(Default)]
struct Entries {
    blocked: BTreeSet<String>,
    others: BTreeSet<String>,
    handed: bool,
}

fn entries(code: &str) -> Entries {
    let mut out = Entries::default();
    for m in ENTRY.captures_iter(code).flatten() {
        let given = arguments(&code[m.get(0).map_or(0, |all| all.end())..]);
        let Some(rule) = given.get(1).or(given.first()).map(|r| r.trim()) else {
            continue;
        };
        let name = NAMED.captures(rule).ok().flatten();
        let blocked = &m[1] == "blocked";
        out.handed |= blocked && name.is_none();
        let to = if blocked {
            &mut out.blocked
        } else {
            &mut out.others
        };
        to.extend(name.map(|n| n[1].to_owned()));
    }
    out
}

// Does the guard `name` of the directory `dir` hold an entry whose rule is handed to it?
fn handed(root: &Path, dir: &str, name: &str) -> bool {
    let (file, folder) = (format!("{dir}/{name}.rs"), format!("{dir}/{name}/"));
    let words = [
        "ls-files",
        "-co",
        "--exclude-standard",
        "--",
        &file,
        &folder,
    ];
    let files = git_text(root, &words);
    files
        .lines()
        .any(|f| entries(&code(f, &read(root, f))).handed)
}

fn read(root: &Path, path: &str) -> String {
    let bytes = std::fs::read(root.join(path)).unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

// A changed file: its path, its text at HEAD and its text now, each "" where there is none.
type Changed = (String, String, String);

// What the work of the tree `root` makes of a guard, as a refusal says it: the guards it makes, and the rules it gives one. None where it
// adds no refusal.
pub(in crate::plan) fn made(root: &Path) -> Option<String> {
    let mut changed = tracked(root);
    changed.extend(karo_base::untracked::under(root, &[]));
    let changed: BTreeSet<String> = changed.into_iter().collect();
    let guards = changed.into_iter().filter(|p| of_guard(p).is_some());
    let texts = guards.map(|path| {
        let was = git_text(root, &["show", &format!("HEAD:{path}")]);
        let is = read(root, &path);
        (path, was, is)
    });
    told(&texts.collect::<Vec<_>>(), &|dir, name| {
        handed(root, dir, name)
    })
}

// The directory and the name of the guard whose file `path` is, and whether it is the guard's own file; None for a test and any other file.
fn of_guard(path: &str) -> Option<(String, String, bool)> {
    let at = GUARD.captures(path).ok().flatten()?;
    (!is_test(path)).then(|| (at[1].to_owned(), at[2].to_owned(), &at[3] == ".rs"))
}

// [`made`] of the files `changed`, `handed` saying of a guard, by its directory and name, whether an entry of it is handed its rule.
fn told(changed: &[Changed], handed: &dyn Fn(&str, &str) -> bool) -> Option<String> {
    let (mut held, mut rules) = (BTreeSet::new(), BTreeSet::new());
    let (mut new, mut gone) = (Vec::new(), false);
    for (path, was, is) in changed {
        let Some((dir, name, own)) = of_guard(path) else {
            continue;
        };
        held.extend(words(&code(path, was)));
        gone |= own && is.is_empty();
        if own && was.is_empty() {
            new.push(format!("makes the guard `{path}`"));
        }
        let now = code(path, is);
        let given = entries(&now);
        if handed(&dir, &name) {
            let loose = words(&LIST.replace_all(&now, "[]")).into_iter();
            rules.extend(loose.filter(|w| w.contains('-') && !given.others.contains(w)));
        }
        rules.extend(given.blocked);
    }
    if gone {
        new.clear();
    }
    let rules = rules.difference(&held).map(|r| format!("`{r}`"));
    let rules: Vec<String> = rules.collect();
    if !rules.is_empty() {
        new.push(format!("gives a guard the refusal {}", rules.join(", ")));
    }
    (!new.is_empty()).then(|| new.join(" and "))
}

#[cfg(test)]
mod tests;
