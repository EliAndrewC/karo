// WHOSE A SLOW TEST IS: written by the change, changed by it, or neither. It is read from the test's own lines, its name's among them and
// their indentation left out, so a test moved to another module, file or crate is nobody's new one, and splitting a crate calls none of its old tests slow.
//
// A test copied, with the first left where it stood, is a new one: both are run from then on.
//
// NOT SEEN: a test that a macro writes, which has no lines of its own, and one made slower by a change outside its own lines.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_new_test_named

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::rustc::kept::readers::modules_in;
use crate::rustc::{fn_length, start, unwired};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::rustc) enum Whose {
    New,
    Changed,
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

// The functions of `text` that `names` holds, each with its lines.
fn own(text: &str, names: &BTreeSet<&str>) -> Vec<(String, String)> {
    // reading a file's functions costs far more than looking for a name in it
    if !names.iter().any(|n| text.contains(n)) {
        return Vec::new();
    }
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let all = fn_length::every(text).into_iter().map(|(f, _)| f);
    let written = |f: &fn_length::Fun| {
        let of = lines[f.span.0..=f.span.1].iter();
        of.filter(|l| !l.is_empty()).copied().collect::<Vec<_>>()
    };
    all.filter(|f| names.contains(f.name.as_str()))
        .map(|f| (written(&f).join("\n"), f.name))
        .map(|(lines, name)| (name, lines))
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
) -> Option<(String, String)> {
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
    near.iter().find_map(|(file, _)| {
        let (_, lines) = own(&text(file), &wanted).into_iter().next()?;
        Some((file.clone(), lines))
    })
}

// Whose each of the tests `slow` of the crate at `krate` is, none where it is not the change's.
pub(super) fn whose(root: &Path, krate: &str, slow: &[&str]) -> Vec<Option<Whose>> {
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
        let (file, lines) = found(&sources, name, &text)?;
        let same = |all: &[(&String, (String, String))]| {
            all.iter().filter(|(_, (_, l))| *l == lines).count()
        };
        let stood = |(f, (_, l)): &(&String, (String, String))| **f == file && *l == lines;
        if !sides.contains_key(&file) || was.iter().any(stood) || same(&was) >= same(&now) {
            return None;
        }
        // a function of its name that the crate had and has no more is what it was before
        let gone = was.iter().any(|(f, (n, l))| {
            let kept = now.iter().any(|(_, (_, m))| m == l);
            n == last(name) && f.starts_with(&format!("{krate}/")) && !kept
        });
        Some(if gone { Whose::Changed } else { Whose::New })
    };
    slow.iter().map(one).collect()
}
