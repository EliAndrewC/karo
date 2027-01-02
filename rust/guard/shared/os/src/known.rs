// WHAT A GIT NEED NOT BE STARTED FOR. A hand-in, a filing and a promotion start git hundreds of times each, about 4 ms of processor time a
// start, and many of the questions are answered by a file git itself would only read, or were answered already (S3400, S3425). So each git
// that [`crate::spawn`] or [`crate::tool`] is asked for is first held against two lists here, whoever asks:
//
// - A REF'S COMMIT, and where a linked work tree's repository lies, `git rev-parse` of a name alone: read from git's own files at every ask,
//   nothing kept, so it is as fresh as git's answer ([`told`]).
// - WHAT COMMITS HOLD, a question of whole ids alone: its answer cannot change, so the first one is kept ([`question`]). One that names a
//   ref is kept as of the commit the ref stands at, which is read at every ask, and only where it stood there still once git had answered.
// - WHAT THE INDEX HOLDS, and no file of the work tree (`write-tree`, `diff --cached`, `ls-files`): kept as of the sum git writes at the
//   index's end, read at every ask ([`staged`], S3450).
//
// A path that a commit lacks is such an answer too. Git says it in the asker's words, so it is given to the same words alone ([`keep`]).
// Where git's words are the same for a commit that is not there yet, the commit's own file must have stood before git was asked ([`UNSEEN`]).
//
// Whatever is not plainly one of these, or not plainly settled by the files, is left to git and its words: another option, a name that could
// be read two ways, a repository told by the environment, refs kept in another form.
// PROCESS: TESTS_DECIDE_ON_VALUES.cheaper_form_sought

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{ErrorKind, Read as _, Seek as _, SeekFrom};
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
        if names.is_empty() {
            return places(&dir, &options);
        }
        let refs = Refs::of(&dir).filter(|_| options.is_empty())?;
        let ids = names.iter().map(|name| refs.id(name).flatten());
        let ids = ids.collect::<Option<Vec<_>>>()?;
        return Some(said(0, ids.join("\n") + "\n"));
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
    #[expect(
        clippy::option_option,
        reason = "three answers: not settled by the files, no such ref, its id"
    )]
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

    // Whether the object `id` lies in a file of its own, as one written of late does. One in a pack is not looked for.
    fn has_file(&self, id: &str) -> bool {
        let (folder, file) = id.split_at(2);
        let at = self.common.join("objects").join(folder).join(file);
        at.is_file()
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

// `word` with each whole ref in it, `HEAD` or `origin/<branch>`, as the id it stands at: alone, before what is asked of it (`:<path>`,
// `^{tree}`), or at either end of `<from>..<to>` or `<from>...<to>`. A short name is one before a `:` alone, since elsewhere it may be a path.
// Any other word as it is.
#[expect(
    clippy::option_option,
    reason = "not yet looked for, none there, or the refs"
)]
fn pinned(refs: &mut Option<Option<Refs>>, dir: &Path, word: &str) -> String {
    let mut one = |w: &str| {
        let (name, of) = w.split_at(w.find([':', '^']).unwrap_or(w.len()));
        let whole = name == "HEAD" || name.starts_with("refs/") || name.starts_with("origin/");
        let named = whole || of.starts_with(':') && !whole_id(name);
        let refs = named.then(|| refs.get_or_insert_with(|| Refs::of(dir)).as_ref());
        let id = refs.flatten().and_then(|r| r.id(name)).flatten();
        id.map_or_else(|| w.to_owned(), |id| format!("{id}{of}"))
    };
    match word.split_once("..") {
        // past a `:` the dots are a path's
        Some((from, to)) if !from.contains(':') => {
            let to = to.strip_prefix('.').map_or((to, ""), |to| (to, "."));
            format!("{}..{}{}", one(from), to.1, one(to.0))
        }
        _ => one(word),
    }
}

// `cmd` as a question of what commits hold, none where its answer could change: every name in it is a whole id (`<id>:<path>`,
// `<id>^{tree}`, `<id>..<id>`) or a ref put as one ([`pinned`]), and it reads no file of the work tree, and the index only as [`staged`] says.
pub(crate) fn question(cmd: &Command) -> Option<Question> {
    const ASKED: [&str; 11] = [
        "ls-tree",
        "merge-base",
        "diff",
        "diff-tree",
        "rev-list",
        "show",
        "rev-parse",
        "log",
        "cat-file",
        "write-tree",
        "ls-files",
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
    if holds(&words) {
        return Some((dir, words));
    }
    let words = staged(cmd, Refs::of(&dir)?, words)?;
    Some((dir, words))
}

// `words`, where they ask only what the index and a commit hold, with the index's sum behind them, and the commit git reads beside it where
// they name none.
fn staged(cmd: &Command, refs: Refs, mut words: Vec<String>) -> Option<Vec<String>> {
    let end = words.iter().position(|w| w == "--").unwrap_or(words.len());
    let (options, names): (Vec<&str>, Vec<&str>) = words[1..end]
        .iter()
        .map(String::as_str)
        .partition(|w| w.starts_with('-'));
    let only = |known: &[&str]| options.iter().all(|o| known.contains(o));
    match words[0].as_str() {
        "write-tree" if words.len() == 1 => {}
        "ls-files" if names.is_empty() && only(&["-z", "--cached"]) => {}
        "diff" if options.contains(&"--cached") => {
            let told = ["-z", "--cached", "--name-only", "--name-status"];
            let told = [&told[..], &["--no-renames", "--diff-filter=ACMR"]].concat();
            // a whole patch is written as the work tree's attributes say
            let named = options.iter().any(|o| o.starts_with("--name-"));
            if !named || !only(&told) || names.len() > 1 || !names.iter().all(|n| whole_id(n)) {
                return None;
            }
            if names.is_empty() {
                words.push(refs.id("HEAD")??);
            }
        }
        _ => return None,
    }
    words.push(index_sum(cmd, &refs)?);
    Some(words)
}

// The sum of all the index holds, its last bytes, of the index `cmd` reads. None where there is none, where git was told to write no sum, or
// where the index is named from a directory.
fn index_sum(cmd: &Command, refs: &Refs) -> Option<String> {
    let named = OsStr::new("GIT_INDEX_FILE");
    let own = cmd.get_envs().find(|(k, _)| *k == named);
    let at = match own {
        Some((_, at)) => at.map(OsStr::to_owned),
        None => std::env::var_os(named),
    };
    let at = at.map_or_else(|| refs.own.join("index"), PathBuf::from);
    let mut index = File::open(Some(at).filter(|at| at.is_absolute())?).ok()?;
    let mut sum = [0; 20];
    index.seek(SeekFrom::End(-20)).ok()?;
    index.read_exact(&mut sum).ok()?;
    (sum != [0; 20]).then(|| format!("{sum:?}"))
}

// What ends the line of an object asked for by an id of which no file was seen: git may call it missing and have it a moment later.
const UNSEEN: char = '\0';

// The question `git cat-file --batch`, as `cmd`, is asked for the objects `names`, a line each, where each is named by an id or a ref put as one.
pub(crate) fn of_objects(cmd: &Command, names: &str) -> Option<Question> {
    let (dir, mut words) = asked(cmd).map(|(d, w)| (d, w.join(" ")))?;
    let mut refs = None;
    for name in names.lines() {
        let by_id = name.get(..40).is_some_and(whole_id);
        let name = pinned(&mut refs, &dir, name);
        let id = name.get(..40).filter(|id| whole_id(id))?;
        words.push('\n');
        words.push_str(&name);
        // a ref's commit stands always
        if by_id {
            let refs = refs.get_or_insert_with(|| Refs::of(&dir)).as_ref();
            if !refs.is_some_and(|r| r.has_file(id)) {
                words.push(UNSEEN);
            }
        }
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
    // the ends of `<from>..<to>` and of `<from>...<to>`
    let parts = |w: &str| -> Vec<String> {
        let ends = w.split("..").map(|w| w.trim_start_matches('.').to_owned());
        ends.collect()
    };
    match *sub {
        // the paths after the tree are no names
        "ls-tree" => names.next().is_some_and(|w| id(w)),
        "merge-base" => names.clone().count() == 2 && names.all(alone),
        "diff" | "diff-tree" => {
            let ids: Vec<String> = names.flat_map(|w| parts(w)).collect();
            let two = ids.len() == 2 || *sub == "diff-tree" && ids.len() == 1;
            let index = ["--cached", "--staged", "--stdin", "--no-index"];
            two && ids.iter().all(|w| whole_id(w)) && !rest.iter().any(|w| index.contains(w))
        }
        "rev-list" => {
            let ids: Vec<String> = names.flat_map(|w| parts(w)).collect();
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
        "show" if rest.len() == 1 => id(rest[0]) && rest[0][40..].starts_with(':'),
        "log" | "show" => {
            let ids: Vec<String> = names.flat_map(|w| parts(w)).collect();
            let all = !ids.is_empty() && ids.iter().all(|w| whole_id(w.trim_start_matches('^')));
            let silent = *sub == "log" || rest.contains(&"-s");
            let options = rest[..names_end].iter().filter(|w| w.starts_with('-'));
            all && silent
                && options.clone().any(|o| format_settled(o))
                && options.clone().all(|o| shown(o))
        }
        "cat-file" => rest.len() == 2 && id(rest[1]) && !rest[0].starts_with("--"),
        "rev-parse" => {
            let of = |w: &str| w.starts_with(':') || w == "^{tree}" || w == "^{commit}";
            names.clone().count() > 0 && names.all(|w| id(w) && of(&w[40..]))
        }
        _ => false,
    }
}

// Whether `option` of a `git log` prints what the commits hold in a form that they alone settle: no short id, no ref's name, no time told
// from now.
fn format_settled(option: &str) -> bool {
    const PLACES: [&str; 14] = [
        "H", "T", "P", "B", "s", "b", "n", "x", "an", "ae", "at", "aI", "ct", "cI",
    ];
    option.strip_prefix("--format=%").is_some_and(|f| {
        f.split('%')
            .all(|of| PLACES.iter().any(|place| of.starts_with(place)))
    })
}

// Whether `option` leaves what a `git log` of whole ids prints to those ids.
fn shown(option: &str) -> bool {
    const KNOWN: [&str; 7] = [
        "--no-walk",
        "--no-walk=unsorted",
        "--ignore-missing",
        "--first-parent",
        "--no-merges",
        "--name-only",
        "-s",
    ];
    let count = option.trim_start_matches("-n").trim_start_matches('-');
    let counted = !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit());
    KNOWN.contains(&option) || counted || format_settled(option)
}

// `asked` where its answer repeats the asker's own words, `wording`.
fn worded(asked: &Question, wording: &str) -> Question {
    let mut asked = asked.clone();
    asked.1.extend(["asked as".to_owned(), wording.to_owned()]);
    asked
}

// The words of `cmd` as its asker wrote them.
pub(crate) fn wording(cmd: &Command) -> String {
    let words = cmd.get_args().map(OsStr::to_string_lossy);
    words.collect::<Vec<_>>().join(" ")
}

// The answer kept for `asked`, asked in the words `wording`.
pub(crate) fn kept(asked: &Question, wording: &str) -> Option<Output> {
    KEPT.with_borrow(|k| {
        let any = k.get(asked);
        any.or_else(|| k.get(&worded(asked, wording))).cloned()
    })
}

// Whether `answer` says of a commit that is there that it holds no such path. Where a file lies there on disk git says so in other words,
// and that refusal is not kept; one kept is still a refusal once such a file is written.
fn lacks(answer: &Output) -> bool {
    let err = String::from_utf8_lossy(&answer.stderr);
    let refused = answer.status.code() == Some(128) && answer.stdout.is_empty();
    refused && err.starts_with("fatal: path '") && err.contains("' does not exist in '")
}

// `answer` kept for `asked` where git gave one: it exited 0, said that one commit is no ancestor of another, or that a path is not in a
// commit ([`lacks`]), which is kept for `wording` alone.
pub(crate) fn keep(asked: Question, wording: &str, answer: &Output) {
    // first, since what follows searches the answer once for each id asked: 6 thousand million instructions for a log of 3,500 commits (S3360)
    let asks: usize = asked.1.iter().map(String::len).sum();
    if asks + answer.stdout.len() > LONGEST {
        return;
    }
    let out = String::from_utf8_lossy(&answer.stdout);
    let missing: Vec<&str> = out.lines().filter(|l| l.ends_with(" missing")).collect();
    let batch = asked.1.len() == 1 && !missing.is_empty();
    // `--batch` says the same of a path that is not there and of a commit that is not, which may come. So may one that `--ignore-missing`
    // passed over
    let unseen: Vec<&str> = asked.1[0]
        .lines()
        .filter_map(|l| l.strip_suffix(UNSEEN))
        .collect();
    let to_come = batch
        && missing
            .iter()
            .any(|l| unseen.iter().any(|u| l.strip_suffix(" missing") == Some(u)));
    let passed = asked.1.iter().any(|w| w == "--ignore-missing")
        && asked
            .1
            .iter()
            .any(|w| whole_id(w) && !out.lines().any(|l| l.starts_with(w.as_str())));
    let (lacks, no) = (
        lacks(answer),
        asked.1[0] == "merge-base" && answer.status.code() == Some(1),
    );
    let given = lacks || (answer.status.success() || no) && answer.stderr.is_empty();
    if to_come || passed || !given {
        return;
    }
    let asked = if lacks || batch {
        worded(&asked, wording)
    } else {
        asked
    };
    KEPT.with_borrow_mut(|k| {
        if k.len() >= MOST {
            k.clear();
        }
        k.insert(asked, answer.clone());
    });
}

#[cfg(test)]
mod tests;
