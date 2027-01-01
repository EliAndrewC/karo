// WHOSE A SLOW TEST IS: written by the change, changed by it, or neither. It is read from the test's own lines, its name's among them and
// their indentation left out, so a test moved to another module, file or crate is nobody's new one, and splitting a crate calls none of its old tests slow.
//
// A test copied, with the first left where it stood, is a new one: both are run from then on.
//
// NOT SEEN: a test that a macro writes, which has no lines of its own, and one made slower by a change outside its own lines.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::rustc::kept::readers::modules_in;
use crate::rustc::{fn_length, start, unwired};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::rustc) enum Whose {
    New,
    Changed,
}

// A slow test that is the change's: whether it wrote or altered it, and the lines of comments and attributes directly above it, in the file's order.
pub(super) struct Ours {
    pub(super) whose: Whose,
    pub(super) above: Vec<String>,
}

// A function: its name, its lines, and those directly above it.
struct Own {
    name: String,
    lines: String,
    above: Vec<String>,
}

// A changed file's text before the change and after.
pub(super) type Sides = BTreeMap<String, [String; 2]>;

// The two texts of each file that `diff` names, a diff that shows every line of them.
pub(super) fn sides(diff: &str) -> Sides {
    let mut all = Sides::new();
    let (mut path, mut inside) = (String::new(), false);
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            inside = false;
        } else if line.starts_with("@@ ") {
            inside = true;
        } else if !inside {
            // the side that a new or a deleted file lacks is `/dev/null`
            let at = line.strip_prefix("--- a/");
            if let Some(at) = at.or_else(|| line.strip_prefix("+++ b/")) {
                at.clone_into(&mut path);
            }
        } else if let Some(sign) = line.chars().next() {
            let texts = all.entry(path.clone()).or_default();
            for (text, other) in texts.iter_mut().zip(['+', '-']) {
                if sign != other && sign != '\\' {
                    text.push_str(&line[1..]);
                    text.push('\n');
                }
            }
        }
    }
    all
}

// The Rust files that the tree's change alters, an untracked one among them.
fn changed(root: &Path) -> Sides {
    let of = karo_base::untracked::since(root, &start::base_of(root));
    let mut args = vec!["diff", "--no-renames", "--no-color", "-U1000000"];
    args.extend(of.iter().map(String::as_str));
    args.extend(["--", "*.rs"]);
    let mut all = sides(&crate::plan::git_line(root, &args));
    for file in karo_base::untracked::under(root, &["*.rs"]) {
        let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
        all.insert(file, [String::new(), text]);
    }
    all
}

// A function's lines, its name's among them, their indentation left out.
fn written(lines: &[&str], f: &fn_length::Fun) -> String {
    let of = lines[f.span.0..=f.span.1].iter();
    of.filter(|l| !l.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}

// The lines of each test of `text`.
fn tests(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let all = fn_length::every(text).into_iter().map(|(f, _)| f);
    all.filter(|f| f.above.iter().any(|i| lines[*i] == "#[test]"))
        .map(|f| written(&lines, &f))
        .collect()
}

// Whether the tree's change writes or alters a unit test of the crate at `krate`: one whose lines the changed files now hold more often than they did.
pub(super) fn wrote_tests(root: &Path, krate: &str) -> bool {
    let src = format!("{krate}/src/");
    let sides = changed(root);
    let of = |side: usize, under: &str| {
        let files = sides.iter().filter(|(file, _)| file.starts_with(under));
        files
            .flat_map(|(_, texts)| tests(&texts[side]))
            .collect::<Vec<_>>()
    };
    let (was, now) = (of(0, ""), of(1, ""));
    let times = |all: &[String], one: &str| all.iter().filter(|t| *t == one).count();
    of(1, &src).iter().any(|t| times(&now, t) > times(&was, t))
}

// The functions of `text` that `names` holds.
fn own(text: &str, names: &BTreeSet<&str>) -> Vec<Own> {
    // reading a file's functions costs far more than looking for a name in it
    if !names.iter().any(|n| text.contains(n)) {
        return Vec::new();
    }
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let all = fn_length::every(text).into_iter().map(|(f, _)| f);
    all.filter(|f| names.contains(f.name.as_str()))
        .map(|f| Own {
            lines: written(&lines, &f),
            above: f.above.iter().rev().map(|i| lines[*i].to_owned()).collect(),
            name: f.name,
        })
        .collect()
}

// The last part of a test's name: its function's.
fn last(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

// The file of the crate that holds the test `name`, by the modules of its `sources`, and the test's function there.
fn found(
    sources: &[(String, String)],
    name: &str,
    text: &dyn Fn(&str) -> String,
) -> Option<(String, Own)> {
    let of = |module: &str| {
        name.strip_prefix(module)
            .is_some_and(|r| r.starts_with("::"))
    };
    let mut near: Vec<&(String, String)> = sources
        .iter()
        .filter(|(_, module)| module.is_empty() || of(module))
        .collect();
    near.sort_by_key(|(_, module)| std::cmp::Reverse(module.len()));
    let wanted = BTreeSet::from([last(name)]);
    near.iter()
        .find_map(|(file, _)| Some((file.clone(), own(&text(file), &wanted).into_iter().next()?)))
}

// Whose each of the tests `slow` of the crate at `krate` is, none where it is not the change's.
pub(super) fn whose(root: &Path, krate: &str, slow: &[&str]) -> Vec<Option<Ours>> {
    let sides = changed(root);
    let names: BTreeSet<&str> = slow.iter().map(|n| last(n)).collect();
    let mut was = Vec::new();
    let mut now = Vec::new();
    for (file, [before, after]) in &sides {
        was.extend(own(before, &names).into_iter().map(|f| (file, f)));
        now.extend(own(after, &names).into_iter().map(|f| (file, f)));
    }
    let dir = unwired::plain(&root.join(krate));
    let top = unwired::plain(root);
    let relative = |p: &Path| {
        let p = unwired::plain(p);
        p.strip_prefix(&top).unwrap_or(&p).display().to_string()
    };
    let modules = modules_in(&dir.join("src")).into_iter();
    let mut sources: Vec<(String, String)> = modules.map(|(f, m)| (relative(&f), m)).collect();
    // a program under `tests/` is a crate of its own, its modules named from its root
    let own_dir = |d: &str| format!("{krate}/{d}/");
    let beside = sides.keys().filter(|f| f.starts_with(&own_dir("tests")));
    sources.extend(beside.map(|f| (f.clone(), String::new())));
    let text = |file: &str| std::fs::read_to_string(top.join(file)).unwrap_or_default();
    let one = |name: &&str| {
        let (file, Own { lines, above, .. }) = found(&sources, name, &text)?;
        let same = |all: &[(&String, Own)]| all.iter().filter(|(_, o)| o.lines == lines).count();
        let stood = |(f, o): &(&String, Own)| **f == file && o.lines == lines;
        if !sides.contains_key(&file) || was.iter().any(stood) || same(&was) >= same(&now) {
            return None;
        }
        // a function of its name that the crate had and has no more is what it was before
        let gone = was.iter().any(|(f, o)| {
            let kept = now.iter().any(|(_, n)| n.lines == o.lines);
            o.name == last(name) && f.starts_with(&format!("{krate}/")) && !kept
        });
        let whose = if gone { Whose::Changed } else { Whose::New };
        Some(Ours { whose, above })
    };
    slow.iter().map(one).collect()
}
