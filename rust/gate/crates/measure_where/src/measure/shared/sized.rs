// A landed task's SIZE, COUNTS, TURNS and TOKENS beside its minutes, so that a reader can judge by eye whether the time it took is
// reasonable. The figures are printed raw - no ratio of lines to minutes, no ranking - and are never a target: a figure that is aimed at
// stops measuring anything. What is counted, and how a file is told as test or prose: `karo_gate_core`'s `measure/sized.rs`.
//
// A task's SIZE is the one its last hand-in kept on its `done` line in the pool's log, which holds its earlier hand-ins too and needs no diff. It
// is read from git where no line was kept, where an earlier hand-in was of fewer tasks than the last, and where a commit that is no
// hand-in names the task: a repair or a later piece, whose lines the kept size lacks.
//
// FROM GIT: the commits of the clone's HEAD and of `develop` from the read-back's start, and a `--numstat` of the landed tasks' own ([`sizes`]).
// `develop` is asked too because a task ticked there counts as landed, and main lacks its commit until a validation. It takes every commit
// whose subject names its tasks the way a builder's done commit is named (`451 T510: ...`, `451 T470 T363: ...`, `451 T363's coverage
// repair ...`) and the session's coverage repair (`451: T492's and T495's coverage repair ...`). A cherry-picked carry keeps its subject and
// its files, and a carry finished by hand is that same commit, so it is read once.
//
// A COMMIT TAKEN OUT AGAIN is left out where another of the task's stands: a repair puts the whole change back, and the two together read twice
// as large as it is (S3795). Which are out, the reverts say: `karo_gate_core`'s `measure/taken_out.rs`. A size kept on the line of a hand-in
// is not taken either where one of the hand-ins it may hold is out.
//
// A BUNDLE's commit is not split: its whole diff is under each task it names, marked shared, since no record says which of its lines are
// whose. A landing's tick commit (`<feature>: T507 T508 ticked (make land)`) only moves task and plan text to the done files, which is
// not the task's work, and is left out.
//
// A HAND-IN'S DONE COMMIT whose subject names no task this way (`T36: ...`, with no feature number) is read under the feature and tasks
// of the pool log's `done` row naming that commit; without this such a task would read as no lines at all. A fix-up's `done` row (its
// `repair_of`) is left out: it repairs a whole batch, and no record says which of its lines are whose task's.
//
// A TASK HANDED IN AND NOT LANDED has a row of its own ([`waiting`]), since with validation held none lands.
//
// PROCESS: GATE_TIME_ATTRIBUTED.size_beside_time

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::process::Command;

use karo_text::names::{is_key, own, STANDALONE};
use karo_text::py_text::{is_standalone, is_task};

pub use karo_gate_core::measure::sized::{
    class_of, files_of, inline_tests, of_files, renamed_to, Class, File, Lines, Size, BACK_S,
};

use karo_gate_core::measure::taken_out::{TakenOut, ASK};

use super::super::events::{git, ts};
use super::bases;

// A task: its feature, or its number, and its id.
pub type Key = (String, String);

// One commit: its subject, its hash and its files.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Commit {
    // Its subject.
    pub subject: String,
    // Its full hash, empty where the log gave none.
    pub sha: String,
    pub files: Vec<File>,
}

// One hand-in, as its `done` row in the pool's log tells it.
#[derive(Debug, Clone, PartialEq)]
pub struct HandIn {
    pub at: f64,
    pub commit: String,
    // The (feature number, task) pairs it names.
    pub tasks: Vec<(String, String)>,
    // The size it kept.
    pub size: Option<Size>,
}

// A task handed in and not landed, its size none where git no longer has a commit of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Waiting {
    pub at: f64,
    pub task: (String, String),
    pub size: Option<Size>,
}

// A task id, a feature's `T7` or a standalone task's `S7`.
fn tid(w: &str) -> Option<String> {
    is_task(w).then(|| w.to_owned())
}

// A feature's key: its number, or the standalone tasks' word.
fn number(w: &str) -> Option<String> {
    is_key(w).then(|| w.to_owned())
}

// The feature number and tasks a commit's subject names (the module's doc), none for any other subject.
#[must_use]
pub fn named(subject: &str) -> Option<(String, Vec<String>)> {
    let mut words: Vec<&str> = subject.split(' ').collect();
    // a standalone task's id names it alone: `S12: ...`, `S12, S13 repair r7: ...`
    if is_standalone(words[0].trim_end_matches([':', ','])) {
        words.insert(0, STANDALONE);
    }
    let first = words.first().copied().unwrap_or_default();
    let mut tasks = Vec::new();
    if let Some(num) = first.strip_suffix(':') {
        // the session's repair: `451: T492's and T495's coverage repair`
        let num = number(num)?;
        let mut i = 1;
        loop {
            tasks.push(tid(words.get(i)?.strip_suffix("'s")?)?);
            i += 1;
            if words.get(i) != Some(&"and") {
                break;
            }
            i += 1;
        }
        return (words.get(i..i + 2) == Some(&["coverage", "repair"][..])).then_some((num, tasks));
    }
    let num = number(first)?;
    // the leading task words, `and` between them: `451 T143 and T342's close`, `451 T313 (with ...)`, `451 T397 part (c):`
    for w in words.iter().skip(1) {
        if *w == "and" && !tasks.is_empty() {
            continue;
        }
        let end = w.strip_suffix(':').or_else(|| w.strip_suffix("'s"));
        let Some(id) = tid(end.unwrap_or(w).trim_end_matches(',')) else {
            break;
        };
        tasks.push(id);
        if end.is_some() {
            break;
        }
    }
    (!tasks.is_empty()).then_some((num, tasks))
}

// The hand-ins the pool logs `texts` hold, each commit's once (the module's doc): `464 T18,T23` names 464's T18 and T23, `464 461:T189` is
// 461's T189, and the tasks of `also` were built beside them; a fix-up's row (`repair_of`) is left out.
#[must_use]
pub fn hand_ins(texts: &[String]) -> Vec<HandIn> {
    let mut out: BTreeMap<String, HandIn> = BTreeMap::new();
    for v in texts
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
    {
        let field = |k: &str| v.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
        let commit = field("commit");
        if field("event") != "done" || commit.is_empty() || v.get("repair_of").is_some() {
            continue;
        }
        let (feature, mut tasks) = super::held::holder(field("detail"));
        let also = v["also"].as_array().into_iter().flatten();
        tasks.extend(also.filter_map(|t| t.as_str().map(str::to_owned)));
        let tasks: Vec<(String, String)> = tasks
            .iter()
            .filter_map(|t| {
                let (n, id) = own(&feature, t);
                Some((number(n)?, tid(id)?))
            })
            .collect();
        if !tasks.is_empty() {
            let row = HandIn {
                at: ts(field("utc")).unwrap_or(0.0),
                commit: commit.to_owned(),
                tasks,
                size: serde_json::from_value(v["size"].clone()).ok(),
            };
            out.insert(row.commit.clone(), row);
        }
    }
    out.into_values().collect()
}

// The (feature number, task) pairs that each done commit of `done` names.
#[must_use]
pub fn handed_in(done: &[HandIn]) -> HashMap<String, Vec<(String, String)>> {
    let pairs = done.iter().map(|h| (h.commit.clone(), h.tasks.clone()));
    pairs.collect()
}

// `git log --numstat --format=%x1e%s%n%H`'s output read: each commit's subject, hash and files.
#[must_use]
pub fn parse(text: &str) -> Vec<Commit> {
    text.split('\u{1e}')
        .filter(|c| !c.trim().is_empty())
        .map(|c| {
            let mut lines = c.lines().peekable();
            let subject = lines.next().unwrap_or_default().to_owned();
            let sha = lines
                .next_if(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_hexdigit()))
                .unwrap_or_default()
                .to_owned();
            let files = files_of(lines);
            Commit {
                subject,
                sha,
                files,
            }
        })
        .collect()
}

// The (feature number, task) pairs a commit is read under: its subject's ([`named`]), else its hand-in's ([`handed_in`]).
fn tasks_of(c: &Commit, done: &HashMap<String, Vec<(String, String)>>) -> Vec<(String, String)> {
    named(&c.subject).map_or_else(
        || done.get(&c.sha).cloned().unwrap_or_default(),
        |(num, tasks)| tasks.into_iter().map(|t| (num.clone(), t)).collect(),
    )
}

// The key of `landed` that is the task `t` of the feature numbered `number`.
fn key_in<'a>(landed: &'a [Key], (number, t): &(String, String)) -> Option<&'a Key> {
    landed
        .iter()
        .find(|k| k.1 == *t && k.0.split('-').next() == Some(number.as_str()))
}

// Whether `c` changes more than a task's text, as its filing does not.
fn built(c: &Commit) -> bool {
    c.files.iter().any(|f| !f.0.starts_with("specs/"))
}

// Each landed task's size from `commits`, `root` the tree whose files are read for inline tests, `done` the hand-ins' done commits
// ([`handed_in`]) that read a subject naming no task, `out` the commits taken out again.
#[must_use]
#[expect(clippy::implicit_hasher, reason = "the report's own maps, one hasher")]
pub fn of_commits(
    commits: &[Commit],
    landed: &[Key],
    root: &Path,
    done: &HashMap<String, Vec<(String, String)>>,
    out: &TakenOut,
) -> HashMap<Key, Size> {
    let mut of: HashMap<&Key, Vec<(&Commit, Vec<(String, String)>)>> = HashMap::new();
    for c in commits {
        let tasks = tasks_of(c, done);
        for key in tasks.iter().filter_map(|t| key_in(landed, t)) {
            of.entry(key).or_default().push((c, tasks.clone()));
        }
    }
    let size = |(key, own): (&Key, Vec<(&Commit, Vec<(String, String)>)>)| {
        let own = out.standing(own, |(c, _)| &c.sha, |(c, _)| built(c));
        let files: Vec<File> = own.iter().flat_map(|(c, _)| c.files.clone()).collect();
        let named = own.iter().map(|(_, tasks)| tasks.as_slice());
        let size = told(of_files(&files, root), &key.1, named);
        (key.clone(), size)
    };
    of.into_iter().map(size).collect()
}

// `size` with its commits, each given as the tasks it names, and the tasks beside `task` that share them.
fn told<'a>(
    mut size: Size,
    task: &str,
    commits: impl Iterator<Item = &'a [(String, String)]>,
) -> Size {
    for tasks in commits {
        size.commits += 1;
        for (_, other) in tasks.iter().filter(|(_, o)| o != task) {
            if !size.shared.contains(other) {
                size.shared.push(other.clone());
            }
        }
    }
    size
}

// The size that the last of the hand-ins `own` of `task` kept; none where it kept none, or an earlier one was not of all its tasks, whose
// commit it then leaves out, or one of them is `out` and another stands.
fn kept(own: &[&HandIn], task: &str, out: &TakenOut) -> Option<Size> {
    if stand(own, out).len() < own.len() {
        return None;
    }
    let last = own.iter().max_by(|a, b| a.at.total_cmp(&b.at))?;
    let size = last.size.clone()?;
    let whole = |h: &&HandIn| last.tasks.iter().all(|t| h.tasks.contains(t));
    let commits = size.commits;
    let named = own.iter().map(|h| h.tasks.as_slice());
    own.iter().all(whole).then(|| Size {
        commits,
        kept: true,
        ..told(size, task, named)
    })
}

// The hand-ins of `own` that make up their task's change.
fn stand<'a>(own: &[&'a HandIn], out: &TakenOut) -> Vec<&'a HandIn> {
    out.standing(own.to_vec(), |h| &h.commit, |_| true)
}

// The commits that a revert took out, on `root`'s HEAD, `develop` or `staging`, where a landing is taken out first.
#[must_use]
pub fn taken_out(root: &Path) -> TakenOut {
    let on = ["{branches.develop}", "{branches.staging}"].map(karo_project::text);
    let ask = [&ASK[..], &["--ignore-missing", on[0], on[1], "HEAD"]].concat();
    TakenOut::read(&git(root, &ask).unwrap_or_default())
}

// Each landed task's size: what its last hand-in kept, else from the commits of `root`'s HEAD and of `develop` since `since` (an ISO time), none
// where git cannot be read. The commits are listed first and only such a task's are diffed, since a diff is all but a hundredth of the
// work and most commits (a filing, a staged file, a ledger's row) are no task's.
#[must_use]
pub fn sizes(root: &Path, since: &str, landed: &[Key], done: &[HandIn]) -> HashMap<Key, Size> {
    let pairs = handed_in(done);
    let gone = taken_out(root);
    let mut commits = made(root, since);
    let in_keys =
        |tasks: &[(String, String)], keys: &[Key]| tasks.iter().any(|t| key_in(keys, t).is_some());
    // read once: a week has thousands of commits, each asked of every task
    let named: Vec<(String, Vec<(String, String)>)> = commits
        .iter()
        .map(|c| (c.sha.clone(), tasks_of(c, &pairs)))
        .filter(|(_, tasks)| !tasks.is_empty())
        .collect();
    let mut out = HashMap::new();
    let mut unread = Vec::new();
    for key in landed {
        let one = std::slice::from_ref(key);
        let its = |h: &&HandIn| h.tasks.iter().any(|t| key_in(one, t).is_some());
        let own: Vec<&HandIn> = done.iter().filter(its).collect();
        let more = |(sha, tasks): &(String, Vec<_>)| {
            in_keys(tasks, one) && !own.iter().any(|h| h.commit == *sha)
        };
        let size = kept(&own, &key.1, &gone).filter(|_| !named.iter().any(more));
        match size {
            Some(size) => {
                out.insert(key.clone(), size);
            }
            None => unread.push(key.clone()),
        }
    }
    commits.retain(|c| in_keys(&tasks_of(c, &pairs), &unread));
    let hashes: Vec<&str> = commits.iter().map(|c| c.sha.as_str()).collect();
    let files = diffs(root, &hashes);
    out.extend(of_commits(
        &once(commits, files),
        &unread,
        root,
        &pairs,
        &gone,
    ));
    out
}

// The commits of `root`'s HEAD and of `develop` since `since`, their files not read.
fn made(root: &Path, since: &str) -> Vec<Commit> {
    let since = format!("--since={since}");
    let develop = karo_project::text("{branches.develop}");
    let ask = ["log", FORMAT, &since, "--ignore-missing", develop, "HEAD"];
    parse(&git(root, &ask).unwrap_or_default())
}

// `commits` with their `files`, each change once: a commit carried to main by a cherry-pick stands on both branches, its subject and its files the
// same.
fn once(commits: Vec<Commit>, mut files: HashMap<String, Vec<File>>) -> Vec<Commit> {
    let mut once: Vec<Commit> = Vec::new();
    for mut c in commits {
        c.files = files.remove(&c.sha).unwrap_or_default();
        if !once
            .iter()
            .any(|o| o.subject == c.subject && o.files == c.files)
        {
            once.push(c);
        }
    }
    once
}

// The size of the change of each of `rows`, for a report that has read no hand-in: a row is the tasks (feature or its number, and id) whose time
// it tells together. One task's is as [`sizes`] has it; several tasks' is that of all their commits, each once, since tasks worked on together
// are often committed apart.
#[must_use]
pub fn of_rows(root: &Path, since: &str, rows: &[Vec<Key>]) -> Vec<Option<Size>> {
    let done = hand_ins(&super::held::logs(&bases(root)));
    let lone: Vec<Key> = rows
        .iter()
        .filter(|r| r.len() == 1)
        .flatten()
        .cloned()
        .collect();
    let each = sizes(root, since, &lone, &done);
    let several = rows.iter().any(|r| r.len() > 1);
    let commits = if several {
        made(root, since)
    } else {
        Vec::new()
    };
    let of = |row: &Vec<Key>| match row.as_slice() {
        [one] => each.get(one).cloned(),
        _ => together(root, row, &commits, &done),
    };
    rows.iter().map(of).collect()
}

// The size of the commits of `commits` and of the hand-ins `done` that name a task of `row`, each once; none where there is none, or git no longer
// has one.
fn together(root: &Path, row: &[Key], commits: &[Commit], done: &[HandIn]) -> Option<Size> {
    let pairs = handed_in(done);
    let ours = |tasks: &[(String, String)]| tasks.iter().any(|t| key_in(row, t).is_some());
    let named = commits.iter().filter(|c| ours(&tasks_of(c, &pairs)));
    let mut own: Vec<Commit> = named.cloned().collect();
    for h in done.iter().filter(|h| ours(&h.tasks)) {
        if !own.iter().any(|c| c.sha == h.commit) {
            own.push(Commit {
                sha: h.commit.clone(),
                ..Commit::default()
            });
        }
    }
    let hashes: Vec<&str> = own.iter().map(|c| c.sha.as_str()).collect();
    let files = diffs(root, &hashes);
    if own.is_empty() || files.len() < own.len() {
        return None;
    }
    let mut own = once(own, files);
    let out = taken_out(root);
    let of = |c: &Commit, t: &Key| {
        let own = tasks_of(c, &pairs);
        let handed = pairs.get(&c.sha).into_iter().flatten();
        own.iter()
            .chain(handed)
            .any(|o| key_in(std::slice::from_ref(t), o).is_some())
    };
    // by task, since a change taken out may have come back beside another task's that did not
    let stands: BTreeSet<String> = row
        .iter()
        .flat_map(|t| {
            out.standing(
                own.iter().filter(|c| of(c, t)).collect(),
                |c| &c.sha,
                |c| built(c),
            )
        })
        .map(|c| c.sha.clone())
        .collect();
    own.retain(|c| stands.contains(&c.sha));
    let all: Vec<File> = own.iter().flat_map(|c| c.files.clone()).collect();
    Some(Size {
        commits: own.len(),
        ..of_files(&all, root)
    })
}

// The tasks handed in inside the window `(lo, hi)` that none of `landed`, every task landed by its end, is; each once, at its last hand-in, the
// oldest first, `only` holding to a feature. A task's size is of all its hand-ins up to `hi`.
#[must_use]
pub fn waiting(
    root: &Path,
    (lo, hi): (f64, f64),
    only: &str,
    landed: &[Key],
    done: &[HandIn],
) -> Vec<Waiting> {
    let only = only.split('-').next().unwrap_or_default();
    let mut own: BTreeMap<&(String, String), Vec<&HandIn>> = BTreeMap::new();
    for h in done.iter().filter(|h| h.at <= hi) {
        let tasks = h.tasks.iter();
        for t in tasks.filter(|t| (only.is_empty() || t.0 == only) && key_in(landed, t).is_none()) {
            own.entry(t).or_default().push(h);
        }
    }
    let last = |of: &[&HandIn]| of.iter().map(|h| h.at).fold(0.0, f64::max);
    own.retain(|_, of| last(of) >= lo);
    let gone = taken_out(root);
    let unread = own.iter().filter(|(t, of)| kept(of, &t.1, &gone).is_none());
    let hashes: Vec<&str> = unread
        .flat_map(|(_, of)| of.iter().map(|h| h.commit.as_str()))
        .collect();
    let files = diffs(root, &hashes);
    let read = |t: &(String, String), of: &[&HandIn]| {
        let of = stand(of, &gone);
        let all: Option<Vec<&Vec<File>>> = of.iter().map(|h| files.get(&h.commit)).collect();
        let all: Vec<File> = all?.into_iter().flatten().cloned().collect();
        let commits = of.iter().map(|h| h.tasks.as_slice());
        Some(told(of_files(&all, root), &t.1, commits))
    };
    let mut out: Vec<Waiting> = own
        .into_iter()
        .map(|(t, of)| Waiting {
            at: last(&of),
            task: t.clone(),
            size: kept(&of, &t.1, &gone).or_else(|| read(t, &of)),
        })
        .collect();
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out
}

// What [`parse`] reads of a commit before its files.
const FORMAT: &str = "--format=%x1e%s%n%H";

// The files of each commit of `hashes` by its hash, from one git, the hashes on its stdin; one that git does not have is left out.
fn diffs(root: &Path, hashes: &[&str]) -> HashMap<String, Vec<File>> {
    if hashes.is_empty() {
        return HashMap::new();
    }
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root);
    cmd.args(["log", "--no-walk=unsorted", "--ignore-missing", "--stdin"]);
    cmd.args(["--numstat", FORMAT]);
    let out = karo_os::spawn::fed(&mut cmd, hashes.join("\n") + "\n")
        .map(|o| o.stdout)
        .unwrap_or_default();
    parse(&String::from_utf8_lossy(&out))
        .into_iter()
        .map(|c| (c.sha, c.files))
        .collect()
}
