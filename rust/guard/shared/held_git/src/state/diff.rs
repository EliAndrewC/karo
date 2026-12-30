// Changes between two trees, and which paths a command names.

use super::*;

// One path's change between two trees: git's letter, the path it had and the path it has.
pub(crate) struct Change {
    pub how: char,
    pub old: String,
    pub path: String,
}

// Whether git reads `now` as `was` moved: half of the longer text's bytes or more stand in both, line by line.
fn alike(was: &str, now: &str) -> bool {
    let mut left: Vec<&str> = was.lines().collect();
    let kept: usize = now
        .lines()
        .filter_map(|l| Some(left.swap_remove(left.iter().position(|w| *w == l)?).len() + 1))
        .sum();
    !now.is_empty() && kept * 2 >= was.len().max(now.len())
}

// Each change from `a` to `b`; with `renames`, a file that left and one that came with the same text or much of it are one rename.
pub(crate) fn changes(a: &Tree, b: &Tree, renames: bool) -> Vec<Change> {
    // each with its text at hand, which is asked for once for every file that came
    let left = a.iter().filter(|(p, _)| !b.contains_key(*p));
    let mut gone: Vec<(&String, &String)> = left.collect();
    // PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
    // the files that left, by each line they hold: only one that shares a line can be alike, and a move of a whole directory would else
    // compare every file with every other
    let mut lines: HashMap<&str, HashSet<&String>> = HashMap::new();
    if renames {
        for (path, text) in &gone {
            for line in text.lines() {
                lines.entry(line).or_default().insert(path);
            }
        }
    }
    let found = |gone: &[(&String, &String)], text: &str| {
        let same = gone
            .iter()
            .position(|(_, was)| !text.is_empty() && *was == text);
        let near = || {
            let sharing = text.lines().filter_map(|l| lines.get(l)).flatten();
            let sharing: HashSet<&&String> = sharing.collect();
            gone.iter()
                .position(|(path, was)| sharing.contains(path) && alike(was, text))
        };
        same.or_else(near).filter(|_| renames)
    };
    let mut out = Vec::new();
    for (path, text) in b {
        let (how, old) = match a.get(path) {
            Some(was) if was == text => continue,
            Some(_) => ('M', path),
            None => match found(&gone, text) {
                Some(at) => ('R', gone.remove(at).0),
                None => ('A', path),
            },
        };
        out.push(Change {
            how,
            old: old.clone(),
            path: path.clone(),
        });
    }
    out.extend(gone.into_iter().map(|(p, _)| Change {
        how: 'D',
        old: p.clone(),
        path: p.clone(),
    }));
    out.sort_by(|x, y| x.path.cmp(&y.path));
    out
}

// Whether git takes `path` for the pattern `spec`: a `*` stands for anything, a `/` too, but after `:(glob)` for a run within one name.
fn globbed(spec: &str, path: &str) -> bool {
    if let Some(glob) = spec.strip_prefix(GLOB) {
        return matched(glob.as_bytes(), path.as_bytes());
    }
    let Some((head, rest)) = spec.split_once('*') else {
        return false;
    };
    let Some(mut left) = path.strip_prefix(head) else {
        return false;
    };
    let mut parts: Vec<&str> = rest.split('*').collect();
    let tail = parts.pop().unwrap();
    for part in parts {
        let Some(at) = left.find(part) else {
            return false;
        };
        left = &left[at + part.len()..];
    }
    left.ends_with(tail)
}

// Whether `path` is one of `specs`, lies under one, or is what a pattern among them names, and is under none they leave out; "" is the
// top, as is a list that only leaves out.
pub(crate) fn under(specs: &[String], path: &str) -> bool {
    let named = |s: &str| {
        let below = path.strip_prefix(s);
        s.is_empty()
            || below.is_some_and(|r| r.is_empty() || r.starts_with('/'))
            || globbed(s, path)
    };
    let mut out = specs.iter().filter_map(|s| s.strip_prefix(LEFT_OUT));
    let mut within = specs.iter().filter(|s| !s.starts_with(LEFT_OUT));
    let whole = !specs.is_empty() && specs.iter().all(|s| s.starts_with(LEFT_OUT));
    (whole || within.any(|s| named(s))) && !out.any(named)
}

// Whether git's index takes a file by the name `path`: it reads no `.` or `..` in one, and refuses it.
pub(crate) fn indexed(path: &str) -> bool {
    path.split('/')
        .all(|p| !matches!(p, "" | "." | ".." | ".git"))
}

// The files of `tree` under `specs`, all of them where none is named.
pub(crate) fn limited<'a>(tree: &'a Tree, specs: &[String]) -> Cow<'a, Tree> {
    if specs.is_empty() {
        return Cow::Borrowed(tree);
    }
    let held = tree.iter().filter(|(p, _)| under(specs, p));
    Cow::Owned(held.map(|(p, t)| (p.clone(), t.clone())).collect())
}

// The bytes of the file `at`, nothing where it cannot be read: opened, read and closed, where `std::fs::read` asks its size first and
// reads once more past its end. Some file or other is read by nearly every command, and most are shorter than what is asked for here: a
// longer first read was cleared at each call, half the cost of the look at a linked tree's `.git` (S2421).
pub(crate) fn bytes(at: &Path) -> Option<Vec<u8>> {
    let mut file = std::fs::File::open(at).ok()?;
    let mut all = vec![0; 512];
    let read = file.read(&mut all).ok()?;
    let whole = read < all.len();
    all.truncate(read);
    if !whole {
        file.read_to_end(&mut all).ok()?;
    }
    Some(all)
}
