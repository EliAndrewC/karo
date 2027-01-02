// THE BUILD LINES of the event logs (`karo-events/*.jsonl`), read once a look: what each build compiled and why, each wait for a place at the
// compiler, each tool built and each test run.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_lane_facts::machine_load::ran::{head, stretch};
use serde::Deserialize;
use serde_json::Value;

// How far before the last look a line is still read: a task finished since may have begun before it, and whether a crate had been compiled
// elsewhere is asked of the day before.
// PROCESS: GUESS
pub const BACK_S: f64 = 86_400.0;

// One line of the Rust builds: the log it stands in, whose name opens with the feature's, its start and end, and the fields a figure is read
// from. The rest of a line is passed over unkept: of 30 MB of these lines, 22 were a test run's `only` (measured 2026-12-26).
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Line {
    #[serde(skip)]
    pub log: String,
    #[serde(skip)]
    pub from: f64,
    #[serde(skip)]
    pub to: f64,
    t0: String,
    t1: String,
    src: String,
    step: String,
    // what ran: a tool's binary, or the cargo a script called
    pub name: String,
    clone: String,
    pub make: Option<String>,
    // the process that ran it
    pub run: Option<u64>,
    pub task: Option<String>,
    // the session that ran it
    pub sid: Option<String>,
    pub code: Option<i64>,
    // the real `git` its tests started, on the `test` line of a run that counted them
    pub git_starts: Option<u64>,
    // the processor seconds it took, its children's too
    pub cpu: Option<f64>,
    // the bytes they wrote to a disk
    pub wrote: Option<f64>,
    pub rebuilt: Vec<String>,
    // why it was built: a tool's line holds one reason in words, a build's a list of them
    wide: Value,
    // why no kept build of the tool ran
    kept_why: Option<String>,
    units: Vec<Unit>,
    // the directories of the crates it was asked for
    crates: Vec<String>,
    // the fault planted on purpose that the run of tests was to catch, as its builder named it
    pub planted: Option<String>,
    // the tests it was asked for by name, kept of a `make rust-test` alone: the other runs' are long
    only: Option<String>,
}

// A crate that a build compiled.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Unit {
    #[serde(rename = "crate")]
    pub name: String,
    kind: String,
    pub profile: String,
    features: Vec<String>,
    content: Option<String>,
    // cargo's own hash of it, which its version, profile and features are in, and its text is not
    unit: Option<String>,
    secs: Option<f64>,
    // the shared compiler cache had it, so nothing was compiled
    served: bool,
    pub why: Option<String>,
}

// A crate as it was compiled: the crate, its kind, its profile, its features and its text.
pub type Built<'a> = (&'a str, &'a str, &'a str, &'a [String], Option<&'a str>);

// What a crate was made from: the crate, its kind and its text.
pub type Text<'a> = (&'a str, &'a str, Option<&'a str>);

impl Unit {
    #[must_use]
    pub fn text(&self) -> Text<'_> {
        (&self.name, &self.kind, self.content())
    }

    // Whether it is the crate's tests, which stand on more than the crate does.
    #[must_use]
    pub fn tests(&self) -> bool {
        self.kind.starts_with("test")
    }

    // Whether it is a crate's library.
    #[must_use]
    pub fn library(&self) -> bool {
        self.kind.starts_with("lib")
    }

    #[must_use]
    pub fn built(&self) -> Built<'_> {
        let (name, kind) = (&self.name, &self.kind);
        (name, kind, &self.profile, &self.features, self.content())
    }

    // The crate, its kind and its profile: what its builds are compared by.
    #[must_use]
    pub fn sort(&self) -> (&str, &str, &str) {
        (&self.name, &self.kind, &self.profile)
    }

    // Its text's hash.
    #[must_use]
    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }

    // Whether `self` and `e` are one outside crate at one version and setting: their lines hold no text, so cargo's hash tells it. A crate of
    // ours has its text there, or no hash.
    #[must_use]
    pub fn same_outside(&self, e: &Self) -> bool {
        self.content.is_none() && self.unit.is_some() && self.unit == e.unit
    }

    // The seconds it was compiled in: none where the shared cache served it.
    #[must_use]
    pub fn compiled(&self) -> Option<f64> {
        self.secs().filter(|_| !self.served)
    }

    fn secs(&self) -> Option<f64> {
        self.secs.filter(|s| *s > 0.0)
    }
}

impl Line {
    #[must_use]
    pub fn is(&self, step: &str) -> bool {
        self.step == step
    }

    // Whether it compiled, tested or waited for its turn to.
    #[must_use]
    pub fn built(&self) -> bool {
        self.src == "rust" && STEPS.contains(&self.step.as_str())
    }

    // Whether `make builder-checks` ran it.
    #[must_use]
    pub fn in_checks(&self) -> bool {
        self.make.as_deref() == Some(CHECKS)
    }

    // Whether it is a hand-in's last line, whose code says whether it was taken.
    #[must_use]
    pub fn hands_in(&self) -> bool {
        self.src == HAND_IN && self.is("end")
    }

    #[must_use]
    pub fn took(&self) -> f64 {
        (self.to - self.from).max(0.0)
    }

    // Whether it was run in a tree of the pool: `b<n>`, or `light<n>`.
    #[must_use]
    pub fn in_pool(&self) -> bool {
        let tree = self
            .clone
            .rsplit_once("/.worktrees/")
            .map_or("", |(_, t)| t);
        let number = tree
            .strip_prefix("light")
            .or_else(|| tree.strip_prefix('b'));
        number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    }

    // The file whose newer text had a tool built again, where that was the reason.
    #[must_use]
    pub fn newer(&self) -> Option<&str> {
        self.wide.as_str()?.strip_prefix("newer: ")
    }

    // Whether the launcher found that the task had not changed the tool, and was given no reason to build it: a changed library that the tool only
    // stands on is no such change. The words are those of `tools_unchanged_why` in `scripts/hooks/lib/tool-command.sh`.
    #[must_use]
    pub fn unchanged(&self) -> bool {
        let why = self.kept_why.as_deref();
        why.is_some_and(|w| w.ends_with(" (tool unchanged)"))
    }

    // Whether the launcher found the same and was given a reason: its builder's `OWN_BUILD_OK=`, or that `develop` did not hold the command yet.
    #[must_use]
    pub fn given_reason(&self) -> bool {
        let why = self.kept_why.as_deref();
        why.is_some_and(|w| w.contains(" (tool unchanged, built for: "))
    }

    // Whether it built a tool: a call that found it as it should be compiled nothing.
    #[must_use]
    pub fn makes_tool(&self) -> bool {
        self.is("tool-build") && !self.rebuilt.is_empty()
    }

    // Why a tool was built, in the launcher's words: why no kept build ran, and what was not as it should be.
    #[must_use]
    pub fn tool_why(&self) -> String {
        let why = [self.kept_why.as_deref(), self.wide.as_str()];
        why.into_iter().flatten().collect::<Vec<_>>().join("; ")
    }

    // Whether promotion's own test of `staging` ran it.
    #[must_use]
    pub fn in_promotion(&self) -> bool {
        self.make.as_deref() == Some("check-tier")
    }

    // Whether it is of one of `runs`.
    #[must_use]
    pub fn in_runs(&self, runs: &BTreeSet<u64>) -> bool {
        self.run.is_some_and(|r| runs.contains(&r))
    }

    // The crates and the tests that a run of tests by name was asked for.
    #[must_use]
    pub fn trial_words(&self) -> Option<(&[String], &str)> {
        let only = self.only.as_deref().filter(|o| !o.trim().is_empty())?;
        self.is("test").then_some((&self.crates, only))
    }

    // The file of its tree that `u` was made again for, where that was the reason. Cargo names one that a crate includes by steps up: `a/../b`.
    #[must_use]
    pub fn remade_for(&self, u: &Unit) -> Option<String> {
        let path = u.why.as_deref()?.strip_prefix("file ")?;
        let mut steps = Vec::new();
        for step in path
            .strip_prefix(self.tree())?
            .strip_prefix('/')?
            .split('/')
        {
            if step == ".." {
                steps.pop();
            } else {
                steps.push(step);
            }
        }
        Some(steps.join("/"))
    }

    // Whether it was asked for the crate of the directory `krate` alone.
    #[must_use]
    pub fn of_one(&self, krate: &str) -> bool {
        self.crates == [krate]
    }

    // The directories of the crates it was asked for, each with its slash.
    #[must_use]
    pub fn asked(&self) -> Vec<String> {
        self.crates.iter().map(|c| format!("{c}/")).collect()
    }

    // When it began, as it is written.
    #[must_use]
    pub fn began(&self) -> &str {
        &self.t0
    }

    // Every crate it names, those with no seconds too.
    pub fn every(&self) -> impl Iterator<Item = &Unit> {
        self.units.iter()
    }

    // The tree it ran in.
    #[must_use]
    pub fn tree(&self) -> &str {
        &self.clone
    }

    // Whether it compiled the tests for a coverage run: into a build directory of its own, each crate of ours made otherwise than a build does.
    #[must_use]
    pub fn covers(&self) -> bool {
        self.is(COVER)
    }

    // Whether it made crates in its tree's build directory: a tool that a builder builds makes its libraries there too.
    #[must_use]
    pub fn makes(&self) -> bool {
        self.is("build") || self.is("tool-build")
    }

    // Each library it made whose text it tells, and that text's hash. A unit of tests tells none: the hash is of the whole crate, its tests
    // too, and a change of those alone makes no library again.
    pub fn texts(&self) -> impl Iterator<Item = (&str, &str)> {
        let units = self.units.iter().filter(|u| u.library());
        units.filter_map(|u| Some((u.name.as_str(), u.content()?)))
    }

    // The crates it compiled, each with its seconds: none that the shared cache served.
    pub fn compiled(&self) -> impl Iterator<Item = (&Unit, f64)> {
        self.units().filter(|(u, _)| !u.served)
    }

    // The crates it made, compiled or served, each with its seconds.
    pub fn units(&self) -> impl Iterator<Item = (&Unit, f64)> {
        let timed = |u| Some((u, Unit::secs(u)?));
        self.units.iter().filter_map(timed)
    }
}

// Whether a log stands there to be read.
#[must_use]
pub fn readable(common: &Path) -> bool {
    let dir = std::fs::read_dir(common.join("karo-events"));
    let mut files = dir.into_iter().flatten().flatten().map(|f| f.path());
    files.any(|f| f.extension().is_some_and(|e| e == "jsonl") && std::fs::File::open(f).is_ok())
}

// The steps a figure is read from.
const STEPS: [&str; 5] = ["build", "check", "test", "slot-wait", "tool-build"];
// The compile for a coverage run, which a figure is read from only where it is asked for ([`read_compiles`]).
const COVER: &str = "cover-build";
// The target of a builder's checks, and the source that a hand-in's lines name.
const CHECKS: &str = "builder-checks";
const HAND_IN: &str = "hand-in";
// The target that runs tests by name.
const BY_NAME: &str = "rust-test";

// The steps that tell what was compiled, whatever `make` asked for them.
const COMPILES: [&str; 3] = ["build", "tool-build", COVER];

// Whether `line` may be one that a figure is read from, begun at `day` or later, told by its text: one of [`STEPS`], any other step of
// `make builder-checks` but the word on a slot, which is said beside the wait itself, or a hand-in's end; where `compiles`, one of [`COMPILES`] and no other.
fn wanted(line: &[u8], (day, compiles): (&str, bool)) -> bool {
    let head = head(line);
    // each of [`COMPILES`] ends so: of nineteen lines in twenty no more is asked (S3613)
    if compiles && !head.contains("build\"") {
        return false;
    }
    let after = |key: &str| head.split_once(key).map(|(_, rest)| rest);
    let word = |key: &str| after(key).and_then(|r| r.split('"').next());
    // no more is looked for in a line that names no step, as most do not: asked by `contains`, which is the quick one over a short text
    let step = head.contains("\"step\":\"").then(|| word("\"step\":\""));
    let Some(step) = step.flatten() else {
        return false;
    };
    let src = word("\"src\":\"");
    let its = if compiles {
        src == Some("rust") && COMPILES.contains(&step)
    } else {
        src == Some("rust") && STEPS.contains(&step)
            || word("\"make\":\"") == Some(CHECKS) && step != "slot-tell"
            || (src, step) == (Some(HAND_IN), "end")
    };
    its && after("\"t0\":\"").is_some_and(|r| r >= day.trim_end_matches('Z'))
}

// The lines of `at` that began from `since` to `until`, added to `out`.
fn one(
    at: &Path,
    (since, until): (f64, f64),
    compiles: bool,
    out: &mut Vec<Line>,
) -> std::io::Result<()> {
    let day = super::utc(since);
    let log = at.file_name().unwrap_or_default().to_string_lossy();
    stretch(at, (since, until), &mut |line| {
        if !wanted(line, (&day, compiles)) {
            return;
        }
        // asked once of the whole line whether it is good text, not of each of its some hundred words (S3668)
        let text = std::str::from_utf8(line).unwrap_or_default();
        let Ok(mut l) = serde_json::from_str::<Line>(text) else {
            return;
        };
        if let (Some(from), Some(to)) = (karo_os::iso::parse(&l.t0), karo_os::iso::parse(&l.t1)) {
            if since <= from && from < until {
                if l.make.as_deref() != Some(BY_NAME) {
                    l.only = None;
                }
                (l.log, l.from, l.to) = (log.clone().into_owned(), from, to);
                out.push(l);
            }
        }
    })
}

// The logs of `common` written to since `since`.
#[must_use]
pub fn logs(common: &Path, since: f64) -> Vec<PathBuf> {
    let dir = std::fs::read_dir(common.join("karo-events"));
    let mut out = Vec::new();
    for file in dir.into_iter().flatten().flatten() {
        let at = file.path();
        let moved = file.metadata().and_then(|m| m.modified()).ok();
        let old = moved.is_none_or(|t| {
            t.duration_since(std::time::SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64()
                < since
        });
        if !old && at.extension().is_some_and(|e| e == "jsonl") {
            out.push(at);
        }
    }
    out
}

// The lines of `common` that began from `since` to `until`, the oldest first. A log untouched since then is not opened, one touched is read
// from [`start`] on, and a line of anything else is passed over by its text, unread: the logs hold over a gigabyte.
#[must_use]
pub fn read(common: &Path, span: (f64, f64)) -> Vec<Line> {
    all(common, span, false)
}

// The builds alone, and each compile for a coverage run, whatever `make` asked for it: the tests' lines and the waits' are four in five of
// those that [`read`] parses.
#[must_use]
pub fn read_compiles(common: &Path, span: (f64, f64)) -> Vec<Line> {
    all(common, span, true)
}

fn all(common: &Path, (since, until): (f64, f64), cover: bool) -> Vec<Line> {
    let mut out = Vec::new();
    for at in logs(common, since) {
        // a log that cannot be opened, or read on, gives what was read of it
        let _ = one(&at, (since, until), cover, &mut out);
    }
    out.sort_by(|a, b| a.from.total_cmp(&b.from));
    out
}

#[cfg(test)]
mod tests;
