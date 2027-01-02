// THE TASKS FINISHED since the last look, by the log of finished tasks (`karo-events/usage/usage.jsonl`, the hand-in's), which holds each one's
// turns by what they were for; and what each changed, by the commit that closed its file and those whose subject names it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

use karo_gate_core::measure::taken_out::{TakenOut, ASK};
use karo_text::names::STANDALONE;
use serde_json::Value;

use super::git;
use super::lines::Line;
use super::minutes::{Clock, Lines};

// One finished task, or several handed in as one.
#[derive(Debug, Clone, PartialEq)]
pub struct Done {
    pub feature: String,
    pub tasks: Vec<String>,
    pub utc: String,
    pub turns: f64,
    // of every agent that worked on it, those read from the cache too; none where a row does not say
    pub tokens: Option<f64>,
    // its builders' turns that filed, asked a review or handed in, and those that followed a refusal or a red: no reviewer's, whose whole work is
    // one. None where a row does not tell whose they were, as none before S1992 did.
    pub of_builders: Option<(f64, f64)>,
    // none where a row holds no minutes
    pub clock: Option<Clock>,
}

// A commit: its hash, its subject and its files.
pub type Commit = (String, String, Vec<String>);

// By the whole hash of a commit that took files away from the open tasks, their names: a hand-in moves its tasks' files so, whatever its subject says.
pub type Closings = BTreeMap<String, Vec<String>>;

// The activities that are paperwork, as `measure_usage`'s `activity.rs` names them.
const PAPER: [&str; 3] = ["filing", "review", "hand-in"];
const AFTER_RED: &str = "after a refusal or a red";

fn log(common: &Path) -> std::path::PathBuf {
    common.join("karo-events/usage/usage.jsonl")
}

// Whether the log can be read at all: without it a look finds no task, as in a quiet night.
#[must_use]
pub fn readable(common: &Path) -> bool {
    std::fs::File::open(log(common)).is_ok()
}

// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
// The tasks finished from `since` to `until` by the log of `common`, only those a builder worked. A task with several rows is one: its last
// whole one, as a hand-in made again writes the whole again, and the `after` rows since, which hold later work alone. That whole holds all
// ever done under the task's id, so what an earlier hand-in counted is taken out of it ([`less_the_earlier`]). Such rows with no whole
// one in these hours make no task: an earlier look counted it (S2196). A line the sampler made whole is of the hours it did so in: at the look
// before, the hand-in's own said nothing of a builder yet (S2351).
#[must_use]
pub fn between(common: &Path, (since, until): (&str, &str)) -> Vec<Done> {
    // a byte that is no text spoils its own line and no other
    let bytes = std::fs::read(log(common)).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    // each with whether a builder worked it, and when its whole row says it was handed in
    let mut out: Vec<(Done, bool, String)> = Vec::new();
    // most of the log is older, and is told so by its text
    let day = since.get(..10).unwrap_or_default();
    let late = |l: &&str| {
        let said = |key| l.split_once(key).is_some_and(|(_, at)| at >= day);
        said("\"utc\":\"") || said("\"whole\":\"")
    };
    for r in text
        .lines()
        .filter(late)
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let at = r["utc"].as_str().unwrap_or_default();
        let told = r["whole"].as_str().unwrap_or(at);
        if !(since <= told && told < until && r["tasks"].is_array()) {
            continue;
        }
        let ids = r["tasks"].as_array().into_iter().flatten();
        let row = Done {
            feature: r["feature"].as_str().unwrap_or_default().to_owned(),
            tasks: ids.filter_map(|t| t.as_str().map(str::to_owned)).collect(),
            utc: at.to_owned(),
            turns: r["turns"].as_f64().unwrap_or_default(),
            tokens: tokens(&r),
            of_builders: of_builders(&r),
            clock: Clock::of(&r),
        };
        let built = builders(&r).next().is_some();
        let same =
            |(d, ..): &&mut (Done, bool, String)| d.feature == row.feature && d.tasks == row.tasks;
        if let Some((d, b, whole)) = out.iter_mut().find(same) {
            *b |= built;
            if r["after"].is_null() {
                whole.clone_from(&row.utc);
                *d = row;
                continue;
            }
            d.turns += row.turns;
            d.tokens = d.tokens.zip(row.tokens).map(|(a, b)| a + b);
            let both = d.of_builders.zip(row.of_builders);
            d.of_builders = both.map(|((p, r), (paper, red))| (p + paper, r + red));
            d.clock = d.clock.take().zip(row.clock).map(|(a, b)| a.plus(&b));
            d.utc = row.utc;
        } else if r["after"].is_null() {
            let whole = row.utc.clone();
            out.push((row, built, whole));
        }
    }
    let built = out.into_iter().filter(|(_, b, _)| *b);
    let mut built: Vec<(Done, String)> = built.map(|(d, _, whole)| (d, whole)).collect();
    less_the_earlier(common, &text, since, &mut built);
    built.into_iter().map(|(d, _)| d).collect()
}

// Takes out of each of `done` (with when its whole row says it was handed in) what its last earlier hand-in had: the whole row of it that an
// earlier look was told of, before `since`, and the `after` rows of that one. A hand-in that an eject took off `staging` stood for nothing,
// so its work stays the task's. S1839, handed in again four days later, was told with the turns of both (S3065).
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
fn less_the_earlier(common: &Path, log: &str, since: &str, done: &mut [(Done, String)]) {
    // as the log writes them: a row is parsed only where one of these stands in it
    let keys: Vec<String> = done
        .iter()
        .map(|(d, _)| format!("\"tasks\":{}", serde_json::json!(d.tasks)))
        .collect();
    let rows: Vec<Value> = log
        .lines()
        .filter(|l| keys.iter().any(|k| l.contains(k)))
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    for (d, at) in done {
        let tasks = serde_json::json!(d.tasks);
        let own: Vec<&Value> = rows
            .iter()
            .filter(|r| r["feature"] == d.feature.as_str() && r["tasks"] == tasks)
            .collect();
        let utc = |r: &Value, key: &str| r[key].as_str().unwrap_or_default().to_owned();
        let mut earlier: Vec<&&Value> = own
            .iter()
            .filter(|r| r["after"].is_null() && r["turns"].is_number())
            .filter(|r| {
                let told = r["whole"].as_str().or(r["utc"].as_str());
                told.is_some_and(|t| t < since) && utc(r, "utc") < *at
            })
            .collect();
        earlier.sort_by_key(|r| utc(r, "utc"));
        let stood = |r: &&&&Value| !ejected(common, d, (&utc(r, "utc"), at));
        let Some(last) = earlier.iter().rev().find(stood) else {
            continue;
        };
        let from = utc(last, "utc");
        let follows = own.iter().filter(|r| {
            let after = utc(r, "after");
            after >= from && after < *at
        });
        let had: Vec<&Value> = [**last].into_iter().chain(follows.copied()).collect();
        let turns = |r: &&Value| r["turns"].as_f64().unwrap_or_default();
        // a whole whose first transcripts were gone when it was written holds no more than its own work
        if had.iter().map(turns).sum::<f64>() >= d.turns {
            continue;
        }
        for r in had {
            d.turns -= r["turns"].as_f64().unwrap_or_default();
            d.tokens = d.tokens.zip(tokens(r)).map(|(a, b)| a - b);
            d.of_builders = d
                .of_builders
                .zip(of_builders(r))
                .map(|((p, red), (paper, after))| (p - paper, red - after));
            d.clock = d.clock.take().zip(Clock::of(r)).map(|(a, b)| a.less(&b));
        }
    }
}

// Whether an eject took the task `d` off `staging` between `from` and `to`: its commit says `eject: revert <feature> <tasks> (<sha>)`.
fn ejected(common: &Path, d: &Done, (from, to): (&str, &str)) -> bool {
    let (since, until) = (format!("--since={from}"), format!("--until={to}"));
    let rev = branch(common);
    let words = ["log", &rev, "--no-merges", &since, &until, "--format=%h %s"];
    let said = git(common, &words).unwrap_or_default();
    let number = |f: &str| f.split('-').next().unwrap_or_default().to_owned();
    said.lines().any(|l| {
        let mut words = l.split(' ').skip(1);
        let eject = words.next() == Some("eject:") && words.next() == Some("revert");
        let feature = words.next().unwrap_or_default();
        let named = words.next().unwrap_or_default();
        eject && number(feature) == number(&d.feature) && d.tasks.iter().any(|t| holds(named, t))
    })
}

fn tokens(r: &Value) -> Option<f64> {
    r["tokens"]["total"].as_f64()
}

// The parts of the row `r` that a builder worked.
fn builders(r: &Value) -> impl Iterator<Item = &Value> {
    let parts = r["parts"].as_array().into_iter().flatten();
    parts.filter(|p| p["type"] == "builder")
}

// The builders' turns of the row `r` that were paperwork, and those after a refusal or a red; none where one of its parts does not say.
fn of_builders(r: &Value) -> Option<(f64, f64)> {
    let mut sum = (0.0, 0.0);
    for p in builders(r) {
        let by = p["activity"].as_object()?;
        let of = |k: &str| by.get(k).and_then(Value::as_f64).unwrap_or_default();
        sum.0 += PAPER.iter().map(|k| of(k)).sum::<f64>();
        sum.1 += of(AFTER_RED);
    }
    Some(sum)
}

// The file of the task `id` of the feature `key`.
#[must_use]
pub fn file(key: &str, id: &str) -> String {
    if key == STANDALONE {
        format!("{id}.md")
    } else {
        format!("F{key}.{id}.md")
    }
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
}

// Whether `word` stands in `text` as a word of its own.
fn holds(text: &str, word: &str) -> bool {
    words(text).any(|w| w == word)
}

// The files that the commit `hash`, which may be a short one, took away from the open tasks.
fn closed_in<'c>(hash: &str, closings: &'c Closings) -> &'c [String] {
    let closed = closings.range(hash.to_owned()..).next();
    let closed = closed.filter(|(whole, _)| whole.starts_with(hash));
    closed.map_or(&[], |(_, names)| names)
}

// The tasks `done` by the first id of each and by its file: every commit that is a task's own names the one or closed the other, so a commit is
// held against those few alone. Held against every task, the commits of ten days took a minute of `make ttt` (534 T14).
pub(super) struct Owners<'a> {
    done: &'a [Done],
    by: HashMap<String, Vec<usize>>,
}

impl<'a> Owners<'a> {
    pub(super) fn of(done: &'a [Done]) -> Self {
        let mut by = HashMap::<_, Vec<_>>::new();
        for (n, d) in done.iter().enumerate() {
            let file = d.files().into_iter().take(1);
            for key in d.tasks.iter().take(1).cloned().chain(file) {
                by.entry(key).or_default().push(n);
            }
        }
        Self { done, by }
    }

    // The places in `done` of those that the commit `hash` of the subject `subject` is the own of ([`Done::owns`]).
    pub(super) fn owning(
        &self,
        (hash, subject): (&str, &str),
        closings: &Closings,
    ) -> BTreeSet<usize> {
        let words = words(subject.split(':').next().unwrap_or_default());
        let closed = closed_in(hash, closings).iter().map(String::as_str);
        let maybe = words.chain(closed).filter_map(|key| self.by.get(key));
        let maybe: BTreeSet<usize> = maybe.flatten().copied().collect();
        let own = |n: &usize| self.done[*n].owns(hash, subject, closings);
        maybe.into_iter().filter(own).collect()
    }
}

impl Done {
    #[must_use]
    pub fn name(&self) -> String {
        format!("{} {}", self.feature, self.tasks.join(","))
    }

    // The files of its tasks.
    #[must_use]
    pub fn files(&self) -> Vec<String> {
        let number = self.feature.split('-').next().unwrap_or_default();
        self.tasks.iter().map(|t| file(number, t)).collect()
    }

    // Whether the commit `hash` of the subject `subject` is its own: it closed each of its tasks, or the words before the first colon name each,
    // and its feature where it is one of a feature's: by its number, or as `F<number>` where the subject has a colon. A subject with none is all
    // words, as a filing's `F538.T37 filed by ...`, which is no work of that task.
    // PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
    pub(super) fn owns(&self, hash: &str, subject: &str, closings: &Closings) -> bool {
        let number = self.feature.split('-').next().unwrap_or_default();
        let alone = number == STANDALONE;
        let head = subject.split(':').next().unwrap_or_default();
        let prefixed = subject.contains(':') && holds(head, &format!("F{number}"));
        let named =
            (alone || holds(head, number) || prefixed) && self.tasks.iter().all(|t| holds(head, t));
        named || self.closed_by(hash, closings)
    }

    // Whether the commit `hash` closed each of its tasks.
    pub(super) fn closed_by(&self, hash: &str, closings: &Closings) -> bool {
        let names = closed_in(hash, closings);
        !names.is_empty() && self.files().iter().all(|f| names.contains(f))
    }

    // Whether `l` is a line of it: run in a tree of the pool, in its feature's log.
    #[must_use]
    pub fn ran(&self, l: &Line) -> bool {
        let task = l.task.as_deref().unwrap_or_default();
        let number = self.feature.split('-').next().unwrap_or_default();
        self.tasks.iter().any(|t| t == task) && l.log.starts_with(number) && l.in_pool()
    }

    // Whether a commit of its work is among `commits`: one that closed it, or one of its own that changed more than the text of tasks. The commit
    // that filed it names it too.
    #[must_use]
    pub fn worked(&self, commits: &[Commit], closings: &Closings) -> bool {
        let own = |c: &&Commit| self.owns(&c.0, &c.1, closings);
        let mut own = commits.iter().filter(own);
        own.any(|c| built(c) || self.closed_by(&c.0, closings))
    }

    // The lines of its commits, by `lines` of each, those `out` names as taken out again left aside: the repair after it holds them anew.
    // PROCESS: GATE_TIME_ATTRIBUTED.size_beside_time
    #[must_use]
    pub fn lines(
        &self,
        commits: &[Commit],
        closings: &Closings,
        lines: &BTreeMap<String, Lines>,
        out: &TakenOut,
    ) -> Lines {
        let own = commits.iter().filter(|c| self.owns(&c.0, &c.1, closings));
        let own = out.standing(own.collect(), |c| &c.0, |c| built(c));
        own.into_iter()
            .filter_map(|c| lines.get(&c.0))
            .fold(Lines::default(), |sum, l| sum.plus(*l))
    }

    // Its commit, the newest of several, and the files of them all.
    #[must_use]
    pub fn change(&self, commits: &[Commit], closings: &Closings) -> (String, Vec<String>) {
        let (mut commit, mut files) = (String::new(), Vec::new());
        for c in commits.iter().filter(|c| self.owns(&c.0, &c.1, closings)) {
            if commit.is_empty() {
                commit.clone_from(&c.0);
            }
            files.extend(c.2.iter().cloned());
        }
        files.sort();
        files.dedup();
        (commit, files)
    }
}

// Whether `c` changed more than the text of tasks, as a filing does not.
fn built(c: &Commit) -> bool {
    c.2.iter().any(|f| !f.starts_with("specs/"))
}

// The commits that a revert on `rev` took out.
//
// # Errors
// Git's own words.
pub fn taken_out(common: &Path, rev: &str) -> Result<TakenOut, String> {
    Ok(TakenOut::read(&git(common, &[&ASK[..], &[rev]].concat())?))
}

// The commits on `rev` since `since` that closed tasks.
//
// # Errors
// Git's own words.
pub fn closings(common: &Path, (rev, since): (&str, &str)) -> Result<Closings, String> {
    let since = format!("--since={since}");
    let words = [
        "log",
        rev,
        "--no-merges",
        &since,
        "--no-renames",
        "--diff-filter=D",
        "--format=%x01%H",
        "--name-only",
        "--",
        "specs/open",
    ];
    let one = |(hash, _, files): Commit| {
        // a feature that closes takes along the tasks it had closed long before
        let open = files.iter().filter(|f| !f.contains("/closed/"));
        let names = open.filter_map(|f| f.rsplit('/').next().map(str::to_owned));
        (hash, names.collect())
    };
    let said = git(common, &words)?;
    Ok(parsed(&said).into_iter().map(one).collect())
}

// The branch that hand-ins stand on: `staging`, or `develop` where the clone has none.
#[must_use]
pub fn branch(common: &Path) -> String {
    let staged = git(
        common,
        &[
            "rev-parse",
            "-q",
            "--verify",
            karo_project::text("{branches.staging}^{commit}"),
        ],
    );
    if staged.is_ok() {
        karo_project::text("{branches.staging}")
    } else {
        karo_project::text("{branches.develop}")
    }
    .to_owned()
}

// The commits of the tasks `done` on `rev` since `since`, the newest first, merges left out. Git is asked for the files of these alone: of the
// 2,129 commits of 33 hours most were none of theirs, and to compare the files of each took git 2.8 processor seconds (measured 2026-12-26).
//
// # Errors
// Git's own words.
pub fn commits(
    common: &Path,
    (rev, since): (&str, &str),
    (done, closings): (&[Done], &Closings),
) -> Result<Vec<Commit>, String> {
    let since = format!("--since={since}");
    let all = git(
        common,
        &["log", rev, "--no-merges", &since, "--format=%h %s"],
    )?;
    let owners = Owners::of(done);
    let theirs = |l: &&str| {
        let commit = l.split_once(' ').unwrap_or_default();
        !owners.owning(commit, closings).is_empty()
    };
    let hashes = all
        .lines()
        .filter(theirs)
        .filter_map(|l| l.split(' ').next());
    let mut words = vec![
        "log",
        "--no-walk=unsorted",
        "--format=%x01%h %s",
        "--name-only",
    ];
    let own = words.len();
    words.extend(hashes);
    if words.len() == own {
        return Ok(Vec::new());
    }
    Ok(parsed(&git(common, &words)?))
}

// The commits of git's log `said`, each opened by the byte 1, its hash and a space.
#[must_use]
pub fn parsed(said: &str) -> Vec<Commit> {
    let one = |c: &str| {
        let (head, files) = c.split_once('\n').unwrap_or((c, ""));
        let (hash, subject) = head.split_once(' ').unwrap_or((head, ""));
        let files = files.lines().filter(|f| !f.is_empty()).map(str::to_owned);
        (hash.to_owned(), subject.to_owned(), files.collect())
    };
    said.split('\u{1}').skip(1).map(one).collect()
}

#[cfg(test)]
mod tests;
