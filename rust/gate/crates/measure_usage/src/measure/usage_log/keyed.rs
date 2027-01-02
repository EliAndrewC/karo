// WHAT AN API KEY PAID FOR (S3763): the one reading of which transcripts, and which part of each, a builder's launch on a key paid for. Two ask
// it: `lane_dispatch`'s `account/spend.rs`, for a key's dollars of the month, and [`read`] here, for a stretch's tokens, which
// `make week-usage` adds to the week's points, since a key's tokens raise no percentage.
//
// THE LAUNCHES: each line of the lane's own record (`karo_lane_facts::launched`) that has an `account`, and for a stretch also each start of
// [`BY_HAND`], which a launcher made by hand wrote until 2026-12-28. Login launches have no account; their times are read all the same.
//
// A LAUNCH'S TRANSCRIPT ([`transcript`]) is the first in its tree's folder begun within [`WITHIN_S`] after it, and its sub-agents' with it,
// billed to the same key. One that goes on with a session names it; a start by hand names none, and is given the session of its tree that was
// written to within [`WENT_ON_S`] after it ([`went_on`]). A session's every launch pays from its own start to the next one's, so nothing is
// paid for twice.
//
// KEPT BY THE HOUR: an hour's line of the usage log holds what keys paid for in it under [`FIELD`], where a builder on a key may have run in
// it: a transcript is deleted some ten days on. UNKNOWN IS NEVER 0: a launch whose transcript is not found is `lost` in each hour it may
// have run in, [`KEYED_H`] hours on, and there is no number over such an hour.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use karo_lane_facts::launched;
use serde_json::{json, Map, Value};

use super::super::events::ts;
use super::read::{written, Index};
use super::sources::{spent, Counts, HOUR, NAMES};
use super::utc_of;

// The longest a launch's session takes to write its first line.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts`
pub const WITHIN_S: f64 = 600.0;
// How many hours after a start on a key a builder may still run on it, where no transcript says.
// PROCESS: GUESS (few builders' tasks take over two hours)
pub const KEYED_H: f64 = 3.0;
// How soon after a start by hand the session it went on with is written to.
// PROCESS: GUESS (each start's first row stood within 20 seconds of it, of 243 on 2027-01-02)
const WENT_ON_S: f64 = 60.0;
// How long before a stretch a launch that still pays in it may have begun.
// PROCESS: GUESS (no builder's session of 2026-12 ran a day)
const LASTS_S: f64 = 24.0 * HOUR;
// The starts on a key that a launcher made by hand recorded, under the home directory: `<utc> <account> <tree>` a line.
pub const BY_HAND: &str = ".config/l7r/key-starts.log";
// What keys paid for in an hour, in its line of the usage log: `models`, each with its counts, and `lost`, the launches not found.
pub const FIELD: &str = "on_a_key";

// The part of a transcript that one launch paid for, by its records' times; the whole where neither end is given.
#[derive(Clone, Copy, Default)]
pub struct Span<'a> {
    pub from: Option<&'a str>,
    pub until: Option<&'a str>,
}

impl Span<'_> {
    // Whether a record of the time `at` is in it, whole seconds compared.
    #[must_use]
    pub fn holds(self, at: &str) -> bool {
        let whole = |t: &str| t.get(..19).unwrap_or_default().to_owned();
        let at = whole(at);
        self.from.is_none_or(|f| at >= whole(f)) && self.until.is_none_or(|u| at < whole(u))
    }
}

// When each transcript looked at begins, so that a reading of many launches opens none twice: a tree's folder holds hundreds, and each of its
// launches looks at them all.
#[derive(Default)]
pub struct Begun(RefCell<HashMap<PathBuf, Option<f64>>>);

impl Begun {
    fn of(&self, file: &Path) -> Option<f64> {
        let mut seen = self.0.borrow_mut();
        let one = seen.entry(file.to_path_buf());
        *one.or_insert_with(|| first_from(file, 0.0))
    }
}

// The launches recorded in the clone of `common`, and in the one beside it where two projects are worked: a key's budget is one for both.
// PROCESS: `POOL_TREES_KEPT_BUSY.two_projects_one_scheduler`
#[must_use]
pub fn launches(common: &Path, pair: Option<&karo_lane::pair::Pair>) -> String {
    let of = |common: &Path| std::fs::read_to_string(launched::path(common)).unwrap_or_default();
    let beside = pair.map_or_else(String::new, |p| of(p.beside(common)));
    format!("{}\n{beside}", of(common))
}

// The launches of [`launches`], each line that reads.
#[must_use]
pub fn rows(common: &Path) -> Vec<Value> {
    launches(common, karo_lane::pair::of(common).as_ref())
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// The starts of [`BY_HAND`] under `home`, as the lane's own record would have them.
pub(super) fn by_hand(home: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(home.join(BY_HAND)).unwrap_or_default();
    let row = |l: &str| {
        let mut words = l.split_whitespace();
        let (utc, account) = (words.next()?, words.next()?);
        ts(utc).ok()?;
        Some(json!({"utc": utc, "account": account, "tree": words.next().unwrap_or_default()}))
    };
    text.lines().filter_map(row).collect()
}

// The transcript of the launch `row`, and the part of it that launch paid for, `rows` holding the session's later ones; none where it is not
// found.
#[must_use]
pub fn part<'a>(
    rows: &'a [Value],
    (projects, begun): (&Path, &Begun),
    row: &'a Value,
) -> Option<(PathBuf, Span<'a>)> {
    let utc = row["utc"].as_str().unwrap_or_default();
    let session = session_in((projects, begun), row)?;
    let id = session.file_stem().unwrap_or_default().to_string_lossy();
    let later = rows.iter().filter(|r| r["session"] == id.as_ref());
    let later = later.filter_map(|r| r["utc"].as_str());
    let span = Span {
        from: row["session"].as_str().map(|_| utc),
        until: later.filter(|u| *u > utc).min(),
    };
    Some((session, span))
}

// The transcript of the launch `row`: the session it resumed, else the one it began ([`transcript`]).
#[must_use]
pub fn session_of(projects: &Path, row: &Value) -> Option<PathBuf> {
    session_in((projects, &Begun::default()), row)
}

fn session_in((projects, begun): (&Path, &Begun), row: &Value) -> Option<PathBuf> {
    let tree = row["tree"].as_str().unwrap_or_default();
    let Some(id) = row["session"].as_str() else {
        let utc = row["utc"].as_str().unwrap_or_default();
        return begun_by((projects, begun), tree, utc);
    };
    let file = folder(projects, tree).join(format!("{id}.jsonl"));
    file.is_file().then_some(file)
}

// The directory of `projects` that holds the transcripts of the sessions started in `tree`.
fn folder(projects: &Path, tree: &str) -> PathBuf {
    projects.join(tree.replace(['/', '.'], "-"))
}

// The transcripts of the sessions started in `tree`.
fn started_in(projects: &Path, tree: &str) -> impl Iterator<Item = PathBuf> {
    let entries = std::fs::read_dir(folder(projects, tree));
    let paths = entries.into_iter().flatten().flatten().map(|e| e.path());
    paths.filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
}

// The session transcript of a launch into `tree` at `utc` under `projects` (this file's header); none where none is found.
#[must_use]
pub fn transcript(projects: &Path, tree: &str, utc: &str) -> Option<PathBuf> {
    begun_by((projects, &Begun::default()), tree, utc)
}

fn begun_by((projects, begun): (&Path, &Begun), tree: &str, utc: &str) -> Option<PathBuf> {
    let t0 = karo_os::iso::epoch(utc);
    started_in(projects, tree)
        .filter_map(|p| begun.of(&p).map(|at| (at, p)))
        .filter(|(at, _)| *at >= t0 && *at <= t0 + WITHIN_S)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
}

// The session that a start by hand into `tree` at `utc`, with no transcript begun by it, went on with: its id.
fn went_on(projects: &Path, tree: &str, utc: &str) -> Option<String> {
    let t0 = karo_os::iso::epoch(utc);
    started_in(projects, tree)
        .filter(|p| written(p) >= t0)
        .filter_map(|p| first_from(&p, t0).map(|at| (at, p)))
        .filter(|(at, _)| *at <= t0 + WENT_ON_S)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| {
            p.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
}

// The epoch second of the first timestamp in the transcript `file` that is at `from` or after (its fraction dropped); none where none reads.
fn first_from(file: &Path, from: f64) -> Option<f64> {
    use std::io::BufRead as _;
    let f = std::fs::File::open(file).ok()?;
    std::io::BufReader::new(f)
        .lines()
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .find_map(|v| {
            let t = v["timestamp"].as_str()?;
            let whole = format!("{}Z", t.get(..19)?);
            Some(karo_os::iso::epoch(&whole)).filter(|e| *e > 0.0 && *e >= from)
        })
}

// The session transcript `session` and its sub-agents' (`<session without .jsonl>/subagents/*.jsonl`), sorted.
#[must_use]
pub fn files(session: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(session.with_extension("").join("subagents"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    all.sort();
    all.insert(0, session.to_path_buf());
    all
}

// What keys paid for in a stretch.
#[derive(Default)]
pub struct Paid {
    // Each message: when, its model and its counts.
    messages: Vec<(f64, String, Counts)>,
    // Each launch on a key that may have run in the stretch: when, and its words where its transcript is not found.
    launches: Vec<(f64, Option<String>)>,
}

// That of the stretch `lo` to `hi`, in the clone of `common`, the transcripts under `projects`, the user's own first
// ([`super::folders::projects`]).
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn read((common, projects): (&Path, &[PathBuf]), (lo, hi): (f64, f64)) -> Paid {
    let when = |r: &Value| r["utc"].as_str().and_then(|u| ts(u).ok());
    let near = |r: &Value| when(r).filter(|at| *at >= lo - LASTS_S && *at < hi);
    let begun = Begun::default();
    let mut rows = rows(common);
    // `<home>/.claude/projects`
    let home = projects.first().and_then(|p| p.ancestors().nth(2));
    for mut row in home.map(by_hand).unwrap_or_default() {
        if near(&row).is_none() {
            continue;
        }
        if projects
            .iter()
            .all(|p| session_in((p, &begun), &row).is_none())
        {
            let (tree, utc) = (row["tree"].as_str(), row["utc"].as_str());
            let (tree, utc) = (tree.unwrap_or_default(), utc.unwrap_or_default());
            if let Some(id) = projects.iter().find_map(|p| went_on(p, tree, utc)) {
                row["session"] = id.into();
            }
        }
        rows.push(row);
    }
    let mut out = Paid::default();
    // by transcript, since two launches may name one
    let mut parts: BTreeMap<PathBuf, Vec<Span>> = BTreeMap::new();
    for row in rows.iter().filter(|r| r["account"].is_string()) {
        let Some(at) = near(row) else { continue };
        let found = projects.iter().find_map(|p| part(&rows, (p, &begun), row));
        let lost = found.is_none().then(|| {
            let of = |k: &str| row[k].as_str().unwrap_or_default();
            format!("{} on {}'s key in {}", of("utc"), of("account"), of("tree"))
        });
        out.launches.push((at, lost));
        if let Some((session, span)) = found {
            parts.entry(session).or_default().push(span);
        }
    }
    for (session, spans) in parts {
        let mut of = files(&session);
        of.retain(|f| written(f) >= lo);
        for m in spent(&Index::read(of)) {
            let at = utc_of(m.at);
            if m.at >= lo && m.at < hi && spans.iter().any(|s| s.holds(&at)) {
                out.messages.push((m.at, m.model, m.counts));
            }
        }
    }
    out
}

impl Paid {
    // That of the clock hour that began at `hour`, as its line keeps it under [`FIELD`]; none where no builder on a key may have run in it.
    #[must_use]
    pub fn of_hour(&self, hour: f64) -> Option<Value> {
        self.of_hour_from(hour, hour)
    }

    // That of the part of it from `lo` on.
    pub(super) fn of_hour_from(&self, hour: f64, lo: f64) -> Option<Value> {
        let within = |at: f64, before: f64| at >= hour - before && at < hour + HOUR;
        let near = self.launches.iter();
        let near: Vec<_> = near.filter(|l| within(l.0, KEYED_H * HOUR)).collect();
        let mut models: BTreeMap<&str, Counts> = BTreeMap::new();
        for (_, model, counts) in self
            .messages
            .iter()
            .filter(|m| within(m.0, 0.0) && m.0 >= lo)
        {
            let sum = models.entry(model).or_default();
            for (s, n) in sum.iter_mut().zip(counts) {
                *s += n;
            }
        }
        if near.is_empty() && models.is_empty() {
            return None;
        }
        let named = |c: &Counts| -> Map<String, Value> {
            let each = NAMES.iter().zip(c);
            each.map(|(k, n)| ((*k).to_owned(), json!(n))).collect()
        };
        let models = models
            .iter()
            .map(|(m, c)| ((*m).to_owned(), named(c).into()));
        let models: Map<String, Value> = models.collect();
        let lost: Vec<&String> = near.iter().filter_map(|l| l.1.as_ref()).collect();
        Some(json!({"models": models, "lost": lost}))
    }
}

#[cfg(test)]
mod tests;
