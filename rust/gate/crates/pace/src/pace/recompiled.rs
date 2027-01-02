// WHAT WAS COMPILED THAT NEED NOT HAVE BEEN, for `make ttt` (S3106): each crate a build compiled, held against every earlier make of it by
// its own text and those of every library under it. By its own text alone 41 crates of S2431 were called needless, most of them compiled
// since a library under them had changed.
//
// THE TEXT OF A LIBRARY UNDER A CRATE is the one its tree last made that library from, in any build: a tool a builder builds makes the
// libraries of the same build directory. A unit of tests tells no library's text: a change of tests alone makes no library again.
//
// A file from outside a crate that it compiles in is read as `make pace` reads it ([`Apart`]).
//
// WHAT IS NEEDLESS: a library its tree had made before from all the same, or another tree had, since one kept result could serve them all;
// and a program or tests that the tree still held so. A library under it that this tree told no text of leaves another tree's make unproven, but not one
// that only a feature turns on: a tool's build makes none of `karo_git_seam`, and 113 of 117 such makes were passed over for it (534 T09). No cache keeps those, so one whose text went to another and back had to be made.
//
// A COVERAGE COMPILE makes each crate of ours with other flags, in a build directory of its own, and its line says nothing of that in the
// crate's settings. So it is held against the coverage compiles alone, the texts under a crate too, and a build against none of them. No cache
// keeps what it makes (`shared.rs` of the `rustc` crate), so a library of it is needless as tests are: where its tree still held it (S3415).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_nothing_reads_wrong

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::path::Path;
use std::rc::Rc;

use super::before::{as_they_stood, sort, Apart, Outside};
use super::crates::Crates;
use super::finished::branch;
use super::lines::{read_compiles, Built, Line, Unit};

// Crates and the seconds they took.
pub type Took = (u64, f64);

// What a build compiled needlessly that its own tree had made, then what another had; and what it compiled again, its own text the same,
// since a library under it had changed.
pub type Kinds = [Took; 3];

// A build: the session that ran it, and when it began, as its line writes it.
pub type Build = (String, String);

// Each crate by its place in [`Texts`]: a name is looked up once, and not for each crate of each build that stands on it (S3668).
#[derive(Default)]
struct Places<'a>(HashMap<&'a str, usize>);

impl<'a> Places<'a> {
    fn of(&mut self, name: &'a str) -> usize {
        let next = self.0.len();
        *self.0.entry(name).or_insert(next)
    }
}

// Each library a tree has made, by its place: its text and its file from outside as one hash.
type Texts = Vec<Option<u64>>;

// Our crates under one, each by its place, and whether it stands there whatever the features.
type Under = Rc<[(usize, bool)]>;

fn under<'a>(tree: &'a Crates, (name, tests): (&str, bool), places: &mut Places<'a>) -> Under {
    let sure = tree.always_below(name, tests);
    let all = tree.below(name, tests).into_iter();
    let all = all.filter(|c| tree.ours(c));
    all.map(|c| (places.of(c), sure.contains(c))).collect()
}

// The texts of `below` by `has` as one hash, and whether each that stands there whatever the features is told. Each text is a hash already, so they are
// only put together in their order.
fn stood_on(below: &[(usize, bool)], has: &[Option<u64>]) -> (u64, bool) {
    let step = |(sum, whole): (u64, bool), (at, sure): &(usize, bool)| {
        let text = has.get(*at).copied().flatten();
        // any odd number does
        let sum = sum.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let sum = sum.wrapping_add(text.unwrap_or_default());
        (sum, whole && (text.is_some() || !sure))
    };
    below.iter().fold((0, true), step)
}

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

// The kind of [`Kinds`] that `now`, a make of `u` in the line `l`, is by the makes of it `before`; none where it had to be.
fn kind(u: &Unit, now: &Made<'_>, before: &[Made<'_>], l: &Line) -> Option<usize> {
    let kept = u.library() && !l.covers();
    let same = |m: &Made<'_>| m.own == now.own && m.under == now.under;
    let mut ours = before.iter().filter(|m| m.tree == now.tree);
    let still = ours.clone().next_back().is_some_and(same);
    if still || kept && ours.clone().any(same) {
        return Some(0);
    }
    let theirs = |m: &Made<'_>| m.tree != now.tree && m.to <= l.from && same(m);
    if kept && now.whole && before.iter().any(theirs) {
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
    // those of the coverage compiles stand apart, as their build directories do
    let mut texts: HashMap<(&str, bool), Texts> = HashMap::new();
    let mut aparts = [Apart::default(), Apart::default()];
    let mut made: HashMap<_, Vec<Made>> = HashMap::new();
    let mut places = Places::default();
    let mut names: HashMap<_, Under> = HashMap::new();
    let builds = lines.iter().filter(|l| l.makes() || l.covers());
    for l in builds {
        let work = (l.tree(), &l.task);
        let its = stood.get(&work).unwrap_or(tree);
        // the works with nothing of their own share one reading of the manifests
        let own = stood.contains_key(&work).then_some(work);
        let apart = &mut aparts[usize::from(l.covers())];
        apart.see(l, its);
        let place = (l.tree(), l.covers());
        // a line's crates stand in the order they were done, which need not be that of who stands on whom
        for (name, text) in l.texts() {
            let mut told = DefaultHasher::new();
            (text, apart.of(l.tree(), name, "lib")).hash(&mut told);
            let (at, has) = (places.of(name), texts.entry(place).or_default());
            has.resize(has.len().max(at + 1), None);
            has[at] = Some(told.finish());
        }
        let has = texts.entry(place).or_default();
        for u in l.every().filter(|u| its.ours(&u.name)) {
            let (name, _, profile, features, text): Built = u.built();
            let sort = sort(u);
            let of = (name, u.tests());
            let below = names.get(&(own, of)).map(Rc::clone);
            let below = below.unwrap_or_else(|| {
                let by_all = names.entry((None, of));
                let by_all = by_all.or_insert_with(|| under(tree, of, &mut places));
                // most crates of a work stand on what they do for everyone: only one over a crate that was given a dependency is asked again
                let mut given = its.given().map(|c| (c, places.of(c)));
                let moved = given.any(|(c, at)| c == name || by_all.iter().any(|b| b.0 == at));
                let below = if moved {
                    under(its, of, &mut places)
                } else {
                    Rc::clone(by_all)
                };
                names.insert((own, of), Rc::clone(&below));
                below
            });
            let (under, whole) = stood_on(&below, has);
            let now = Made {
                to: l.to,
                tree: l.tree(),
                task: &l.task,
                own: (text, apart.of(l.tree(), name, sort)),
                under,
                whole,
            };
            let what = (l.covers(), name, sort, profile, features);
            let before = made.entry(what).or_default();
            let compiled = u.compiled().zip(l.sid.as_ref());
            if let Some((secs, sid)) = compiled {
                if let Some(k) = kind(u, &now, before, l) {
                    let of = &mut out.entry((sid.clone(), l.began().to_owned())).or_default()[k];
                    *of = (of.0 + 1, of.1 + secs);
                }
            }
            before.push(now);
        }
    }
    out
}

// What each build that the logs of `common`, and those kept in the folder `own` where one is named, hold from `since` to `until` compiled again.
// A build that both hold is one build: read twice it would be its own needless second.
//
// # Errors
// Git's own words, where no manifest of a crate is read.
pub fn recompiled(
    common: &Path,
    own: Option<&Path>,
    span: (f64, f64),
) -> Result<HashMap<Build, Kinds>, String> {
    let tree = Crates::over(common, &branch(common), span)?;
    let mut lines = read_compiles(common, span);
    if let Some(own) = own {
        let kept = read_compiles(own, span);
        let of = |l: &Line| (l.sid.clone(), l.began().to_owned(), l.tree().to_owned());
        let has: HashSet<_> = kept.iter().map(of).collect();
        lines.retain(|l| !has.contains(&of(l)));
        lines.extend(kept);
        lines.sort_by(|a, b| a.from.total_cmp(&b.from));
    }
    Ok(counted(&lines, &tree))
}
