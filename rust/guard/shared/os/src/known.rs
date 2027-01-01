// WHAT A GIT NEED NOT BE STARTED FOR. A hand-in, a filing and a promotion start git hundreds of times each, about 4 ms of processor time a
// start, and many of the questions are answered by a file git itself would only read, or were answered already (S3400, S3425). So each git
// that [`crate::spawn`] or [`crate::tool`] is asked for is first held against two lists here, whoever asks:
//
// - A REF'S COMMIT, and where a linked work tree's repository lies, `git rev-parse` of a name alone: read from git's own files at every ask,
//   nothing kept, so it is as fresh as git's answer ([`told`]).
// - WHAT COMMITS HOLD, a question of whole ids alone: its answer cannot change, so the first one is kept ([`question`]). One that names a
//   ref is kept as of the commit the ref stands at, which is read at every ask, and only where it stood there still once git had answered.
//
// Whatever is not plainly one of these, or not plainly settled by the files, is left to git and its words: another option, a name that could
// be read two ways, a repository told by the environment, refs kept in another form.
// PROCESS: TESTS_DECIDE_ON_VALUES.cheaper_form_sought

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::ErrorKind;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};

use karo_text::layout;

// What in the environment tells git of another repository than the directory's own, or of refs under another name.
const TOLD: [&str; 8] = [
    "GIT_DIR",
    "GIT_COMMON_DIR",
    "GIT_WORK_TREE",
    "GIT_NAMESPACE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_REF_STORAGE",
    "GIT_CEILING_DIRECTORIES",
    "GIT_DISCOVERY_ACROSS_FILESYSTEM",
];

// `cmd` as `git -C <dir> <args>`: the directory it asks of and its words from the subcommand on. None where it is no git, sets anything
// else before its subcommand, or its environment tells it of a repository.
fn asked(cmd: &Command) -> Option<(PathBuf, Vec<&str>)> {
    if cmd.get_program() != "git" {
        return None;
    }
    let mut words = cmd
        .get_args()
        .map(|a| a.to_str())
        .collect::<Option<Vec<_>>>()?;
    let mut dir = cmd.get_current_dir().unwrap_or(Path::new(".")).to_owned();
    if words.first() == Some(&"-C") && words.len() > 2 {
        dir.push(words[1]);
        words.drain(..2);
    }
    Some((dir, words))
}

// Whether `cmd`'s environment, its own or this process's, holds one of [`TOLD`].
fn told_elsewhere(cmd: &Command) -> bool {
    let set = |name: &&str| {
        let own = cmd.get_envs().find(|(k, _)| k == name).map(|(_, v)| v);
        own.map_or_else(|| std::env::var_os(name).is_some(), |v| v.is_some())
    };
    TOLD.iter().any(|name| set(&name))
}

fn said(code: i32, out: String) -> Output {
    Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: out.into_bytes(),
        stderr: Vec::new(),
    }
}

// What git would print for `cmd`, where it asks for a ref's commit or a linked tree's places and the files settle it.
pub(crate) fn told(cmd: &Command) -> Option<Output> {
    let (dir, words) = asked(cmd)?;
    let ("rev-parse", words) = (*words.first()?, &words[1..]) else {
        return None;
    };
    if told_elsewhere(cmd) {
        return None;
    }
    let (options, names): (Vec<&str>, Vec<&str>) = words.iter().partition(|w| w.starts_with('-'));
    let [name] = names[..] else {
        return names.is_empty().then(|| places(&dir, &options)).flatten();
    };
    let one = |o: &&str| matches!(*o, "--verify" | "-q" | "--quiet");
    if !options.iter().all(one) {
        return None;
    }
    match Refs::of(&dir)?.id(name)? {
        Some(id) => Some(said(0, format!("{id}\n"))),
        // git says nothing of a ref that is not there where it is asked to verify one quietly
        None => {
            (options.len() > 1 && options.contains(&"--verify")).then(|| said(1, String::new()))
        }
    }
}

// Where git finds the repository of `dir`: the nearest folder, itself or above, that holds a `.git`, or is a git directory. Said with which.
fn found(dir: &Path) -> Option<(PathBuf, bool)> {
    let dir = dir.canonicalize().ok()?;
    let held = |at: &Path, name: &str| at.join(name).exists();
    dir.ancestors().find_map(|at| {
        let tree = held(at, ".git");
        let bare = || held(at, "HEAD") && held(at, "objects") && held(at, "refs");
        (tree || bare()).then(|| (at.to_owned(), tree))
    })
}

// The places `options` ask for, a line each, of `dir` at or below the top of a linked work tree.
fn places(dir: &Path, options: &[&str]) -> Option<Output> {
    let mut lines = String::new();
    let (top, _) = found(dir).filter(|(_, tree)| *tree)?;
    let (common, top) = layout::settled_places(&top)?;
    for option in options {
        let place = match *option {
            // what git prints of a linked tree is absolute without it too
            "--path-format=absolute" => continue,
            "--git-common-dir" => common.clone(),
            "--show-toplevel" => top.clone(),
            "--absolute-git-dir" | "--git-dir" => layout::settled_git_dir(&top)?,
            _ => return None,
        };
        lines.push_str(place.to_str()?);
        lines.push('\n');
    }
    (!lines.is_empty()).then(|| said(0, lines))
}

// How many names a ref may pass through, `HEAD` to its branch the usual one, as git bounds it.
// PROCESS: NONE
const DEPTH: usize = 5;

// The refs of a repository kept as files: a work tree's own git directory, and the one its repository's trees share.
struct Refs {
    own: PathBuf,
    common: PathBuf,
}

// What one file of refs says of a name.
enum Held {
    Id(String),
    Named(String),
    Missing,
}

impl Refs {
    // The refs `dir` reads, a work tree's or a repository's git directory itself.
    fn of(dir: &Path) -> Option<Self> {
        let (at, tree) = found(dir)?;
        let own = if tree {
            layout::settled_git_dir(&at)?
        } else {
            at
        };
        let common = match std::fs::read_to_string(own.join("commondir")) {
            Ok(named) => own.join(named.trim()),
            Err(e) if e.kind() == ErrorKind::NotFound => own.clone(),
            Err(_) => return None,
        };
        // refs kept in another form leave a file here
        common
            .join("refs/heads")
            .is_dir()
            .then_some(Self { own, common })
    }

    // The commit `name` stands at, none inside where it is a whole ref that is not there. None for a name git reads by more than the files.
    fn id(&self, name: &str) -> Option<Option<String>> {
        let (name, commit) = match name.strip_suffix("^{commit}") {
            Some(name) => (name, true),
            None => (name, false),
        };
        let plain = |b: u8| b.is_ascii_alphanumeric() || b"/._-".contains(&b);
        if !name.bytes().all(plain) || name.contains("..") || name.split('/').any(str::is_empty) {
            return None;
        }
        // an id, whole or short, is an object's: whether that stands is git's to say
        if name.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        if name == "HEAD" {
            return self.stands(name).ok()?.map(Some);
        }
        // what these name is a commit always; another ref may name a tag or a tree
        let branch = |r: &str| r.starts_with("refs/heads/") || r.starts_with("refs/remotes/");
        if name.starts_with("refs/") {
            let id = self.stands(name).ok()?;
            return (!commit || id.is_none() || branch(name)).then_some(id);
        }
        // a short name is git's first of these, with a warning where a second stands
        let mut found = None;
        for under in ["", "refs/", "refs/tags/", "refs/heads/", "refs/remotes/"] {
            let whole = format!("{under}{name}");
            if let Some(id) = self.stands(&whole).ok()? {
                if found.is_some() || !branch(&whole) {
                    return None;
                }
                found = Some(id);
            }
        }
        found.map(Some)
    }

    // The id the whole ref `name` stands at, through the names it passes; an error for what the files do not settle.
    fn stands(&self, name: &str) -> Result<Option<String>, ()> {
        let mut name = name.to_owned();
        for passed in 0..DEPTH {
            match self.held(&name)? {
                Held::Id(id) => return Ok(Some(id)),
                Held::Named(next) => name = next,
                // a name that names nothing is a branch not yet born, which git has words for
                Held::Missing if passed > 0 => return Err(()),
                Held::Missing => return Ok(None),
            }
        }
        Err(())
    }

    // `name`'s own file, then its line of the packed refs: git writes that line before it takes the file away, so a ref being packed is met
    // in one of the two.
    fn held(&self, name: &str) -> Result<Held, ()> {
        let own = !name.starts_with("refs/")
            || ["refs/worktree/", "refs/bisect/", "refs/rewritten/"]
                .iter()
                .any(|p| name.starts_with(p));
        let dir = if own { &self.own } else { &self.common };
        match std::fs::read_to_string(dir.join(name)) {
            Ok(text) => {
                let text = text.trim_end();
                return match text.strip_prefix("ref:") {
                    Some(next) => Ok(Held::Named(next.trim().to_owned())),
                    None if whole_id(text) => Ok(Held::Id(text.to_owned())),
                    None => Err(()),
                };
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            // the folder of longer names, with no ref of this one beside them but in the packed refs
            Err(e) if e.kind() == ErrorKind::IsADirectory => {}
            Err(_) => return Err(()),
        }
        let packed = match std::fs::read_to_string(self.common.join("packed-refs")) {
            Ok(packed) => packed,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(_) => return Err(()),
        };
        let line = packed.lines().filter_map(|l| l.split_once(' '));
        let mut id = line.filter(|(id, at)| *at == name && whole_id(id));
        Ok(id
            .next()
            .map_or(Held::Missing, |(id, _)| Held::Id(id.to_owned())))
    }
}

// Whether `text` is an object's whole id, as git writes it.
fn whole_id(text: &str) -> bool {
    let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
    matches!(text.len(), 40 | 64) && text.bytes().all(hex)
}

// A kept answer's question: the directory asked of and git's words.
pub(crate) type Question = (PathBuf, Vec<String>);

// The longest answer kept, in bytes, its question counted in: one of many objects names each.
// PROCESS: GUESS
const LONGEST: usize = 64 * 1024;
// How many answers a thread keeps: past it all are let go, since a long-lived process (the lane's) would else hold a listing of every commit it
// ever met.
// PROCESS: GUESS
const MOST: usize = 256;

thread_local! {
    // PROCESS: NONE - an answer that cannot change
    static KEPT: RefCell<HashMap<Question, Output>> = RefCell::default();
}

// `word` with each whole ref in it, or `HEAD`, as the id it stands at: alone, before what is asked of it (`:<path>`, `^{tree}`), or at either
// end of `<from>..<to>`. Any other word as it is.
fn pinned(refs: &mut Option<Option<Refs>>, dir: &Path, word: &str) -> String {
    let mut one = |w: &str| {
        let (name, of) = w.split_at(w.find([':', '^']).unwrap_or(w.len()));
        let named = name == "HEAD" || name.starts_with("refs/");
        let refs = named.then(|| refs.get_or_insert_with(|| Refs::of(dir)).as_ref());
        let id = refs.flatten().and_then(|r| r.id(name)).flatten();
        id.map_or_else(|| w.to_owned(), |id| format!("{id}{of}"))
    };
    match word.split_once("..") {
        // past a `:` the dots are a path's
        Some((from, to)) if !from.contains(':') => format!("{}..{}", one(from), one(to)),
        _ => one(word),
    }
}

// `cmd` as a question of what commits hold, none where its answer could change: every name in it is a whole id (`<id>:<path>`,
// `<id>^{tree}`, `<id>..<id>`) or a ref put as one ([`pinned`]), and it reads neither the index nor the work tree.
pub(crate) fn question(cmd: &Command) -> Option<Question> {
    const ASKED: [&str; 7] = [
        "ls-tree",
        "merge-base",
        "diff",
        "diff-tree",
        "rev-list",
        "show",
        "rev-parse",
    ];
    let (dir, words) = asked(cmd)?;
    if !ASKED.contains(words.first()?) || told_elsewhere(cmd) {
        return None;
    }
    let mut refs = None;
    let ends = words.iter().position(|w| *w == "--").unwrap_or(words.len());
    let words: Vec<String> = words
        .iter()
        .enumerate()
        .map(|(n, w)| {
            if n < ends && !w.starts_with('-') {
                pinned(&mut refs, &dir, w)
            } else {
                (*w).to_owned()
            }
        })
        .collect();
    holds(&words).then_some((dir, words))
}

// The question `git cat-file --batch`, as `cmd`, is asked for the objects `names`, a line each, where each is named by an id or a ref put as one.
pub(crate) fn of_objects(cmd: &Command, names: &str) -> Option<Question> {
    let (dir, mut words) = asked(cmd).map(|(d, w)| (d, w.join(" ")))?;
    let mut refs = None;
    for name in names.lines() {
        let name = pinned(&mut refs, &dir, name);
        name.get(..40).filter(|id| whole_id(id))?;
        words.push('\n');
        words.push_str(&name);
    }
    (!told_elsewhere(cmd)).then(|| (dir, vec![words]))
}

// Whether git's `words` ask only what whole ids hold.
fn holds(words: &[String]) -> bool {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let Some((sub, rest)) = words.split_first() else {
        return false;
    };
    let names_end = rest.iter().position(|w| *w == "--").unwrap_or(rest.len());
    let mut names = rest[..names_end].iter().filter(|w| !w.starts_with('-'));
    let id = |w: &str| w.get(..40).is_some_and(whole_id);
    let alone = |w: &&str| whole_id(w);
    match *sub {
        // the paths after the tree are no names
        "ls-tree" => names.next().is_some_and(|w| id(w)),
        "merge-base" => names.clone().count() == 2 && names.all(alone),
        "diff" | "diff-tree" => {
            let ids: Vec<&str> = names.flat_map(|w| w.split("..")).collect();
            let two = ids.len() == 2 || *sub == "diff-tree" && ids.len() == 1;
            let index = ["--cached", "--staged", "--stdin", "--no-index"];
            two && ids.iter().all(alone) && !rest.iter().any(|w| index.contains(w))
        }
        "rev-list" => {
            let ids: Vec<&str> = names.flat_map(|w| w.split("..")).collect();
            let only = |w: &&str| {
                let known = [
                    "--count",
                    "--reverse",
                    "--first-parent",
                    "--parents",
                    "--no-walk",
                ];
                !w.starts_with('-') || known.contains(w)
            };
            !ids.is_empty()
                && ids.iter().all(|w| whole_id(w.trim_start_matches('^')))
                && rest[..names_end].iter().all(only)
        }
        "show" => rest.len() == 1 && id(rest[0]) && rest[0][40..].starts_with(':'),
        "rev-parse" => {
            let name = names.next().copied().unwrap_or_default();
            let of = |w: &str| w.starts_with(':') || w == "^{tree}" || w == "^{commit}";
            names.next().is_none() && id(name) && of(&name[40..])
        }
        _ => false,
    }
}

// The answer kept for `asked`.
pub(crate) fn kept(asked: &Question) -> Option<Output> {
    KEPT.with_borrow(|k| k.get(asked).cloned())
}

// `answer` kept for `asked` where git gave one: it exited 0, or said that one commit is no ancestor of another.
pub(crate) fn keep(asked: Question, answer: &Output) {
    let no = asked.1[0] == "merge-base" && answer.status.code() == Some(1);
    let given = (answer.status.success() || no) && answer.stderr.is_empty();
    let asks: usize = asked.1.iter().map(String::len).sum();
    if !given || asks + answer.stdout.len() > LONGEST {
        return;
    }
    KEPT.with_borrow_mut(|k| {
        if k.len() >= MOST {
            k.clear();
        }
        k.insert(asked, answer.clone());
    });
}

#[cfg(test)]
mod tests;
