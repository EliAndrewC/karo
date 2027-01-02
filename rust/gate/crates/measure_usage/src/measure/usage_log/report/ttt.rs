// `make ttt SINCE=<utc> [UNTIL=<utc>]`: THE report of what the tasks finished in a stretch took in time, turns and tokens, laid out the same
// way each time (S2888), as the GM approved it on 2026-12-29.
//
// THE TABLE: the 10th percentile, the middle, the 90th and the greatest, each row ranked by itself. Turns and tokens are the usage
// log's, by the same [`super::read`] that `make task-time-turns-and-tokens` prints; so is the time of a task whose transcripts are gone. The
// time of every other, and the rest, come from the builders' transcripts, their logged steps ([`steps`]) and the tasks' commits.
//
// FOUR TASKS TOLD: those of the 10th percentile, the middle and the 90th by time, and the slowest, each from start to end ([`story`], [`told`]).
//
// THE REPORT IS A PAGE ([`page`]). THE SCREEN GETS ITS LINK and a line a task (the GM, 2026-12-30, S3108: "you won't need to dump the contents
// into the terminal"), and the short lists ([`short`]) where they are asked for. The page holds every stretch's rows, what ran beside it, the machine and what its commands answered. No row
// is an "other": what is left past the last row, under [`REST`] of its stretch, is named in one line. Under each, the answers to question 13
// of `docs/process/question-lists/speed-ups.md`.
//
// NEEDLESS COMPILES have rows of their own only where there is one, and so have those of a crate again since a library under it had changed,
// which are none (S3106).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::super::events::{fixed, ts};
use super::super::super::reply;
use super::super::super::shared::{iso_of, since_of, ticked};
use super::super::beside::{each, ended};
use super::super::phases::{each_of, Logged};
use super::super::read::{agents_alone, session, Agent, Call, Head, Index};
use super::super::{log_of, secs};
use super::token_spend::of_a_point;
use super::{
    common_of, float, id_key, key_of, millions, percentiles, read, weigh, Known, Row, Task, BACK_S,
};
use crate::Reply;
use brief::Briefs;
use calls::Kind;
use karo_gate_core::measure::sized;
use karo_gate_core::record::args::{parse_with, Spec};
use karo_lane_facts::machine_load::{processor, ran::merged};
use karo_lane_facts::transcripts::life;
use karo_os::iso;
use names::Waits;
pub(super) use names::{ending, gap, starting, GAP_S};
pub(super) use overlap::{together, OVERLAP};
pub(super) use repair::{repairs, Repaired};
pub use steps::Again;
use steps::{Built, Steps};
use story::{Answers, Stretch};
use told::{began, by_turn, cut_off, headed, tell, tested};
use words::{pair, put, said, several, Files};

mod brief;
mod calls;
mod covers;
mod given;
mod look;
mod machine;
mod names;
mod overlap;
pub(super) mod page;
mod parts;
mod places;
mod repair;
pub mod repeats;
mod script;
mod short;
mod sides;
mod steps;
mod story;
mod text;
mod told;
mod whole;
mod why;
mod words;

// The share of a stretch that its last rows, named in one line, stay under; and that a told task's own clock may differ from the log's by.
// PROCESS: GUESS (the GM, 2026-12-29: no row for the rest above 5%)
pub(super) const REST: f64 = 0.05;

// The seconds from which a gap that nothing tells has a bullet of its own.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
pub(super) const GAP: f64 = 1.0;

// From how many tasks on they are told by rank. Of fewer each is told, by its number (the GM, 2026-12-30, S3105: "in cases where we have fewer than
// 4 things, the TTT report ... shouldn't show the same data in multiple columns").
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const FEW: usize = 4;

// Each task's crates touched, its lines of code, of tests and of all else, and its files of code and of tests, none where its commits are not found (`karo_gate_pace`'s `sizes`).
pub type Sizes<'a> = &'a (dyn Fn(&Path, &str, &[(String, Vec<String>)]) -> Result<Vec<Option<[usize; 6]>>, String>
         + Sync);

// What each build since the first time and until the second compiled again, by the shared logs and by those kept in the folder named, if any
// (`karo_gate_pace`'s `recompiled`).
pub type Recompiled<'a> =
    &'a (dyn Fn(&Path, Option<&Path>, (f64, f64)) -> Result<Again, String> + Sync);

// What this report asks of `karo_gate_pace`, which it is not built on: a change there would compile seventeen crates more.
#[derive(Clone, Copy)]
pub struct Asked<'a> {
    pub sizes: Sizes<'a>,
    pub again: Recompiled<'a>,
}

// One of a task's builders, told.
struct Builder {
    // from its brief on, `ready` seconds before its first word
    span: (f64, f64),
    ready: f64,
    agent: Agent,
    told: Vec<Stretch>,
    // What the list of its turns calls a script that it ran ([`script::names`]).
    scripts: HashMap<String, String>,
}

struct Whole<'a> {
    task: &'a Task,
    // What the report calls it ([`called`]), and its title.
    name: String,
    // The title of each of its tasks, whole, as its file has it.
    titles: Vec<String>,
    // Whether it is itself a measurement, by its file: scripts of the builder's own are then the work.
    measures: bool,
    // The turns of the agents under its builders: its reviewers', mostly.
    others: usize,
    // Its coverage runs, where more than it owes (`covers`).
    covers: Option<usize>,
    points: Option<f64>,
    size: Option<[usize; 6]>,
    builders: Vec<Builder>,
    built: Built,
    // Its transcripts.
    files: Vec<PathBuf>,
}

fn whole_number(n: usize) -> f64 {
    i64::try_from(n).map_or(0.0, float)
}

fn count(n: u64) -> f64 {
    i64::try_from(n).map_or(0.0, float)
}

// Seconds as a reader says them; under a minute to the tenth. The 0 added takes the sign off -0, which is what a sum of nothing is.
pub(super) fn clock(s: f64) -> String {
    let s = s + 0.0;
    if s < 59.95 {
        return format!("{} s", fixed(s, 1));
    }
    let whole = fixed(s, 0).parse::<u64>().unwrap_or(0);
    let (h, m, s) = (whole / 3600, whole % 3600 / 60, whole % 60);
    if h > 0 {
        format!("{h} h {m} min")
    } else {
        format!("{m} min {s} s")
    }
}

impl Whole<'_> {
    fn in_kind(&self, kinds: &[Kind]) -> f64 {
        let told = self.builders.iter().flat_map(|b| &b.told);
        told.filter(|s| kinds.contains(&s.kind))
            .map(Stretch::secs)
            // a sum of none is -0
            .fold(0.0, |sum, s| sum + s)
    }

    fn minutes(&self, category: &str) -> f64 {
        self.task.sum.by.get(category).copied().unwrap_or(0.0) * 60.0
    }

    // Its builders' own clocks, added up, each from its brief on.
    fn clocks(&self) -> f64 {
        self.builders.iter().map(|b| b.span.1 - b.span.0).sum()
    }

    // Those from each one's first word on, as the usage log has them.
    fn worked(&self) -> f64 {
        self.clocks() - self.builders.iter().map(|b| b.ready).sum::<f64>()
    }

    // THE time the report tells, ranks and lists it by: its builders' clocks, which its bullets come to, the usage log's where no transcript
    // of theirs is found. One task told with two times was the fault of S3059.
    fn secs(&self) -> f64 {
        if self.builders.is_empty() {
            self.task.sum.at_work() * 60.0
        } else {
            self.clocks()
        }
    }

    // The seconds its builders worked that the usage log lacks: none where they fit in what it holds, the time between two builders aside.
    fn lost(&self) -> Option<f64> {
        let logged = self.task.sum.minutes * 60.0 - self.minutes(super::super::parts::BETWEEN);
        let lost = self.worked() - logged;
        Some(lost).filter(|l| *l > REST * self.worked())
    }

    // Its turns and those of the agents under its builders, the ones that its steps come to first; the usage log's where no transcript is found.
    fn turns(&self) -> usize {
        if self.builders.is_empty() {
            return usize::try_from(self.task.sum.turns).unwrap_or(0);
        }
        self.own_turns() + self.others
    }

    fn own_turns(&self) -> usize {
        let told = self.builders.iter().flat_map(|b| &b.told);
        told.map(|s| s.turns).sum()
    }
}

// A row of the table: its key, how its values are written, and each task's.
type Column<'a> = (
    &'a str,
    fn(f64) -> String,
    &'a dyn Fn(&Whole) -> Option<f64>,
);

fn plain(x: f64) -> String {
    fixed(x, 0)
}

// The cells of the table by the key of their row, of a few tasks one for each in the order of `all`, the times written by `clock`. A row where
// nothing happened for any of them is none.
fn cells(all: &[Whole], clock: fn(f64) -> String) -> Value {
    let told = |w: &Whole, x: f64| (!w.builders.is_empty()).then_some(x);
    let size = |w: &Whole, n: usize| w.size.map(|s| whole_number(s[n]));
    let hundredth = |x: f64| fixed(x, 2);
    let built = |f: fn(&Built) -> u64| move |w: &Whole| told(w, count(f(&w.built)));
    let (compiles, crates) = (built(|b| b.made.compiles), built(|b| b.crates));
    let (failed, unfinished) = (built(|b| b.made.failed), built(|b| b.unfinished));
    let (fetched, tests) = (built(|b| b.fetched), built(|b| b.made.tests));
    let (again, missed) = (built(|b| b.again.0), built(|b| b.missed.0));
    let under = built(|b| b.under.0);
    let took = |f: fn(&Built) -> f64| move |w: &Whole| told(w, f(&w.built));
    let (again_s, missed_s) = (took(|b| b.again.1), took(|b| b.missed.1));
    let under_s = took(|b| b.under.1);
    let (tools, tools_s) = (built(|b| b.tools), took(|b| b.tools_s));
    let columns: [Column; 28] = [
        ("time", clock, &|w| Some(w.secs())),
        ("turns", plain, &|w| Some(whole_number(w.turns()))),
        ("tokens", hundredth, &|w| {
            Some(float(w.task.sum.tokens) / 1e6)
        }),
        ("points", hundredth, &|w| w.points),
        ("compiles", plain, &compiles),
        ("failed", plain, &failed),
        ("compiling", clock, &|w| Some(w.minutes(super::COMPILE))),
        ("slot", clock, &|w| {
            Some(w.minutes("waiting on a build slot"))
        }),
        ("crates", plain, &crates),
        ("unfinished", plain, &unfinished),
        ("fetched", plain, &fetched),
        ("tools", plain, &tools),
        ("tools_s", clock, &tools_s),
        ("changed", plain, &|w| size(w, 0)),
        ("tests", plain, &tests),
        ("handing_in", clock, &|w| {
            told(w, w.in_kind(&[Kind::HandIn]))
        }),
        ("reading", clock, &|w| {
            told(w, w.in_kind(&[Kind::Read, Kind::Write]))
        }),
        ("code", plain, &|w| size(w, 1)),
        ("test_lines", plain, &|w| size(w, 2)),
        ("other_lines", plain, &|w| size(w, 3)),
        ("code_files", plain, &|w| size(w, 4)),
        ("test_files", plain, &|w| size(w, 5)),
        ("under", plain, &under),
        ("under_s", clock, &under_s),
        ("again", plain, &again),
        ("again_s", clock, &again_s),
        ("missed", plain, &missed),
        ("missed_s", clock, &missed_s),
    ];
    let mut out = json!({});
    for (name, said, of) in columns {
        let mut each: Vec<f64> = all.iter().filter_map(of).collect();
        each.sort_by(f64::total_cmp);
        let none = each.last().is_none_or(|most| *most <= 0.0);
        if none {
            continue;
        }
        if all.len() < FEW {
            let own = |w: &Whole| of(w).map_or_else(|| "-".to_owned(), said);
            out[name] = all.iter().map(own).collect();
            continue;
        }
        let at = |tenths: usize| {
            let rank = (each.len() * tenths).div_ceil(10).saturating_sub(1);
            said(each[rank])
        };
        out[name] = json!([at(1), at(5), at(9), at(10)]);
    }
    out
}

// The answers in the transcripts `files`, for the told tasks alone: they are most of a transcript.
fn answers<'a>(files: impl Iterator<Item = &'a PathBuf>) -> Answers {
    let mut out = HashMap::new();
    for text in files.filter_map(|f| std::fs::read_to_string(f).ok()) {
        let rows = text.lines().filter(|l| l.contains("\"tool_result\""));
        for content in rows.map(|l| super::super::read::rows::whole(l.as_bytes())) {
            let blocks = content.as_array().into_iter().flatten();
            for b in blocks.filter(|b| b["type"] == "tool_result") {
                let id = b["tool_use_id"].as_str().unwrap_or_default().to_owned();
                let said = super::super::read::result_text(b);
                out.insert(id, (said, b["is_error"] == true));
            }
        }
    }
    out
}

// What the task `w` took, as fields: the usage log's, its builds', and the machine's while its builders worked.
fn totals(w: &Whole, machine: &machine::Machine) -> Value {
    let (sum, b) = (&w.task.sum, &w.built);
    let mut out = json!({"turns": w.turns(), "own": w.own_turns(), "others": w.others, "tokens": millions(float(sum.tokens)),
        "points": w.points.map(|p| fixed(p, 2)), "built": null, "machine": null});
    // none is known of a task whose builder is not found
    if let (Some(first), Some(last)) = (w.builders.first(), w.builders.last()) {
        out["built"] = json!({"compiles": b.made.compiles, "failed": b.made.failed, "crates": b.crates, "unfinished": b.unfinished,
            "fetched": b.fetched, "tests": b.made.tests, "tools": b.tools, "tools_s": clock(b.tools_s), "tool_crates": b.tool_crates});
        let spans: Vec<(f64, f64)> = w.builders.iter().map(|b| b.span).collect();
        out["machine"] = machine.told((first.span.0, last.span.1), &spans);
    }
    out
}

// What a log's `line` holds under `key`, written `"key":`, found without parsing it: the search ends there, near the line's start, where one
// for a word it does not hold would read all of it.
fn held<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    // a hook's line opens with its time and a step's with what it is of: of most, one look at each field tells (S3653)
    let near = line
        .strip_prefix('{')
        .map(|l| match l.strip_prefix("\"t\":\"") {
            Some(l) => l.split_once("\",").map_or(l, |(_, l)| l),
            None => l,
        });
    let rest = match near.and_then(|l| l.strip_prefix(key)) {
        Some(rest) => rest,
        None => line.split_once(key)?.1,
    };
    rest.trim_start().strip_prefix('"')?.split('"').next()
}

// Whether an id, as the log writes it, may be of one of the tasks `done`: asked by the id alone, its feature left to [`read`].
fn of_any(done: &[(String, String)]) -> impl Fn(&str) -> bool {
    let ids: BTreeSet<String> = done.iter().map(|(_, id)| id_key(id)).collect();
    move |id| ids.contains(&id_key(id.rsplit(':').next().unwrap_or_default()))
}

// When the work on the tasks `known` was done that the log's `rows` hold after `hi`, the end of the stretch: a task opened again is told whole, and
// so is a close-out that ended after it. Each row's work began with the first brief of the task since the row before it, or at that row
// where there is none, as of a close-out. Of 432 tasks 5 had such a row, two of them three days late (534 T13).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
#[expect(
    clippy::float_cmp,
    reason = "the same stored figure, compared as it was read"
)]
fn later(common: &Path, rows: &[Row], known: &[&Task], hi: f64) -> Vec<(f64, f64)> {
    let known: BTreeSet<&str> = known.iter().map(|t| t.key.as_str()).collect();
    let mut late: BTreeMap<String, Vec<(f64, bool)>> = BTreeMap::new();
    for row in rows {
        let key = key_of(row).map(|(feature, ids)| format!("{feature} {ids}"));
        let key = key.filter(|k| known.contains(k.as_str()));
        let at = ts(super::text(row, "utc")).ok().filter(|t| *t > hi);
        if let Some((key, at)) = key.zip(at) {
            let its = late.entry(key).or_default();
            its.push((at, row.contains_key("after")));
        }
    }
    if late.is_empty() {
        return Vec::new();
    }
    let briefs = brief::given(common, hi);
    let mut out = Vec::new();
    for (key, mut ends) in late {
        ends.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (ids, mut from) = (places::ids(&key), hi);
        for (at, after) in ends {
            let own = briefs.iter().filter(|(_, of)| !of.is_disjoint(&ids));
            let own = own.map(|b| b.0).filter(|t| *t > from && *t < at);
            let first = own.fold(at, f64::min);
            out.push((if after || first == at { from } else { first }, at));
            from = at;
        }
    }
    out
}

// The stretches of the event logs that tell of the transcripts `found` and of `more`, each transcript from the brief before it to its last
// word, the earliest first, those that run into each other as one.
fn read_in(since: f64, found: &[&PathBuf], more: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let of = |p: &&PathBuf| {
        // one that is gone since it was found is looked for all the way
        let (begun, written) = life(p).unwrap_or((since, iso::now()));
        ((begun - brief::LONG_S).max(since), written)
    };
    merged(found.iter().map(of).chain(more.iter().copied()).collect())
}

// The steps the event logs under `common` hold of the sessions of the transcripts `found`, from `since` on and while these were written, and when each call of
// theirs began; and the pool's briefs, whose runs are the runner's session's, those in the spans `more` too. The other lines, nine in ten, are never parsed.
fn logged<'a>(
    common: &Path,
    since: f64,
    found: impl Iterator<Item = &'a PathBuf>,
    more: &[(f64, f64)],
) -> ((Steps, Logged), Briefs) {
    let found: Vec<&PathBuf> = found.collect();
    let sids: BTreeSet<String> = found.iter().map(|p| session(p)).collect();
    let (mut by, mut calls) = (Steps::new(), Logged::default());
    let mut runs = Vec::new();
    each_of(common, &read_in(since, &found, more), &mut |text| {
        for l in text.lines() {
            // what stands near the line's start is asked first: of most lines no more is read
            let phase = match held(l, "\"ev\":") {
                Some("Phase") => true,
                Some("PreToolUse") => false,
                _ => continue,
            };
            if phase && brief::is_run(l) {
                runs.extend(brief::run(l));
            }
            if !held(l, "\"sid\":").is_some_and(|s| sids.contains(s)) {
                continue;
            }
            if !phase {
                calls.began(l, since);
            } else if let Some((sid, step)) = steps::step(l) {
                if step.span.1 >= since {
                    by.entry(sid).or_default().push(step);
                }
            }
        }
    });
    // a builder at work in the stretch may have begun before it
    ((by, calls), Briefs::read(common, since - BACK_S, runs))
}

// The task that the log names `name` as the report calls it: `S1163` for `standalone S1163`, `F532.T48` for `532 T48`.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
fn called(name: &str) -> String {
    match name.split_once(' ') {
        Some(("standalone", ids)) => ids.to_owned(),
        Some((feature, ids)) if feature.bytes().all(|b| b.is_ascii_digit()) => {
            format!("F{feature}.{ids}")
        }
        _ => name.to_owned(),
    }
}

// The tasks that [`called`] names together, each as its file is named: `F532.T48,T49` is F532.T48 and F532.T49.
fn ids_of(name: &str) -> Vec<String> {
    let (feature, ids) = match name.split_once('.') {
        Some((f, ids)) if f.starts_with('F') => {
            (format!("F{}.", f[1..].trim_start_matches('0')), ids)
        }
        _ => (String::new(), name),
    };
    let ids = ids.split([',', ' ']).filter(|id| !id.is_empty());
    ids.map(|id| format!("{feature}{id}")).collect()
}

// The title of each of the tasks `ids` that has a file on `develop`, all by one search, and whether it is a measurement and no change of a tool
// that measures, which has the same type and another kind.
fn titles(root: &Path, ids: &[String]) -> HashMap<String, (String, bool)> {
    let files = ids.iter().map(|id| format!(":(glob)specs/**/{id}.md"));
    let files: Vec<String> = files.collect();
    let mut words = vec![
        "grep",
        "-E",
        "^(title|type|kind): ",
        karo_project::text("{branches.develop}"),
        "--",
    ];
    words.extend(files.iter().map(String::as_str));
    let found = karo_gate_core::record::repo::git(root, &words);
    let each = found.lines().filter_map(|l| {
        let (path, field) = l.split_once(".md:")?;
        let (name, said) = field.split_once(": ")?;
        Some(((path.rsplit('/').next()?, name), said))
    });
    // the first of each: a line of the body can open as a field does
    let mut fields: HashMap<(&str, &str), &str> = HashMap::new();
    for (key, said) in each {
        let said = karo_records::features::task_file::unquoted(said);
        fields.entry(key).or_insert(said);
    }
    let of = |id: &String| {
        let field = |name: &'static str| fields.get(&(id.as_str(), name)).copied();
        let has = |name, word| field(name).is_some_and(|said: &str| said.contains(word));
        let measures = has("type", "Measurement") && has("kind", "docs/");
        Some((id.clone(), (field("title")?.to_owned(), measures)))
    };
    ids.iter().filter_map(of).collect()
}

// A task's feature and its ids, as its line names them.
fn key(task: &Task) -> (String, Vec<String>) {
    let (feature, ids) = task.key.split_once(' ').unwrap_or_default();
    (
        feature.to_owned(),
        ids.split(',').map(str::to_owned).collect(),
    )
}

// The name of the pool tree that the builder `agent` worked in.
fn tree_of(agent: &Agent) -> String {
    let Head::Builder(marker) = &agent.head else {
        return String::new();
    };
    let name = marker.tree.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// `task` whole: its builders found in `index`, told by the steps.
fn whole<'a>(
    task: &'a Task,
    index: &Index,
    ((steps, calls), briefs): &((Steps, Logged), Briefs),
    (again, helps): (&Again, &names::Helps),
    (root, files): (&Path, &[String]),
) -> Whole<'a> {
    let (feature, ids) = key(task);
    let found = index.of(&feature, &ids);
    let all = agents_alone(&found);
    let at = calls.started(&all);
    let is_builder = |a: &&Agent| matches!(a.head, Head::Builder(_)) && !a.turns.is_empty();
    let others: Vec<&Agent> = at
        .iter()
        .filter(|a| !is_builder(a) && !a.turns.is_empty())
        .collect();
    let (mut own, mut builders) = (Vec::new(), Vec::new());
    // when the last of them began in each tree
    let mut began: HashMap<String, f64> = HashMap::new();
    // a builder runs the scripts of the one before it too
    let calls: Vec<Call> = at.iter().flat_map(|a| a.calls.clone()).collect();
    let mut scripts = calls::scripts(&calls);
    scripts.saved = script::saved(root, files, &calls);
    for (sent, agent) in all.iter().zip(&at).filter(|(a, _)| is_builder(a)) {
        let mine = steps::of(steps, agent);
        let (first, end) = story::clock(agent);
        let tree = tree_of(agent);
        let last = began.insert(tree.clone(), first);
        let brief = briefs.of(&tree, first, last.unwrap_or(f64::NEG_INFINITY));
        let from = brief.map_or(first, |b| b.from);
        let mut told = brief.map_or(Vec::new(), |b| brief::told(b, first));
        told.extend(story::stretches(agent, &mine, &others, (&scripts, helps)));
        builders.push(Builder {
            span: (from, end),
            ready: first - from,
            told,
            scripts: script::names(&agent.calls, &scripts),
            agent: sent.clone(),
        });
        own.extend(mine.into_iter().map(|s| (agent.sid.as_str(), s)));
    }
    let mut built = steps::built(&own, again);
    for s in builders.iter().flat_map(|b| &b.told) {
        built.made += s.made;
    }
    Whole {
        task,
        name: called(&task.name),
        titles: Vec::new(),
        measures: false,
        others: others.iter().map(|a| a.turns.len()).sum(),
        covers: None,
        points: None,
        size: None,
        built,
        builders,
        files: found.iter().map(|f| f.0.clone()).collect(),
    }
}

// The report three times: a line a task, the lists for whoever asks for them on the screen, and the page, none where there is no task to tell.
struct Report {
    lines: String,
    short: String,
    full: Option<String>,
    look: look::Look,
    // what did not read of the files that the page is made by
    notes: Vec<String>,
    // the folder that the page goes in
    dir: PathBuf,
    span: (String, String),
}

fn run(
    root: &Path,
    (since, until): (&str, &str),
    homes: (&Path, &Path),
    asked: Asked,
    now: u64,
) -> Result<Report, String> {
    let common = common_of(root)?;
    let files = Files::of(root, &common);
    let (lo, hi) = bounds((since, until), now)?;
    let done = ticked::on_develop(root, (lo, hi))?;
    let done: Vec<(String, String)> = done.into_iter().map(|(_, k)| k).collect();
    let lines = log_of(&common, &of_any(&done));
    let got = read(&lines, &done, lo - BACK_S, &mut |_, _| None);
    let known: Vec<&Task> = got
        .tasks
        .iter()
        .filter(|t| t.known == Known::Whole)
        .collect();
    let lacking = lacking_of(&got.missing, &got.tasks);
    let (projects, home) = homes;
    let projects = super::super::folders::projects(&common, projects);
    let window = ((lo, hi), lo - BACK_S, secs(now));
    // of a stretch that is over, what was begun since is none of its tasks' but for what their own lines tell of: 37,000 transcripts stood for the
    // 1,500 of one nine days old (534 T13)
    let mut spans = vec![(lo - BACK_S, if hi < secs(now) { hi } else { f64::INFINITY })];
    spans.extend(later(&common, &lines, &known, hi));
    let keys: Vec<(String, Vec<String>)> = known.iter().map(|t| key(t)).collect();
    // every builder of the stretch is told by its brief, a task's or not
    let whole_of = [(lo - brief::LONG_S, hi + brief::LONG_S)];
    let back = iso_of(lo - sized::BACK_S);
    let (index, logs, account, of_builds) = std::thread::scope(|s| {
        // what the tasks changed and compiled again is asked of git and the build lines, and waits for nothing that the transcripts say
        let of_builds = (!known.is_empty()).then(|| {
            let again = s.spawn(|| (asked.again)(&common, None, (lo - BACK_S, hi)));
            (again, s.spawn(|| (asked.sizes)(&common, &back, &keys)))
        });
        let index = Index::between(&projects, &spans);
        let found = keys.iter().flat_map(|(f, ids)| index.of(f, ids));
        let logs = logged(&common, lo - BACK_S, found.map(|(p, _)| p), &whole_of);
        let account = places::account(&common, &projects, window, &done, &logs.1);
        let of_builds = of_builds.map(|(again, sizes)| (ended(again), ended(sizes)));
        (index, logs, account, of_builds)
    });
    // what the report says of the whole time, on the screen and on the page
    let data = json!({"done": got.done, "from": iso_of(lo), "to": iso_of(hi), "lacking": lacking, "all": known.len(), "found": 0, "ranked": false,
        "lost": [], "account": account.as_ref().map(|a| a.told(None)), "processor": processor::told(&common, (lo, hi))});
    let Some((again, of_size)) = of_builds else {
        return Ok(no_tasks(root, &common, files, data, (lo, hi)));
    };
    let (again, of_size) = (again?, of_size?);
    let helps = names::helps(root);
    let told_of = (&index, &logs, &again);
    let all = wholes_of(
        (root, &common, home),
        &lines,
        (hi, &known),
        told_of,
        of_size,
        &helps,
    );
    let read = Read {
        root,
        common: &common,
        span: (lo, hi),
        known: &known,
        helps,
    };
    Ok(reported(read, files, data, all, account))
}

// The report of a stretch with no task done.
fn no_tasks(
    root: &Path,
    common: &Path,
    mut files: Files,
    data: Value,
    (lo, hi): (f64, f64),
) -> Report {
    let top = files.report("top", data);
    Report {
        lines: top.clone(),
        short: top,
        full: None,
        look: look::Look::default(),
        notes: files.notes,
        dir: page::dirs(root, common).swap_remove(0),
        span: (iso_of(lo), iso_of(hi)),
    }
}

// `since` and `until` as seconds, `now` where no end is asked.
fn bounds((since, until): (&str, &str), now: u64) -> Result<(f64, f64), String> {
    let hi = if until.is_empty() {
        secs(now)
    } else {
        ts(until)?
    };
    let lo = ts(&since_of(since, secs(now))?)?;
    if lo >= hi {
        return Err(format!(
            "SINCE={} is not before its end, {}",
            iso_of(lo),
            iso_of(hi)
        ));
    }
    Ok((lo, hi))
}

// The tasks done that the logs hold no line of, or not all of.
fn lacking_of(missing: &[String], tasks: &[Task]) -> Vec<String> {
    let mut lacking: Vec<String> = missing.iter().map(|n| called(n)).collect();
    lacking.extend(
        tasks
            .iter()
            .filter(|t| t.known != Known::Whole)
            .map(|t| called(&t.name)),
    );
    lacking
}

// Each known task told, the shortest first.
fn wholes_of<'a>(
    (root, common, home): (&Path, &Path, &Path),
    lines: &[super::Row],
    (hi, known): (f64, &[&'a Task]),
    (index, logs, again): (&Index, &((Steps, Logged), Briefs), &Again),
    of_size: Vec<Option<[usize; 6]>>,
    helps: &names::Helps,
) -> Vec<Whole<'a>> {
    let point = of_a_point(common, home, lines, hi);
    let own = ["ls-files", "--", "*.py", "*.sh", "*.pl"];
    let own = karo_gate_core::record::repo::git(root, &own);
    let own: Vec<String> = own.lines().map(str::to_owned).collect();
    let words = words::spoken();
    let covers = covers::Covers::read(common);
    let mut all: Vec<Whole> = each(known, |t| {
        words::speak(words);
        whole(t, index, logs, (again, helps), (root, &own))
    });
    for (w, size) in all.iter_mut().zip(of_size) {
        w.size = size;
        w.covers = covers.over(&w.task.key);
        let weights = w
            .task
            .sum
            .agents
            .iter()
            .map(|((_, model), (_, n))| weigh(model, &[n[0], n[1], n[2], 0, n[3], n[4]]));
        w.points = point.map(|p| weights.sum::<f64>() / p);
    }
    // the shortest first, by the time told
    all.sort_by(|a, b| a.secs().total_cmp(&b.secs()));
    all
}

// What the report is written from, beside the tasks told.
struct Read<'r> {
    root: &'r Path,
    common: &'r Path,
    span: (f64, f64),
    known: &'r [&'r Task],
    helps: names::Helps,
}

// The report's parts, made of `all`.
fn reported(
    read: Read<'_>,
    mut files: Files,
    mut data: Value,
    mut all: Vec<Whole<'_>>,
    account: Option<places::Account>,
) -> Report {
    let (root, common, (lo, hi), known) = (read.root, read.common, read.span, read.known);
    let few = all.len() < FEW;
    let found = all.iter().filter(|w| !w.builders.is_empty()).count();
    let lost: Vec<String> = all
        .iter()
        .filter_map(|w| Some(format!("{} ({})", w.name, clock(w.lost()?))))
        .collect();
    let tasks = known.iter().flat_map(|t| places::ids(&t.key)).collect();
    let page = all.iter().map(Whole::secs).sum();
    let account = account.map(|a| a.told(Some((&tasks, page))));
    for (field, value) in [
        ("found", json!(found)),
        ("ranked", json!(!few)),
        ("lost", json!(lost)),
        ("account", json!(account)),
        ("covers", covers::told(&all)),
        ("owed", json!(covers::OWED)),
    ] {
        data[field] = value;
    }
    let top = files.report("top", data.clone()) + "\n";
    let columns = all.iter().filter(|_| few);
    let columns: Vec<String> = columns.map(|w| whole::first(&w.name, 60)).collect();
    let of_ranks = json!({"cells": cells(&all, short::brief), "columns": columns, "ranked": !few});
    let table = files.report("table", of_ranks);
    let machine = titled(root, common, (lo, hi), &mut all);
    let line = |w: &Whole| {
        let (name, what) = short::numbered(w);
        json!({"name": name, "what": what, "took": clock(w.secs()), "covers": w.covers})
    };
    let each = files.report(
        "lines",
        json!({"tasks": all.iter().map(line).collect::<Value>(), "owed": covers::OWED}),
    );
    let told = chosen(&all, few);
    let (tasks, each_told, in_no_step, answers) = tasks_told(&told, &machine, &mut files);
    for (field, value) in [
        ("columns", json!(columns)),
        ("cells", cells(&all, clock)),
        ("machine", machine.told((lo, hi), &[])),
        ("told", json!(each_told)),
        ("unnamed", in_no_step.clone()),
    ] {
        data[field] = value;
    }
    let mut out = files.report("", data);
    let whole: Vec<&Whole> = told.iter().map(|t| t.1).collect();
    // the middle one of an even number is the shorter of the two
    let middle = &all[(all.len() - 1) / 2];
    let times = (!few).then(|| all[all.len() - 1].secs() / middle.secs());
    let end = json!({"times": times.map(|t| fixed(t, 1)), "longest": short::longest(&whole, &answers), "unnamed": in_no_step});
    let end = files.report("end", end);
    let short = whole::shown(&format!("{top}{table}{tasks}\n{end}"));
    out = with_helps(out, &read.helps);
    Report {
        lines: top + &each,
        short,
        full: Some(out),
        look: look::Look {
            page: files.page(),
            ..look::Look::of(root, read.helps)
        },
        notes: files.notes,
        dir: page::dirs(root, common).swap_remove(0),
        span: (iso_of(lo), iso_of(hi)),
    }
}

// The machine's samples over what the builders of `all` worked in, each task given its titles.
fn titled(
    root: &Path,
    common: &Path,
    (lo, hi): (f64, f64),
    all: &mut [Whole<'_>],
) -> machine::Machine {
    let worked = all.iter().flat_map(|w| &w.builders).map(|b| b.span);
    let of = worked.fold((lo, hi), |all, b| (all.0.min(b.0), all.1.max(b.1)));
    let machine = machine::Machine::read(common, of);
    let ids: Vec<String> = all.iter().flat_map(|w| ids_of(&w.name)).collect();
    let titles = titles(root, &ids);
    for w in all {
        let own = ids_of(&w.name);
        let own: Vec<&(String, bool)> = own.iter().filter_map(|id| titles.get(id)).collect();
        w.measures = own.iter().any(|t| t.1);
        w.titles = own.iter().map(|t| t.0.clone()).collect();
    }
    machine
}

// The tasks told whole: each where they are few.
fn chosen<'w, 'a>(all: &'w [Whole<'a>], few: bool) -> Vec<(String, &'w Whole<'a>)> {
    let told: Vec<(String, &Whole)> = if few {
        all.iter().map(|w| (String::new(), w)).collect()
    } else {
        // the slowest is told, and one of each of three ranks
        let ranked: Vec<&Task> = all.iter().rev().map(|w| w.task).collect();
        let mut told = percentiles(&ranked);
        for (rank, _) in &mut told {
            let own = rank
                .split(", ")
                .map(|r| pair("ranks", r).map_or(r, |p| p.0));
            *rank = own.collect::<Vec<_>>().join(", ");
        }
        match told.last_mut().filter(|t| t.1.key == ranked[0].key) {
            Some(last) => last.0 += &format!(", {}", said("ranks", "and-slowest")),
            None => told.push((said("ranks", "slowest").to_owned(), ranked[0])),
        }
        let whole = |key: &str| all.iter().find(|w| w.task.key == key);
        let told = told.into_iter();
        told.filter_map(|(name, task)| Some((name, whole(&task.key)?)))
            .collect()
    };
    told
}

// The short report's tasks, each told's figures, what stood in no step, and the answers read.
fn tasks_told(
    told: &[(String, &Whole<'_>)],
    machine: &machine::Machine,
    files: &mut Files,
) -> (String, Vec<Value>, Value, story::Answers) {
    let answers = answers(told.iter().flat_map(|t| &t.1.files));
    let (mut unnamed, mut unknown, mut told_s) = (0.0, 0.0, 0.0);
    let (mut tasks, mut each_told) = (String::new(), Vec::new());
    for (name, w) in told {
        let totals = totals(w, &machine);
        each_told.push(tell((name, w), &totals, &answers));
        tasks.push_str(&short::task((name, w), &totals, &answers, files));
        for s in w.builders.iter().flat_map(|b| &b.told) {
            unnamed += s.unnamed;
            unknown += s.unknown;
            told_s += s.secs();
        }
    }
    let share = fixed(100.0 * unnamed / f64::max(told_s, 1.0), 1);
    let in_no_step = json!({"share": share, "clock": clock(unnamed), "unknown": clock(unknown)});
    (tasks, each_told, in_no_step, answers)
}

// `out` with each target's help whole where a line cut it short.
fn with_helps(mut out: String, helps: &names::Helps) -> String {
    // a target's help that a line cut short stands whole behind it
    for (target, help) in helps {
        let said = |help: &str| {
            put(
                "commands",
                "unknown-make-help",
                &[("make", target), ("help", &help)],
            )
        };
        let cut = calls::short(help, short::NAME);
        if cut.ends_with("...") {
            out = whole::turned(&out, &said(&cut), &said(&whole::kept(&cut, help)));
        }
    }
    out
}

// `karo-gate measure ttt [--root <tree>] --since <utc> [--until <utc>]`, or `--text <page> [--step <task>[.<n>]] [--full]` for what is kept of one as text; `asked` finding what the tasks changed and compiled again.
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path, asked: Asked) -> Reply {
    let [since, until, root] = ["--since", "--until", "--root"].map(Spec::value);
    let [text, step] = ["--text", "--step"].map(Spec::value);
    let [lists, full, check] = ["--lists", "--full", "--check"].map(Spec::flag);
    let specs = [since, until, root, text, step, lists, full, check];
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => {
            let usage = format!("usage: karo-gate measure ttt [--root <tree>] --since 24h|ISO [--until ISO] [--lists] | --text <page> [--step <task>[.<n>]] [--full] | --check\n{why}\n");
            return reply(String::new(), usage, 2);
        }
    };
    if p.on("--check") {
        let faults = words::check(Path::new(p.text("--root", ".")));
        let said: String = faults.iter().map(|f| format!("ttt: {f}\n")).collect();
        return reply(String::new(), said, i32::from(!faults.is_empty()));
    }
    let page = p.text("--text", "");
    if !page.is_empty() || !p.text("--step", "").is_empty() {
        let root = Path::new(p.text("--root", "."));
        let dirs = common_of(root).map(|c| {
            Files::of(root, &c);
            page::dirs(root, &c)
        });
        let asked = (p.text("--step", ""), p.on("--full"));
        let read = dirs.and_then(|d| text::read(&d, page, asked));
        return match read {
            Ok(said) => reply(said, String::new(), 0),
            Err(why) => reply(String::new(), format!("ttt: {why}\n"), 1),
        };
    }
    let window = (p.text("--since", "24h"), p.text("--until", ""));
    let homes = (home.join(".claude/projects"), home.to_owned());
    match run(
        Path::new(p.text("--root", ".")),
        window,
        (&homes.0, &homes.1),
        asked,
        now,
    ) {
        Ok(got) => {
            let mut said = if p.on("--lists") {
                got.short
            } else {
                got.lines
            };
            if let Some(full) = got.full {
                let span = (got.span.0.as_str(), got.span.1.as_str());
                let name = page::name(span);
                let at = match page::write(&got.dir, &name, &full, &got.look) {
                    Ok((at, name)) => {
                        let _ = writeln!(said, "\n{}", put("screen", "text", &[("name", &name)]));
                        page::link(&at)
                    }
                    Err(why) => put("screen", "no-page", &[("why", &why)]),
                };
                let _ = writeln!(said, "\n{}", put("screen", "page", &[("at", &at)]));
            }
            for note in got.notes {
                let _ = writeln!(said, "\n{note}");
            }
            reply(said, String::new(), 0)
        }
        Err(why) => reply(String::new(), format!("ttt: {why}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
