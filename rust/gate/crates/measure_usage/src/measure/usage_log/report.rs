// `make task-time-turns-and-tokens [SINCE=24h|<N>h|last|<ISO>] [UNTIL=<ISO>]`: what the tasks done on `develop` in a window took, and
// what used the week. A sibling of `make task-time`, which reports time alone. Time comes first, then tokens, then turns: the order of
// how much each matters to the reader of the report.
//
// TIME, TURNS AND TOKENS ARE READ FROM THE USAGE LOG ALONE ([`super`]), never a transcript: what the log lacks is named, with the
// command that fills it in.
//
// THE FIRST TABLE says what held the median task up and what ran beside it ([`held`]); with `--task` that table of one task is all there is.
// Tasks are ranked by the minutes that held them up: the time one lay idle is in a column of its own.
//
// A TASK'S FIGURES ARE ITS WHOLE, whenever it was spent: its last line without `after` and the `after` lines that follow. Its minutes
// are those lines' own, so the time between a hand-in and its close-out is in none. A repair or a fix round that names the task in its
// `for` has a row of its own, its tokens counted once; the percentile tasks are picked among the tasks alone.
//
// WORK UNDER TWO LINES IS COUNTED ONCE ([`once`]): a line holds every transcript that names one of its tasks, so a task briefed alone and
// in a bundle is in both lines. Of lines that share a task the one with the most tokens stands, its row naming the others' tasks; what
// only a line left out held is in no row.
//
// EACH TASK'S MEMORY, its tree's peak and mean PSS from the sampler's samples, is the first table's last two columns and a section of
// its percentiles over the window's tasks ([`memory`]).
//
// THE SIZE OF A TASK'S CHANGE stands beside its time, as `make task-time` has it: read by [`Sizes`] from its hand-in's line, or git. A
// batch's fix-up has none, since no line says which task a mended line is of.
//
// THE LAST TABLE IS THE WINDOW'S OWN, by the hour: every token spent in it, a task's or not ([`week`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::change_kind;
use karo_gate_core::measure::sized::{self, Size, HEADS};
use karo_gate_core::record::args::{parse_with, Spec};
use karo_gate_core::scatter;
use karo_records::features::tasks::id_key;
use serde_json::{Map, Value};

use super::super::events::{fixed, ts};
use super::super::reply;
use super::super::shared::{asked, iso_of, since_of, ticked};
use super::list_prices::BASE;
use super::read::number;
use super::sources::HOUR;
use super::{log, secs, utc_of};
use crate::Reply;
pub(super) use week::weigh;
use week::{by_source, read_at, week, Week, SOURCES};

mod as_before;
mod as_page;
pub mod busy_spend;
mod hand_ins;
mod held;
pub mod high_effort;
mod memory;
mod on_keys;
pub mod promotions;
pub mod rate;
mod seen;
pub mod spend;
pub mod throttle_spend;
pub mod token_spend;
pub mod ttt;
pub mod usage;
pub mod validations;
mod week;
pub mod yaml_errors;

type Row = Map<String, Value>;
// What reads the size of the change of each given row, the tasks (feature and id) whose time it tells together, from a repository, their commits made
// since an ISO time (`karo_gate_measure_time`'s, a crate that this one is not built on).
pub type Sizes<'a> = &'a dyn Fn(&Path, &str, &[Vec<(String, String)>]) -> Vec<Option<Size>>;

// The kind of a batch's repair, and of its builder.
const FIX_UP: &str = "fix-up";
// The category [`super::parts`] books a compile to.
const COMPILE: &str = "compile";
// The two of the time a task lay idle.
const UNATTRIBUTED: &str = "unattributed";
const IDLE: [&str; 2] = [UNATTRIBUTED, super::parts::BETWEEN];
// What fills in what the log lacks.
const FILL: &str = "`make usage-fill` fills in those whose transcripts still stand";

// How long before a report's stretch a hand-in of a task is work of its own: a task opened again later is told by what came since, for its
// last line holds all that was ever done under its id.
// PROCESS: GUESS (of 93 tasks handed in twice to 2026-12-30, the second time came after 28 h at the least or within 12 h; S3059)
const BACK_S: f64 = 2.0 * 86_400.0;

// A sum of one line or several.
#[derive(Debug, Clone, Default)]
struct Sum {
    minutes: f64,
    turns: i64,
    tokens: i64,
    builds: i64,
    // Minutes by category, `unattributed` among them.
    by: BTreeMap<String, f64>,
    // Turns and tokens by what a turn was for.
    activity: BTreeMap<String, (i64, i64)>,
    // By agent and model: minutes, then turns, fresh, cache written, cache read and output.
    agents: BTreeMap<(String, String), (f64, [i64; 5])>,
    held: held::Rows,
}

// What the log holds of a line's work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Known {
    // Nothing: its transcripts were not found.
    None,
    // Turns and tokens alone: the log's oldest lines hold no `parts`.
    Totals,
    Whole,
}

// One task, or one repair or fix round: its name, its kind, what it mended, and its sum - and its tree's memory where a sample
// names its holder, `key` (`<feature> <tasks>`, as a pool tree's holder reads; [`memory`]).
#[derive(Debug, Clone)]
struct Task {
    name: String,
    key: String,
    mem: Option<memory::Mem>,
    size: Option<Size>,
    kind: String,
    mends: Vec<String>,
    known: Known,
    sum: Sum,
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

fn text<'a>(row: &'a Row, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn list(row: &Row, key: &str) -> Vec<String> {
    let each = row.get(key).and_then(Value::as_array);
    let each = each.into_iter().flatten().filter_map(Value::as_str);
    each.map(str::to_owned).collect()
}

fn known(row: &Row) -> Known {
    if row.get("parts").is_some_and(Value::is_array) {
        Known::Whole
    } else if row.get("turns").is_some_and(Value::is_number) {
        Known::Totals
    } else {
        Known::None
    }
}

impl Sum {
    // The minutes the task lay idle.
    fn idle(&self) -> f64 {
        IDLE.iter().filter_map(|c| self.by.get(*c)).sum()
    }

    // The minutes that held the task up: all but those.
    fn at_work(&self) -> f64 {
        self.minutes - self.idle()
    }

    fn line(&mut self, row: &Row) {
        let get = |k: &str| row.get(k).unwrap_or(&Value::Null);
        let map = |v: &Value| v.as_object().cloned().unwrap_or_default();
        self.turns += int(get("turns"));
        self.tokens += int(&get("tokens")["total"]);
        self.builds += int(get("builds"));
        let clock = get("minutes");
        self.minutes += clock["wall"].as_f64().unwrap_or(0.0);
        let idle = (UNATTRIBUTED.to_owned(), clock["unattributed"].clone());
        for (cat, min) in map(&clock["by"]).into_iter().chain([idle]) {
            *self.by.entry(cat).or_default() += min.as_f64().unwrap_or(0.0);
        }
        held::add(&mut self.held, get("held"));
        for (class, c) in map(get("activity")) {
            let e = self.activity.entry(class).or_default();
            *e = (e.0 + int(&c["turns"]), e.1 + int(&c["tokens"]["total"]));
        }
        for p in get("parts").as_array().into_iter().flatten() {
            let of = |k: &str| p[k].as_str().unwrap_or_default().to_owned();
            let e = self.agents.entry((of("agent"), of("model"))).or_default();
            e.0 += p["minutes"].as_f64().unwrap_or(0.0);
            let kinds = ["fresh", "cache_write", "cache_read", "output"];
            let each = [&p["turns"]].into_iter();
            for (s, n) in
                e.1.iter_mut()
                    .zip(each.chain(kinds.map(|k| &p["tokens"][k])))
            {
                *s += int(n);
            }
        }
    }

    fn add(&mut self, o: &Self) {
        self.minutes += o.minutes;
        self.turns += o.turns;
        self.tokens += o.tokens;
        self.builds += o.builds;
        for (k, v) in &o.by {
            *self.by.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.activity {
            let e = self.activity.entry(k.clone()).or_default();
            *e = (e.0 + v.0, e.1 + v.1);
        }
        for (k, v) in &o.agents {
            let e = self.agents.entry(k.clone()).or_default();
            e.0 += v.0;
            for (s, n) in e.1.iter_mut().zip(v.1) {
                *s += n;
            }
        }
    }
}

impl Sum {
    // Takes away `o`, the part of it that an earlier hand-in had already.
    fn less(&mut self, o: &Self) {
        self.minutes -= o.minutes;
        self.turns -= o.turns;
        self.tokens -= o.tokens;
        self.builds -= o.builds;
        for (k, v) in &o.by {
            self.by.entry(k.clone()).and_modify(|e| *e -= v);
        }
        // an older line has its builders' pauses under the other of the two idle names
        let over = self.by.get(UNATTRIBUTED).map_or(0.0, |m| m.min(0.0));
        for (name, more) in [(UNATTRIBUTED, -over), (super::parts::BETWEEN, over)] {
            *self.by.entry(name.to_owned()).or_default() += more;
        }
        for (k, v) in &o.activity {
            let e = self.activity.entry(k.clone());
            e.and_modify(|e| *e = (e.0 - v.0, e.1 - v.1));
        }
        for (k, v) in &o.held {
            let e = self.held.entry(k.clone());
            e.and_modify(|e| *e = (e.0 - v.0, e.1 - v.1));
        }
        for (k, v) in &o.agents {
            if let Some(e) = self.agents.get_mut(k) {
                e.0 -= v.0;
                for (s, n) in e.1.iter_mut().zip(v.1) {
                    *s -= n;
                }
            }
        }
    }
}

// The whole of the task whose rows of the log are `own`, and what it took since `since`: without the work of a hand-in before that, where a
// later one holds it again (S1839 was told with 37 min of four days earlier, S3059).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
fn whole_since(own: &[&Row], since: f64) -> Option<(Vec<String>, Known, Sum)> {
    let (mends, known, mut sum) = whole(own.to_vec())?;
    let before = |r: &&Row| ts(text(r, "utc")).is_ok_and(|t| t < since);
    let (old, new): (Vec<&Row>, Vec<&Row>) = own.iter().copied().partition(before);
    let again = new.iter().any(|r| !r.contains_key("after"));
    let earlier = whole(old).filter(|(_, k, _)| again && *k == known);
    // a line whose first transcripts were gone when it was written holds no more than its own work
    if let Some((_, _, old)) = earlier.filter(|e| e.2.turns < sum.turns) {
        sum.less(&old);
    }
    Some((mends, known, sum))
}

// The whole of the task whose rows of the log are `own`.
fn whole(mut own: Vec<&Row>) -> Option<(Vec<String>, Known, Sum)> {
    // stable: of two lines at one moment the later written stands, a `filled` one in place of the line it was filled in for
    own.sort_by_key(|r| text(r, "utc"));
    let last = own.iter().rposition(|r| !r.contains_key("after"))?;
    let at = text(own[last], "utc");
    let mut sum = Sum::default();
    sum.line(own[last]);
    // an `after` line says the line it follows; one at its very second may stand on either side of it
    let follows = own
        .iter()
        .filter(|r| text(r, "after") >= at && r.contains_key("after"));
    follows.for_each(|r| sum.line(r));
    Some((list(own[last], "for"), known(own[last]), sum))
}

fn key_of(row: &Row) -> Option<(String, String)> {
    let tasks = list(row, "tasks");
    (!tasks.is_empty()).then(|| (text(row, "feature").to_owned(), tasks.join(",")))
}

// What the tables are made from.
struct Read {
    // How many tasks were done.
    done: usize,
    tasks: Vec<Task>,
    // The repairs and fix rounds of `tasks` that are none of them.
    mends: Vec<Task>,
    // The tasks done with no line at all.
    missing: Vec<String>,
}

// The tasks a line's `key` names, each its feature's number and its id: `<feature>:<id>` is another feature's.
fn tasks_of((feature, tasks): &(String, String)) -> Vec<(String, String)> {
    let each = tasks_as_spelled(feature, tasks).into_iter();
    each.map(|(f, t)| (f, id_key(&t))).collect()
}

// Those tasks as the line spells them, each with the line's own feature.
fn as_written((feature, tasks): &(String, String)) -> Vec<(String, String)> {
    let each = tasks.split(',');
    each.map(|t| (feature.clone(), t.to_owned())).collect()
}

// Whether a line is a batch's fix-up, which no task of its batch is: each is named with its feature, and the builder is a fix-up's. A
// line with no parts does not say what its builder was, so the names alone tell.
fn fix_up(key: &(String, String), known: Known, sum: &Sum) -> bool {
    let by = || sum.agents.keys().any(|(agent, _)| agent == FIX_UP);
    key.1.split(',').all(|t| t.contains(':')) && (known != Known::Whole || by())
}

// A row that stands: the tasks it names, the row, and the tasks only a line left out named beside it.
type Stand = (Vec<(String, String)>, Task, Vec<String>);

// `lines` (each its feature and the tasks it names as it spells them, for so its transcripts were found, and its row) with the work
// that two of them hold in one row alone.
fn once(mut lines: Vec<(Vec<(String, String)>, Task)>) -> Vec<Task> {
    let rank = |(ids, t): &(Vec<_>, Task)| (t.known, t.sum.tokens, ids.len());
    lines.sort_by_key(|l| std::cmp::Reverse(rank(l)));
    let mut stand: Vec<Stand> = Vec::new();
    let mut out = Vec::new();
    for (ids, task) in lines {
        if stand.iter().any(|s| ids.iter().any(|i| s.0.contains(i))) {
            out.push(ids);
        } else {
            stand.push((ids, task, Vec::new()));
        }
    }
    // a task that only a line left out names, named by the row that shares its work
    for ids in out {
        let held = |i: &(String, String)| stand.iter().any(|s| s.0.contains(i));
        let (in_one, lone): (Vec<_>, Vec<_>) = ids.into_iter().partition(held);
        let host = stand.iter_mut().find(|s| s.0.contains(&in_one[0]));
        if let Some((ids, _, with)) = host {
            with.extend(lone.iter().map(|(f, t)| format!("{f} {t}")));
            ids.extend(lone.clone());
        }
    }
    let mut rows: Vec<Task> = Vec::new();
    for (_, mut task, with) in stand {
        if !with.is_empty() {
            task.name = format!("{} (with {})", task.name, with.join(", "));
        }
        rows.push(task);
    }
    rows.sort_by(|a, b| b.sum.at_work().total_cmp(&a.sum.at_work()));
    rows
}

// The tasks `done` (feature and id) as the log's `rows` have them, with what each took since `since`, `kind` a task's change kind by its
// feature's number and id.
fn read(
    rows: &[Row],
    done: &[(String, String)],
    since: f64,
    kind: &mut dyn FnMut(&str, &str) -> Option<String>,
) -> Read {
    // each task's rows found in one pass: the log holds thousands of tasks, and a pass for each took a minute (S2888)
    let mut keys: BTreeMap<(String, String), Vec<&Row>> = BTreeMap::new();
    for (row, key) in rows.iter().filter_map(|r| Some((r, key_of(r)?))) {
        keys.entry(key).or_default().push(row);
    }
    let mut window: BTreeSet<(String, String)> = done
        .iter()
        .map(|(f, t)| (number(f).to_owned(), id_key(t)))
        .collect();
    let (mut tasks, mut rest) = (Vec::new(), Vec::new());
    let mut logged = BTreeSet::new();
    for (key, own) in &keys {
        let ids = tasks_of(key);
        let ours = ids.iter().any(|i| window.contains(i));
        let whole = ours.then(|| whole_since(own, since)).flatten();
        let whole = whole.filter(|(_, known, sum)| !fix_up(key, *known, sum));
        let Some((mends, known, sum)) = whole else {
            rest.push((key, own));
            continue;
        };
        let kind = ids.iter().find_map(|(f, t)| kind(f, t));
        logged.extend(ids);
        let row = Task {
            name: format!("{} {}", key.0, key.1),
            key: format!("{} {}", key.0, key.1),
            mem: None,
            size: None,
            kind: kind.unwrap_or_else(|| "untagged".to_owned()),
            mends,
            known,
            sum,
        };
        tasks.push((as_written(key), row));
    }
    let lacks = |(f, t): &&(String, String)| !logged.contains(&(number(f).to_owned(), id_key(t)));
    let missing = done.iter().filter(lacks);
    let missing = missing.map(|(f, t)| format!("{} {t}", number(f))).collect();
    window.extend(logged);
    let of_window = |m: &String| {
        let (f, t) = m.split_once(':').unwrap_or_default();
        window.contains(&(f.to_owned(), id_key(t)))
    };
    let mut mends = Vec::new();
    for (key, own) in rest {
        // of the log's thousands of tasks nearly all name none of these, and are not added up
        let each = || key.1.split(',').map(str::to_owned);
        let named = own.iter().flat_map(|r| list(r, "for"));
        let ours = each().chain(named).any(|m| of_window(&m));
        let whole = ours.then(|| whole_since(own, since)).flatten();
        let Some((names, known, sum)) = whole else {
            continue;
        };
        let (name, kind, names) = if fix_up(key, known, &sum) {
            (key.0.clone(), FIX_UP, each().collect())
        } else if key.0 == "main" {
            (format!("{} {}", key.0, key.1), "repair", names)
        } else {
            (format!("{} {}", key.0, key.1), "fix round", names)
        };
        if names.iter().any(of_window) {
            let row = Task {
                name,
                key: format!("{} {}", key.0, key.1),
                mem: None,
                size: None,
                kind: kind.to_owned(),
                mends: names,
                known,
                sum,
            };
            mends.push((as_written(key), row));
        }
    }
    Read {
        done: done.len(),
        tasks: once(tasks),
        mends: once(mends),
        missing,
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a count of tokens, far under 2^52"
)]
fn float(n: i64) -> f64 {
    n as f64
}

// Millions, to the hundredth.
fn millions(n: f64) -> String {
    fixed(n / 1e6, 2)
}

fn share(x: f64, of: f64) -> String {
    if of > 0.0 {
        format!("{}%", fixed(100.0 * x / of, 1))
    } else {
        "-".to_owned()
    }
}

fn head(out: &mut String, columns: &[&str]) {
    let rule = "|---".repeat(columns.len());
    let _ = writeln!(out, "| {} |\n{rule}|", columns.join(" | "));
}

fn line(out: &mut String, cells: &[String]) {
    let _ = writeln!(out, "| {} |", cells.join(" | "));
}

// The row of `t`: what the log does not hold of it is a dash, never a zero.
fn task_row(out: &mut String, t: &Task) {
    let when = |least: Known, said: String| {
        if t.known >= least {
            said
        } else {
            "-".to_owned()
        }
    };
    let name = if t.mends.is_empty() {
        t.name.clone()
    } else {
        format!("{} (for {})", t.name, t.mends.join(", "))
    };
    let compile = t.sum.by.get(COMPILE).copied().unwrap_or(0.0);
    let cells = [
        name,
        t.kind.clone(),
        when(Known::Whole, fixed(t.sum.at_work(), 1)),
        when(Known::Whole, fixed(t.sum.idle(), 1)),
        when(Known::Totals, millions(float(t.sum.tokens))),
        when(Known::Totals, t.sum.turns.to_string()),
        when(Known::Whole, t.sum.builds.to_string()),
        when(Known::Whole, fixed(compile, 1)),
    ];
    let size = Size::cells(t.size.as_ref());
    line(out, &[&cells[..], &memory::cells(t), &size].concat());
}

// The minutes of `sum`, all of `tasks` added, by the categories of `make task-time`, the idle ones among them; each share with its standard error over
// the tasks.
fn categories(out: &mut String, sum: &Sum, tasks: &[&Task]) {
    let _ = writeln!(out, "\n### Minutes by category\n");
    head(out, &["category", "min", "share"]);
    let mut by: Vec<_> = sum.by.iter().filter(|(_, m)| **m > 0.0).collect();
    by.sort_by(|a, b| b.1.total_cmp(a.1));
    for (cat, m) in by {
        let each: Vec<_> = tasks
            .iter()
            .map(|t| (t.sum.by.get(cat).copied().unwrap_or(0.0), t.sum.minutes))
            .collect();
        let error = scatter::behind(scatter::ratio(&each).map(|e| 100.0 * e));
        let cells = [cat.clone(), fixed(*m, 1), share(*m, sum.minutes) + &error];
        line(out, &cells);
    }
}

// What `sum`'s tokens and turns went on.
fn went(out: &mut String, sum: &Sum) {
    let _ = writeln!(out, "\n### By agent (tokens in millions)\n");
    head(
        out,
        &[
            "agent",
            "model",
            "min (agents overlap)",
            "tokens",
            "share",
            "turns",
            "fresh",
            "cache written",
            "cache read",
            "output",
        ],
    );
    let total = |n: &[i64; 5]| float(n[1..].iter().sum());
    let all: f64 = sum.agents.values().map(|(_, n)| total(n)).sum();
    let mut agents: Vec<_> = sum.agents.iter().collect();
    agents.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
    for ((agent, model), (min, n)) in agents {
        let mut cells = vec![
            agent.clone(),
            model.clone(),
            fixed(*min, 1),
            millions(total(n)),
            share(total(n), all),
            n[0].to_string(),
        ];
        cells.extend(n[1..].iter().map(|x| millions(float(*x))));
        line(out, &cells);
    }
    let _ = writeln!(out, "\n### By what a turn was for (tokens in millions)\n");
    head(out, &["activity", "tokens", "share", "turns"]);
    let all: i64 = sum.activity.values().map(|(_, t)| t).sum();
    let mut activity: Vec<_> = sum.activity.iter().collect();
    activity.sort_by_key(|(_, (_, tokens))| -tokens);
    for (class, (turns, tokens)) in activity {
        let cells = [
            class.clone(),
            millions(float(*tokens)),
            share(float(*tokens), float(all)),
            turns.to_string(),
        ];
        line(out, &cells);
    }
}

// The task at each of the 10th percentile, the median and the 90th by the minutes that held it up (nearest rank) of `tasks`, longest first: each once,
// with all it is.
fn percentiles<'a>(tasks: &[&'a Task]) -> Vec<(String, &'a Task)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for (tenths, name) in [
        (1, "10th percentile"),
        (5, "median"),
        (9, "90th percentile"),
    ] {
        let rank = (tasks.len() * tenths).div_ceil(10);
        match out.last_mut().filter(|(r, _)| *r == rank) {
            Some((_, names)) => *names = format!("{names}, {name}"),
            None => out.push((rank, name.to_owned())),
        }
    }
    // the first rank is the shortest, the list's last
    let at = |rank: usize| tasks.len().checked_sub(rank).and_then(|i| tasks.get(i));
    let found = out.into_iter().filter(|(rank, _)| *rank > 0);
    found.filter_map(|(r, n)| Some((n, *at(r)?))).collect()
}

// The names of the tasks of which less than the whole is known, a line a reason.
fn unknown_named(out: &mut String, read: &Read) {
    let mut named = |what: &str, names: &[String]| {
        if !names.is_empty() {
            let _ = writeln!(out, "{what}: {}.\n", names.join("; "));
        }
    };
    let all = || read.tasks.iter().chain(&read.mends);
    let of = |k: Known| -> Vec<String> {
        let those = all().filter(|t| t.known == k);
        those.map(|t| t.name.clone()).collect()
    };
    named(
        &format!("No logged line, so in no figure below ({FILL})"),
        &read.missing,
    );
    named(
        &format!("A line that holds no figure, its transcripts not found ({FILL})"),
        &of(Known::None),
    );
    named(
        &format!("Turns and tokens logged but no minutes nor what they went on, so in the table of the tasks alone ({FILL})"),
        &of(Known::Totals),
    );
}

// The table of the tasks, and how many of them have a change with a size.
fn task_table(out: &mut String, read: &Read) {
    let all = || read.tasks.iter().chain(&read.mends);
    out.push_str("## The tasks, longest first (tokens in millions)\n\n");
    head(
        out,
        &[
            &[
                "task",
                "kind",
                "min held up",
                "min idle",
                "tokens",
                "turns",
                "builds",
                "build min",
                "peak GiB",
                "mean GiB",
            ][..],
            &HEADS,
        ]
        .concat(),
    );
    all().for_each(|t| task_row(out, t));
    let lack = read.tasks.iter().filter(|t| t.size.is_none()).count();
    let _ = writeln!(
        out,
        "\nRows of tasks whose change has no size found, a dash: {lack} of {}; with one: {}.",
        read.tasks.len(),
        read.tasks.len() - lack
    );
}

// The report over `window` from `read` and the log's `rows`.
fn render(read: &Read, rows: &[Row], window: (f64, f64), now: f64) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Time, turns and tokens, {} to {}\n\n{} task(s) done on develop, from the usage log; a task's figures are its whole, the work \
         before the window too. The report to show whoever asks what tasks take is `make ttt`: give the link that it prints.\n",
        iso_of(window.0),
        iso_of(window.1),
        read.done
    );
    unknown_named(&mut out, read);
    let all = || read.tasks.iter().chain(&read.mends);
    let timed: Vec<&Task> = read
        .tasks
        .iter()
        .filter(|t| t.known == Known::Whole)
        .collect();
    held::median(&mut out, &timed);
    task_table(&mut out, read);
    let mut sum = Sum::default();
    let whole: Vec<&Task> = all().filter(|t| t.known == Known::Whole).collect();
    whole.iter().for_each(|t| sum.add(&t.sum));
    let _ = writeln!(
        out,
        "\n## What they went on together\n\n{} min, {} million tokens, {} turns, {} builds.",
        fixed(sum.minutes, 1),
        millions(float(sum.tokens)),
        sum.turns,
        sum.builds
    );
    categories(&mut out, &sum, &whole);
    let held: Vec<f64> = timed.iter().map(|t| t.sum.at_work()).collect();
    went(&mut out, &sum);
    for (name, t) in percentiles(&timed) {
        // the 10th and 90th are read by no look and get none
        let error = scatter::median(&held).filter(|_| name.contains("median"));
        let _ = writeln!(
            out,
            "\n## The {name} task by the minutes that held it up: {} ({})\n\n{}{} min, {} million tokens, {} turns, {} builds. {}\n",
            t.name,
            t.kind,
            fixed(t.sum.at_work(), 1),
            scatter::behind(error),
            millions(float(t.sum.tokens)),
            t.sum.turns,
            t.sum.builds,
            Size::said(t.size.as_ref())
        );
        held::table(&mut out, &t.sum);
        went(&mut out, &t.sum);
    }
    let window_tasks: Vec<&Task> = read.tasks.iter().collect();
    memory::section(&mut out, &window_tasks);
    week(&mut out, rows, window, now);
    out.push_str(&hand_ins::said(rows, window, now));
    out
}

// Gives each of `read`'s rows but a fix-up's the size of its change, a bundle's that of all its tasks together. `since`: when the
// stretch told begins, a task's commits being looked for from [`sized::BACK_S`] before it.
// PROCESS: GATE_TIME_ATTRIBUTED.size_beside_time
fn sized(read: &mut Read, root: &Path, since: f64, sizes: Sizes) {
    let keys = |t: &Task| {
        let named = t.key.split_once(' ').filter(|_| t.kind != FIX_UP);
        let named = named.map(|(f, ids)| tasks_as_spelled(f, ids));
        named.unwrap_or_default()
    };
    let mut all: Vec<&mut Task> = read.tasks.iter_mut().chain(&mut read.mends).collect();
    all.retain(|t| !keys(t).is_empty());
    let asked: Vec<_> = all.iter().map(|t| keys(t)).collect();
    let of = sizes(root, &iso_of(since - sized::BACK_S), &asked);
    all.into_iter().zip(of).for_each(|(t, size)| t.size = size);
}

// The tasks `ids` of a line of `feature`, each its feature and its id as the line spells it: `<feature>:<id>` is another feature's.
fn tasks_as_spelled(feature: &str, ids: &str) -> Vec<(String, String)> {
    let one = |t: &str| {
        let (f, t) = t.split_once(':').unwrap_or((feature, t));
        (f.to_owned(), t.to_owned())
    };
    ids.split(',').map(one).collect()
}

fn common_of(root: &Path) -> Result<PathBuf, String> {
    karo_text::layout::common_dir(root)
        .ok_or_else(|| format!("{} is in no repository", root.display()))
}

// The report of `root`'s repository over `since` to `until` (none: `now`).
fn run(
    root: &Path,
    (since, until): (&str, &str),
    task: Option<(String, String)>,
    now: u64,
    sizes: Sizes,
) -> Result<String, String> {
    let common = common_of(root)?;
    let rows = log(&common);
    let mut lines: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut kind = |feature: &str, id: &str| {
        let of = lines.entry(feature.to_owned());
        let of = of.or_insert_with(|| change_kind::lines(root, feature));
        let tag = change_kind::of(of.get(&id_key(id))?)?.ok()?;
        Some(tag.written())
    };
    if let Some(of) = task {
        let own = held::rows_of(rows, &of);
        let mut got = read(&own, std::slice::from_ref(&of), f64::MIN, &mut kind);
        let first = own.iter().filter_map(|r| ts(text(r, "utc")).ok());
        if let Some(first) = first.reduce(f64::min) {
            sized(&mut got, root, first, sizes);
        }
        return held::of_task(&got, &of);
    }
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
    let done: Vec<(String, String)> = ticked::on_develop(root, (lo, hi))?
        .into_iter()
        .map(|(_, k)| k)
        .collect();
    let mut got = read(&rows, &done, lo - BACK_S, &mut kind);
    sized(&mut got, root, lo, sizes);
    let mem = memory::read(&common);
    let all = got.tasks.iter_mut().chain(&mut got.mends);
    all.for_each(|t| t.mem = mem.get(&t.key).copied());
    Ok(render(&got, &rows, (lo, hi), secs(now)))
}

// `karo-gate measure task-time-turns-and-tokens [--root <tree>] [--since 24h|last|ISO] [--until ISO] [--task <id> [--feature <feature>]]`: a
// task with no feature is a standalone one. `last` starts where the last
// `make task-time SINCE=last` ended, and leaves that marker where it is.
// PROCESS: TASK_USAGE_LOGGED.reported_from_log_alone
#[must_use]
pub fn cli(args: &[String], now: u64, sizes: Sizes) -> Reply {
    let specs = ["--since", "--until", "--root", "--task", "--feature"].map(Spec::value);
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => {
            let usage = format!("usage: karo-gate measure task-time-turns-and-tokens [--root <tree>] [--since 24h|last|ISO] [--until ISO] [--task <id> [--feature <feature>]]\n{why}\n");
            return reply(String::new(), usage, 2);
        }
    };
    let root = Path::new(p.text("--root", "."));
    let mut since = p.text("--since", "24h").to_owned();
    if since == "last" {
        since = asked::last(&asked::marker(root)).unwrap_or_else(|| "24h".to_owned());
    }
    let task = Some(p.text("--task", "")).filter(|t| !t.is_empty());
    let task = task.map(|t| {
        (
            number(p.text("--feature", "standalone")).to_owned(),
            t.to_owned(),
        )
    });
    match run(root, (&since, p.text("--until", "")), task, now, sizes) {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(
            String::new(),
            format!("task-time-turns-and-tokens: {why}\n"),
            1,
        ),
    }
}

#[cfg(test)]
mod tests;
