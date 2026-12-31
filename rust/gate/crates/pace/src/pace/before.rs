// WHAT HAD BEEN COMPILED BEFORE: each crate that a build compiled, with its own text and those of the crates it stands on, at any depth. A
// library is compiled again when one below it has a new text, though its own is the old one, and no kept result could have served it: held by
// its own text alone, a task was charged for compiling that was due (S2120).
//
// The text of a crate below is the one its tree last made that library from, by the lines of every task that worked there, a tool's build
// among them ([`Line::texts`], S3112). Which crates stand below is told by the manifests as each task's tree had them ([`Crates::as_built`]).
//
// A FILE FROM OUTSIDE THE CRATE that it compiles in (`include_str!`) is in no text the logs tell, so a crate made again for one has a text of
// its own from then on in that tree ([`Apart`]), the same as no other's: it was due, and so is what stands on it (S3155).
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use super::crates::Crates;
use super::lines::{Line, Text, Unit};

// The file from outside a crate that it was last made again for in a tree, told by when.
pub(super) type Outside<'a> = Option<&'a str>;

// The crates below one, each with its text's hash.
type Below<'a> = Rc<BTreeMap<&'a str, (&'a str, Outside<'a>)>>;

// What a compiled crate was made from beside its own text: that file, and what stood below it.
type From<'a> = (Outside<'a>, Below<'a>);

// The kind of `u`: one word for every library, whose line says `lib` alone where cargo's own record of it was not found, as most of promotion's
// do.
pub(super) fn sort(u: &Unit) -> &str {
    if u.library() {
        "lib"
    } else {
        u.sort().1
    }
}

// Whether `u`, made in `l`, was made again for a file that is no part of its crate.
pub(super) fn outside(l: &Line, u: &Unit, tree: &Crates) -> bool {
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

// The crates made again for such a file, by tree, name and kind.
#[derive(Default)]
pub(super) struct Apart<'a>(HashMap<(&'a str, &'a str, &'a str), &'a str>);

impl<'a> Apart<'a> {
    // Takes in the crates that `l` made for one.
    pub(super) fn see(&mut self, l: &'a Line, tree: &Crates) {
        for u in l.every().filter(|u| outside(l, u, tree)) {
            self.0.insert((l.tree(), &u.name, sort(u)), l.began());
        }
    }

    pub(super) fn of(&self, tree: &'a str, name: &'a str, sort: &'a str) -> Outside<'a> {
        self.0.get(&(tree, name, sort)).copied()
    }
}

// One compile of a crate: when it was done, how, and what stood below it.
type Compile<'a> = (f64, &'a Unit, Below<'a>);

// Each crate as it was compiled, in any tree and by anyone.
pub struct Before<'a> {
    done: HashMap<(Text<'a>, Outside<'a>), Vec<Compile<'a>>>,
    // what stood below each compiled crate, by its own place in the lines read
    made: HashMap<*const Unit, From<'a>>,
}

// Whether nothing below is known to differ. A crate that one of the two trees made none of in the day read has no text here, and is taken as
// the same: it had stood there unchanged. Not so one made for a file from outside it, whose text is no other's.
fn same(a: &Below<'_>, b: &Below<'_>) -> bool {
    let agrees = |a: &Below<'_>, b: &Below<'_>| {
        let mut all = a.iter();
        all.all(|(c, text)| b.get(c).map_or(text.1.is_none(), |t| t == text))
    };
    agrees(a, b) && agrees(b, a)
}

// The crates as they stood in each task's tree, by the tree and the task: only those whose builds told of more than `tree` does.
pub(super) fn as_they_stood<'a>(
    lines: &'a [Line],
    tree: &Crates,
) -> HashMap<(&'a str, &'a Option<String>), Crates> {
    let mut works: HashMap<_, Vec<&Line>> = HashMap::new();
    for l in lines {
        works.entry((l.tree(), &l.task)).or_default().push(l);
    }
    let built = works
        .into_iter()
        .filter_map(|(work, of)| Some((work, tree.as_built(of.into_iter())?)));
    built.collect()
}

impl<'a> Before<'a> {
    // Of all that `lines`, the oldest first, compiled.
    #[must_use]
    pub fn of(lines: &'a [Line], tree: &Crates) -> Self {
        let mut done: HashMap<_, Vec<_>> = HashMap::new();
        let mut made = HashMap::new();
        let mut apart = Apart::default();
        let mut trees: HashMap<&str, BTreeMap<&str, (&str, Outside)>> = HashMap::new();
        let built = as_they_stood(lines, tree);
        let mut under = HashMap::new();
        for l in lines.iter().filter(|l| l.makes()) {
            let its = built.get(&(l.tree(), &l.task));
            apart.see(l, its.unwrap_or(tree));
            let stood = trees.entry(l.tree()).or_default();
            // a line's crates stand in the order they were done, which need not be that of who stands on whom
            let texts = l.texts();
            stood.extend(texts.map(|(c, text)| (c, (text, apart.of(l.tree(), c, "lib")))));
            if !l.is("build") {
                continue;
            }
            // those with nothing of their own share one reading of the manifests
            let work = its.map(|_| (l.tree(), &l.task));
            let tree = its.unwrap_or(tree);
            for (u, _) in l.compiled() {
                let (name, tests) = (u.name.as_str(), u.tests());
                let on = under.entry((work, name, tests));
                let on = on.or_insert_with(|| tree.below(name, tests));
                let has = on.iter().filter_map(|c| stood.get_key_value(*c));
                let has = has.map(|(c, text)| (*c, *text));
                let has: Below<'a> = Rc::new(has.collect());
                let file = apart.of(l.tree(), name, sort(u));
                made.insert(std::ptr::from_ref(u), (file, Rc::clone(&has)));
                let of = done.entry((u.text(), file)).or_default();
                of.push((l.to, u, has));
            }
        }
        Self { done, made }
    }

    // What the compiled crate `u` was made from beside its own text.
    pub(super) fn made(&self, u: &Unit) -> &From<'a> {
        &self.made[&std::ptr::from_ref(u)]
    }

    // The compiles done before the line `l` began that made what its crate `u` is, from the same text over the same texts, whatever their
    // profile and features.
    pub fn earlier<'s>(&'s self, l: &'s Line, u: &'s Unit) -> impl Iterator<Item = &'a Unit> + 's {
        let (file, now) = self.made(u);
        let done = self.done[&(u.text(), *file)].iter();
        let had = done.filter(move |(to, _, had)| *to < l.from && same(had, now));
        had.map(|(_, u, _)| *u)
    }
}
