// `make usage-report SINCE=<utc> [UNTIL=<utc>]`: what each type of agent used of the week in a stretch of time (S3379): a page for the GM, and a
// short text for a model. Its words and look are two templates of `.settings/` ([`super::as_page`]), its groups and what each type does
// `.settings/usage-report.toml` ([`WORDS`]).
//
// COUNTED AS `make token-spend` COUNTS: each message once by its id, weighed by the listed prices, the short reads that leave no transcript among
// them ([`super::super::sources::every`]). Its total over whole hours is that command's, with the sessions of other projects, which that one tells
// apart, put in as a line of their own. Here a message counts by its own moment, so a stretch need not be of whole hours.
//
// A RUN is a transcript with a message in the stretch, and of one type ([`place`]). A folder that was renamed left copies, so a transcript is one run
// by its name.
//
// POINTS ARE AN ESTIMATE: the points that `make week-usage` counts, by share of the tokens: the rise of the week, and what the tokens of builders on an
// API key would have been, which raise nothing ([`super::on_keys`]). What no transcript here shows raised it too.
//
// THE PARTS ADD UP AS THEY ARE SHOWN: shares and points are dealt out in tenths ([`dealt`]), to the lines first and then to the types of each.
//
// NEVER ZERO FOR WHAT IS NOT KNOWN: Claude Code deletes a transcript some days after its last write ([`kept_from`]). A stretch that ends before is
// refused, and one that begins before is counted from there on and says so.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use karo_base::soft_cap::object;
use karo_gate_core::record::repo::git;
use karo_text::settings_file::entries;
use serde_json::{json, Map, Value};

use super::super::super::shared::iso_of;
use super::super::list_prices::{price, told, Unlisted};
use super::super::read::{meta, number, Head, Index};
use super::super::sources::{every, Counts, Message, HOUR};
use super::super::sources::{CLOSE_OUTS, COORDINATOR, OTHER_PROJECTS};
use super::super::{folders, log, secs, utc_of};
use super::as_page::{self, template, Form};
use super::busy_spend::count;
use super::on_keys::OnKeys;
use super::rate::risen;
use super::ttt::page;
use super::{common_of, weigh};
use crate::measure::template::File;
use crate::Reply;

const FORM: Form = Form {
    command: "usage-report",
    page: "usage-report.html.jinja",
    text: "usage-report.txt.jinja",
    whole: "The report",
};
// The groups of agents with what each type does, and the same of the kinds of builder.
const WORDS: File = File {
    at: ".settings/usage-report.toml",
    built_in: "",
};
// The branch whose tasks' files tell their types.
static STAGING: karo_project::Kept<&str> =
    karo_project::Kept::new(|| karo_project::text("{branches.staging}"));

// The lines of the table, of which the agents' is told by groups.
const BUILDERS: &str = "builders";
const MAIN: &str = "main";
const OUTSIDE: &str = "outside";
const AGENTS: &str = "agents";
// The types that no transcript names: a builder of a repair, one of documents, one whose task has no type to be found, a close-out's agent, a
// short question of a program's, and a session started as no agent.
const REPAIR: &str = "repair";
const DOCUMENTS: &str = "documents";
const NO_TYPE: &str = "type not found";
const CLOSE_OUT: &str = "close-out";
const SHORT: &str = "short question";
const NO_AGENT: &str = "started as no agent";

// How many lines from its top a session's transcript says which agent it was started as.
// PROCESS: GUESS (as `high_effort/runs.rs`)
const TOP: usize = 40;
// How many days Claude Code keeps a transcript where its settings do not say.
// PROCESS: NONE (Claude Code's own default)
const KEPT_DAYS: f64 = 30.0;
// A day, in seconds.
// PROCESS: NONE (a unit, no process decision)
const DAY: f64 = 24.0 * HOUR;
// A million tokens.
// PROCESS: NONE (a unit, no process decision)
const MILLION: f64 = 1e6;
// The kinds of token, each with its places in a message's counts.
// PROCESS: NONE (the places of the counts, no process decision)
const KINDS: [(&str, &[usize]); 4] = [
    ("reread", &[4]),
    ("written", &[2, 3]),
    ("new", &[1]),
    ("output", &[5]),
];

// What git answers to words asked of a tree.
type Git<'a> = &'a dyn Fn(&Path, &[&str]) -> String;

// What the runs of one type came to.
#[derive(Default)]
struct Sum {
    tokens: f64,
    runs: BTreeSet<String>,
}

// The sums by line, then by type; the main session and the sessions outside have one type, with no name.
type Sums = BTreeMap<&'static str, BTreeMap<String, Sum>>;

// Where a run stands: its line and its type, or the builder's task whose file tells the type ([`types`]).
enum Place {
    At(&'static str, String),
    Task(String),
}

// The agent that the session at `path` was started as.
fn started_as(path: &Path) -> Option<String> {
    let lines = BufReader::new(std::fs::File::open(path).ok()?).lines();
    let mut lines = lines.take(TOP).map_while(Result::ok);
    let row = lines.find(|l| l.contains("\"agentSetting\""))?;
    let row: Value = serde_json::from_str(&row).ok()?;
    row["agentSetting"].as_str().map(str::to_owned)
}

// The id of the task that a brief's `feature` and `task` name, the first of several.
fn id_of(feature: &str, task: &str) -> String {
    let task = task.split(',').next().unwrap_or_default();
    let feature = number(feature);
    if feature.starts_with(|c: char| c.is_ascii_digit()) {
        format!("F{feature}.{task}")
    } else {
        task.to_owned()
    }
}

// Whether a task's id is of a repair: `r` and a number.
fn repairs(task: &str) -> bool {
    let n = task.strip_prefix('r').unwrap_or_default();
    n.starts_with(|c: char| c.is_ascii_digit())
}

// Where the run at `path` stands, `source` what `make token-spend` counts it under.
fn place(path: &Path, head: &Head, source: &str) -> Place {
    let at = |line, name: &str| Place::At(line, name.to_owned());
    if source == OTHER_PROJECTS {
        return at(OUTSIDE, "");
    }
    if let Head::Builder(m) = head {
        let tree = m.tree.file_name().unwrap_or_default();
        return if repairs(&m.task) {
            at(BUILDERS, REPAIR)
        } else if tree.to_string_lossy().starts_with("light") {
            at(BUILDERS, DOCUMENTS)
        } else {
            Place::Task(id_of(&m.feature, &m.task))
        };
    }
    if source == COORDINATOR {
        return at(MAIN, "");
    }
    let named = if path.iter().any(|d| d == "subagents") {
        Some(meta(path, "agentType")).filter(|t| !t.is_empty())
    } else {
        started_as(path)
    };
    match named.as_deref() {
        Some("builder") => at(BUILDERS, NO_TYPE),
        Some(name) => at(AGENTS, name),
        None if source == CLOSE_OUTS => at(AGENTS, CLOSE_OUT),
        None => at(AGENTS, NO_AGENT),
    }
}

// The first word of the type of each of the tasks `ids`, as their files on `staging` have it.
fn types(git: Git, root: &Path, ids: &BTreeSet<String>) -> BTreeMap<String, String> {
    if ids.is_empty() {
        return BTreeMap::new();
    }
    let files: Vec<String> = ids.iter().map(|id| format!("specs/*/{id}.md")).collect();
    let mut words = vec!["grep", "-E", "^type:", *STAGING, "--"];
    words.extend(files.iter().map(String::as_str));
    let said = git(root, &words);
    let of = said.lines().filter_map(|line| {
        let (file, kind) = line.split_once(".md:type:")?;
        let id = file.rsplit('/').next()?;
        let first = kind.split(',').next()?.trim();
        (!first.is_empty()).then(|| (id.to_owned(), first.to_owned()))
    });
    of.collect()
}

// What the messages `spent` came to, each under its transcript of `index`.
fn sums(git: Git, root: &Path, index: &Index, spent: &[Message]) -> Sums {
    let mut out = Sums::new();
    let mut runs: BTreeMap<usize, (&'static str, f64)> = BTreeMap::new();
    for m in spent {
        let tokens = weigh(&m.model, &m.counts);
        if let Some(run) = m.run {
            runs.entry(run).or_insert((m.source, 0.0)).1 += tokens;
        } else {
            let sum = out.entry(AGENTS).or_default();
            let sum = sum.entry(SHORT.to_owned()).or_default();
            sum.tokens += tokens;
            // one question may be answered by two models, at one moment
            sum.runs.insert(m.at.to_string());
        }
    }
    let placed = runs.into_iter().map(|(run, (source, tokens))| {
        let (path, head) = &index.all[run];
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        (place(path, head, source), name.into_owned(), tokens)
    });
    let placed: Vec<(Place, String, f64)> = placed.collect();
    let ids = placed.iter().filter_map(|(place, ..)| match place {
        Place::Task(id) => Some(id.clone()),
        Place::At(..) => None,
    });
    let types = types(git, root, &ids.collect());
    for (place, name, tokens) in placed {
        let (line, kind) = match place {
            Place::At(line, kind) => (line, kind),
            Place::Task(id) => {
                let kind = types.get(&id).map_or(NO_TYPE, String::as_str);
                (BUILDERS, kind.to_owned())
            }
        };
        let sum = out.entry(line).or_default().entry(kind).or_default();
        sum.tokens += tokens;
        sum.runs.insert(name);
    }
    out
}

// `total` tenths dealt out by `weights`, so that what is dealt adds up to it: each its whole tenths, then one more to those with the largest rest.
fn dealt(total: f64, weights: &[f64]) -> Vec<f64> {
    let sum: f64 = weights.iter().sum();
    if sum <= 0.0 {
        return vec![0.0; weights.len()];
    }
    let exact: Vec<f64> = weights.iter().map(|w| total * w / sum).collect();
    // a whole tenth that the division left a hair short is whole
    let mut out: Vec<f64> = exact.iter().map(|e| (e + 1e-9).floor()).collect();
    let mut order: Vec<usize> = (0..exact.len()).collect();
    order.sort_by(|a, b| (exact[*b] - out[*b]).total_cmp(&(exact[*a] - out[*a])));
    let mut left = total - out.iter().sum::<f64>();
    for i in order {
        if left > 0.5 {
            out[i] += 1.0;
            left -= 1.0;
        }
    }
    out
}

// A row of the table still to be given its share and points.
struct Row {
    name: String,
    words: Value,
    tokens: f64,
    runs: usize,
}

impl Row {
    // The row with `share` and `points` tenths, of `whole` tokens in all.
    fn told(&self, share: f64, points: Option<f64>, whole: f64) -> Value {
        let each = 100.0 * self.tokens / whole.max(1.0) / count(self.runs.max(1));
        json!({"name": self.name, "words": self.words, "tokens": self.tokens / MILLION, "runs": self.runs,
            "share": share / 10.0, "points": points.map(|p| p / 10.0), "each": each})
    }
}

// A line of the table, and the types it is made of, the largest first.
struct Line {
    kind: &'static str,
    row: Row,
    types: Vec<Row>,
}

fn line(kind: &'static str, name: &str, mut types: Vec<Row>) -> Line {
    types.sort_by(|a, b| b.tokens.total_cmp(&a.tokens));
    let row = Row {
        name: name.to_owned(),
        words: Value::Null,
        tokens: types.iter().map(|t| t.tokens).sum(),
        runs: types.iter().map(|t| t.runs).sum(),
    };
    Line { kind, row, types }
}

// The groups of agents that `words` has, in its order.
fn groups(words: &Map<String, Value>) -> Vec<Value> {
    let all = words.get("group").and_then(Value::as_array);
    all.cloned().unwrap_or_default()
}

// The lines in the table's order: the builders, the main session, each group of agents that ran, and the sessions outside. A type that `words` does
// not name is in the last group, with no words.
fn lines(mut sums: Sums, words: &Map<String, Value>) -> Vec<Line> {
    let mut rows = |line: &str, of: &dyn Fn(&str) -> Value| -> Vec<Row> {
        let each = sums.remove(line).unwrap_or_default().into_iter();
        let each = each.map(|(name, sum)| Row {
            words: of(&name),
            name,
            tokens: sum.tokens,
            runs: sum.runs.len(),
        });
        each.collect()
    };
    let builders = words.get(BUILDERS).cloned().unwrap_or_default();
    let groups = groups(words);
    let of = |name: &str| groups.iter().position(|g| g["types"][name].is_string());
    let does = |name: &str| of(name).map_or(Value::Null, |n| groups[n]["types"][name].clone());
    let mut out = vec![
        line(BUILDERS, "", rows(BUILDERS, &|name| builders[name].clone())),
        line(MAIN, "", rows(MAIN, &|_| Value::Null)),
    ];
    let mut agents = rows(AGENTS, &does);
    let last = groups.len().max(1) - 1;
    for n in 0..=last {
        let (own, rest) = agents
            .into_iter()
            .partition(|r| of(&r.name).unwrap_or(last) == n);
        agents = rest;
        let title = groups.get(n).and_then(|g| g["title"].as_str());
        out.push(line("group", title.unwrap_or("Agents"), own));
    }
    out.retain(|l| l.kind != "group" || !l.types.is_empty());
    out.push(line(OUTSIDE, "", rows(OUTSIDE, &|_| Value::Null)));
    out
}

// The parts of the whole by a name, the largest first, each with its share of it.
fn shares(all: BTreeMap<String, f64>) -> Vec<Value> {
    let mut all: Vec<(String, f64)> = all.into_iter().collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    let weights: Vec<f64> = all.iter().map(|a| a.1).collect();
    let each = all.into_iter().zip(dealt(1000.0, &weights));
    each.map(|((name, tokens), share)| json!({"name": name, "tokens": tokens / MILLION, "share": share / 10.0}))
        .collect()
}

// What a stretch is known by beside its messages.
struct Known {
    // The stretch counted, and from when it was asked where that is earlier.
    span: (f64, f64),
    asked: Option<f64>,
    // The points of the week, those of `on_keys` among them, or why they are unknown.
    points: Result<f64, String>,
    // The points that the tokens of builders on an API key would have been.
    on_keys: f64,
    // Why what such builders spent is not all counted, where it is not: the points are then the least it can be.
    more: Option<String>,
    // Each hour of it whose use is not all seen, and why.
    unseen: Vec<(String, String)>,
}

// The values that the templates are filled with.
fn values(known: &Known, sums: Sums, spent: &[Message], words: &Map<String, Value>) -> Value {
    let (from, to) = known.span;
    let hours = (to - from) / HOUR;
    let points = known.points.as_ref().ok().copied();
    let all = lines(sums, words);
    let tokens: Vec<f64> = all.iter().map(|l| l.row.tokens).collect();
    let whole: f64 = tokens.iter().sum();
    let of_points = points.map(|p| dealt((p * 10.0).round(), &tokens));
    let mut told_lines = Vec::new();
    for (n, (l, share)) in all.iter().zip(dealt(1000.0, &tokens)).enumerate() {
        let own: Vec<f64> = l.types.iter().map(|t| t.tokens).collect();
        let points = of_points.as_ref().map(|p| p[n]);
        let by_type = points.map(|p| dealt(p, &own));
        let types = l.types.iter().zip(dealt(share, &own)).enumerate();
        let types = types.map(|(i, (t, share))| {
            let points = by_type.as_ref().map(|p| p[i]);
            t.told(share, points, whole)
        });
        let types: Vec<Value> = types.collect();
        let mut row = l.row.told(share, points, whole);
        row["kind"] = l.kind.into();
        row["types"] = types.into();
        told_lines.push(row);
    }
    let (mut kinds, mut models) = (BTreeMap::new(), BTreeMap::new());
    let mut unpriced = Unlisted::new();
    for m in spent {
        for (name, places) in KINDS {
            let mut own = Counts::default();
            for p in places {
                own[*p] = m.counts[*p];
            }
            *kinds.entry(name.to_owned()).or_default() += weigh(&m.model, &own);
        }
        *models.entry(m.model.clone()).or_default() += weigh(&m.model, &m.counts);
        let p = price(&m.model);
        if !p.own {
            unpriced.insert(m.model.clone(), p.row);
        }
    }
    let unseen = known.unseen.iter();
    let unseen: Vec<Value> = unseen
        .map(|(hour, why)| json!({"hour": hour, "why": why}))
        .collect();
    let runs: usize = all.iter().map(|l| l.row.runs).sum();
    json!({"from": from, "to": to, "hours": hours, "asked": known.asked, "points": points, "rate": points.map(|p| p / hours),
        "why": known.points.as_ref().err(), "on_keys": known.on_keys, "more": known.more, "unseen": unseen,
        "unpriced": told(&unpriced).lines().collect::<Vec<_>>(), "tokens": whole / MILLION, "runs": runs,
        "lines": told_lines, "kinds": shares(kinds), "models": shares(models)})
}

// From when on every transcript is still kept at `now`: Claude Code deletes one so many days after its last write.
fn kept_from(home: &Path, now: f64) -> f64 {
    let settings = object(&home.join(".claude/settings.json"));
    let days = settings.get("cleanupPeriodDays").and_then(Value::as_f64);
    now - days.unwrap_or(KEPT_DAYS) * DAY
}

fn run(
    root: &Path,
    (since, until): (&str, &str),
    (home, now): (&Path, u64),
    git: Git,
) -> Result<String, String> {
    let common = common_of(root)?;
    let (lo, hi) = as_page::span(since, until, now)?;
    let projects = folders::projects(&common, &home.join(".claude/projects"));
    let kept = kept_from(home, secs(now));
    if kept >= hi {
        let (kept, hi) = (iso_of(kept), iso_of(hi));
        return Err(format!(
            "Claude Code has deleted the transcripts from before {kept}, and the stretch ends at {hi}: what each agent used in it is no longer known"
        ));
    }
    let span = (lo.max(kept), hi);
    let (index, mut spent) = every((&common, &projects), span.0);
    if index.all.is_empty() {
        let lo = iso_of(span.0);
        return Err(format!(
            "no transcript written since {lo} is found, so what was used is unknown"
        ));
    }
    spent.retain(|m| m.at >= span.0 && m.at < span.1);
    let mut unseen: Vec<(String, String)> = folders::unseen(&common).into_iter().collect();
    // the hours by their starts, as the log spells them, so that text compares as time
    let (first, end) = (utc_of((span.0 / HOUR).floor() * HOUR), utc_of(span.1));
    unseen.retain(|(hour, _)| *hour >= first && *hour < end);
    let rows = log(&common);
    let keys = OnKeys::of((&common, home), &rows, span);
    let points = risen(&rows, span).map(|p| p + keys.points());
    let known = Known {
        span,
        asked: (kept > lo).then_some(lo),
        points,
        on_keys: keys.points(),
        more: keys.unknown(),
        unseen,
    };
    let (words, note) = WORDS.read(&[root.to_path_buf()], &common, entries);
    let values = values(&known, sums(git, root, &index, &spent), &spent, &words);
    let of = page::name((&iso_of(span.0), &iso_of(span.1)));
    as_page::write(&FORM, root, &common, (&of, &values), note)
}

// Values of every kind, for the check of the templates: one with all there is, and one of a stretch with nothing known.
fn samples(words: &Map<String, Value>) -> Vec<Value> {
    let message = |model: &str| Message {
        at: 0.0,
        source: OTHER_PROJECTS,
        model: model.to_owned(),
        counts: [1, 10, 10, 10, 10, 10],
        run: None,
    };
    let spent = [message("claude-opus-5-5"), message("a new one")];
    let mut sums = Sums::new();
    let each = [
        (BUILDERS, REPAIR),
        (MAIN, ""),
        (AGENTS, SHORT),
        (AGENTS, "a new one"),
        (OUTSIDE, ""),
    ];
    for (line, kind) in each {
        let sum = sums.entry(line).or_default();
        let sum = sum.entry(kind.to_owned()).or_default();
        (sum.tokens, sum.runs) = (100.0, ["a".to_owned()].into());
    }
    let hour = ("1970-01-01T00:00:00Z".to_owned(), "a reason".to_owned());
    let all = Known {
        span: (0.0, HOUR),
        asked: Some(-HOUR),
        points: Ok(2.0),
        on_keys: 1.0,
        more: Some("a reason".to_owned()),
        unseen: vec![hour],
    };
    let none = Known {
        span: (0.0, HOUR),
        asked: None,
        points: Err("no reading".to_owned()),
        on_keys: 0.0,
        more: None,
        unseen: Vec::new(),
    };
    vec![
        values(&all, sums, &spent, words),
        values(&none, Sums::new(), &[], words),
    ]
}

// What is wrong with the words and the two templates of the tree `root`, an agent there that the words do not name among it.
fn faults(root: &Path) -> Vec<String> {
    let at = WORDS.at;
    let read = std::fs::read_to_string(root.join(at)).map_err(|e| e.to_string());
    let words = match read.and_then(|text| entries(&text)) {
        Ok(words) => words,
        Err(why) => return vec![format!("{at}: {why}")],
    };
    let mut out = template::faults(root, [FORM.page, FORM.text], &samples(&words));
    let groups = groups(&words);
    if groups.iter().any(|g| !g["title"].is_string()) {
        out.push(format!("{at}: a group has no `title`"));
    }
    let files = std::fs::read_dir(root.join(".claude/agents"));
    let files = files.into_iter().flatten().flatten().map(|f| f.path());
    let files = files.filter(|p| p.extension().is_some_and(|x| x == "md"));
    let names = files.filter_map(|p| Some(p.file_stem()?.to_str()?.to_owned()));
    let mut names: Vec<String> = names.filter(|n| n != "builder").collect();
    names.extend([CLOSE_OUT, SHORT, NO_AGENT].map(str::to_owned));
    names.sort();
    names.retain(|n| groups.iter().all(|g| !g["types"][n.as_str()].is_string()));
    out.extend(names.iter().map(|n| format!("{at}: no words for `{n}`")));
    out
}

// `karo-gate measure usage-report [--root <tree>] --since <utc> [--until <utc>]`, or `--text <page>`, or `--check` of the words and the templates; the
// home directory `home`.
// PROCESS: REPORT_TO_GM_READS_ALONE.no_line_asked_about, REPORT_TO_GM_READS_ALONE.text_form_for_models
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path) -> Reply {
    answered(args, (home, now), &git)
}

// What [`cli`] answers at `at`, the home directory and the time, `git` asked for the types of the tasks.
fn answered(args: &[String], at: (&Path, u64), git: Git) -> Reply {
    let run = |root: &Path, window: (&str, &str)| run(root, window, at, git);
    as_page::answer(&FORM, args, &faults, &run)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod faults_tests {
    // Catches words that are not there passing the check of them.
    // Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
    #[test]
    fn a_tree_with_no_words_is_a_fault() {
        assert_eq!(super::faults(std::path::Path::new("/no/tree")).len(), 1);
    }
}
