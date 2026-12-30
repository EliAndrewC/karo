// WHAT WAS COMPILED THAT NEED NOT HAVE BEEN, for `make ttt` (S3106): each crate a build compiled, held against every earlier make of it by
// its own text and those of every library under it. By its own text alone 41 crates of S2431 were called needless, most of them compiled
// since a library under them had changed.
//
// THE TEXT OF A LIBRARY UNDER A CRATE is the one its tree last made that library from, in any build: a tool a builder builds makes the
// libraries of the same build directory. A unit of tests tells no library's text: a change of tests alone makes no library again.
//
// A FILE FROM OUTSIDE THE CRATE that it compiles in (`include_str!`) is in no text the logs tell, so a crate made again for one has a text of
// its own from then on in that tree, the same as no other's.
//
// WHAT IS NEEDLESS: a library its tree had made before from all the same, or another tree had, since one kept result could serve them all;
// and a program or tests that the tree still held so. No cache keeps those, so one whose text went to another and back had to be made.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::Path;

use super::before::as_they_stood;
use super::crates::Crates;
use super::finished::branch;
use super::lines::{read, Built, Line, Unit};

// Crates and the seconds they took.
pub type Took = (u64, f64);

// What a build compiled needlessly that its own tree had made, then what another had; and what it compiled again, its own text the same,
// since a library under it had changed.
pub type Kinds = [Took; 3];

// A build: the session that ran it, and when it began, as its line writes it.
pub type Build = (String, String);

// The file from outside a crate that it was last made again for in a tree, told by when.
type Outside<'a> = Option<&'a str>;

// Each library a tree has made, with its text.
type Texts<'a> = HashMap<&'a str, (&'a str, Outside<'a>)>;

// One make of a crate, compiled or served.
struct Made<'a> {
    to: f64,
    tree: &'a str,
    task: &'a Option<String>,
    // its own text; and of the libraries under it, one hash of all their texts (92,000 makes stand in two days and a half) and whether each
    // is told
    own: (Option<&'a str>, Outside<'a>),
    under: u64,
    whole: bool,
}

// The kind of `u`: one word for every library, whose line says `lib` alone where cargo's own record of it was not found, as most of promotion's
// do.
fn sort(u: &Unit) -> &str {
    if u.library() {
        "lib"
    } else {
        u.sort().1
    }
}

// Whether `u`, made in `l`, was made again for a file that is no part of its crate.
fn outside(l: &Line, u: &Unit, tree: &Crates) -> bool {
    let why = u.why.as_deref().and_then(|w| w.strip_prefix("file "));
    let Some(path) = why.and_then(|p| p.strip_prefix(l.tree())?.strip_prefix('/')) else {
        return false;
    };
    let mut steps = Vec::new();
    for step in path.split('/') {
        if step == ".." {
            steps.pop();
        } else {
            steps.push(step);
        }
    }
    !tree.changed(&[steps.join("/")]).contains(&u.name)
}

// The kind of [`Kinds`] that `now`, a make of `u`, is by the makes of it `before`; none where it had to be.
fn kind(u: &Unit, now: &Made<'_>, before: &[Made<'_>], from: f64) -> Option<usize> {
    let same = |m: &Made<'_>| m.own == now.own && m.under == now.under;
    let mut ours = before.iter().filter(|m| m.tree == now.tree);
    let still = ours.clone().next_back().is_some_and(same);
    if still || u.library() && ours.clone().any(same) {
        return Some(0);
    }
    let theirs = |m: &Made<'_>| m.tree != now.tree && m.to <= from && same(m);
    if u.library() && now.whole && before.iter().any(theirs) {
        return Some(1);
    }
    let under = |m: &Made<'_>| m.task == now.task && m.own == now.own && m.under != now.under;
    ours.any(under).then_some(2)
}

// What each build of `lines`, the oldest first, compiled again.
#[must_use]
pub fn counted(lines: &[Line], tree: &Crates) -> HashMap<Build, Kinds> {
    let stood = as_they_stood(lines, tree);
    let mut out: HashMap<Build, Kinds> = HashMap::new();
    let mut texts: HashMap<&str, Texts> = HashMap::new();
    let mut apart: HashMap<(&str, &str, &str), &str> = HashMap::new();
    let mut made: HashMap<_, Vec<Made>> = HashMap::new();
    let mut names = HashMap::new();
    let builds = lines.iter().filter(|l| l.is("build") || l.is("tool-build"));
    for l in builds {
        let work = (l.tree(), &l.task);
        let its = stood.get(&work).unwrap_or(tree);
        // a line's crates stand in the order they were done, which need not be that of who stands on whom
        for u in l.every() {
            let place = (l.tree(), u.name.as_str(), sort(u));
            if outside(l, u, its) {
                apart.insert(place, l.began());
            }
            if let Some(text) = u.content().filter(|_| u.library()) {
                let told = (text, apart.get(&place).copied());
                texts.entry(l.tree()).or_default().insert(&u.name, told);
            }
        }
        let has = texts.entry(l.tree()).or_default();
        for u in l.every().filter(|u| its.ours(&u.name)) {
            let (name, _, profile, features, text): Built = u.built();
            let sort = sort(u);
            let below = names.entry((work, name, u.tests()));
            let below = below.or_insert_with(|| {
                let all = its.below(name, u.tests()).into_iter();
                all.filter(|c| its.ours(c)).collect::<Vec<_>>()
            });
            let (mut under, mut whole) = (DefaultHasher::new(), true);
            for c in &*below {
                let text = has.get(c);
                whole &= text.is_some();
                text.hash(&mut under);
            }
            let now = Made {
                to: l.to,
                tree: l.tree(),
                task: &l.task,
                own: (text, apart.get(&(l.tree(), name, sort)).copied()),
                under: under.finish(),
                whole,
            };
            let before = made.entry((name, sort, profile, features)).or_default();
            let compiled = u.compiled().zip(l.sid.as_ref());
            if let Some((secs, sid)) = compiled {
                if let Some(k) = kind(u, &now, before, l.from) {
                    let of = &mut out.entry((sid.clone(), l.began().to_owned())).or_default()[k];
                    *of = (of.0 + 1, of.1 + secs);
                }
            }
            before.push(now);
        }
    }
    out
}

// What each build that the logs of `common` hold from `since` to `until` compiled again.
//
// # Errors
// Git's own words, where no manifest of a crate is read.
pub fn recompiled(common: &Path, span: (f64, f64)) -> Result<HashMap<Build, Kinds>, String> {
    let tree = Crates::at(common, &branch(common))?;
    Ok(counted(&read(common, span), &tree))
}
