// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts`
// A key account's month-to-date spend. Each builder launch the runner recorded on that account this month
// (`karo_lane_facts::launched`, its `account` field, written by `super::super::alone::start`) is matched to its session's
// transcript: the first in the tree's directory under `projects` whose first timestamp is at or after the launch and within
// [`WITHIN_S`] of it. The transcript's assistant turns are priced by their usage at the list prices ([`price`]), each message once. The
// transcripts of the session's sub-agents (`<session>/subagents/*.jsonl`: a builder's plan review, its message-check) are counted
// too, since they are billed to the same key.
//
// Each transcript's tokens by model are kept in [`CACHE`] with its size and counted again only once that changes; otherwise every
// dispatch would read all of the month's transcripts again. Tokens are kept, never dollars: a price put right then reaches what was
// counted before it, and an entry that holds dollars alone (written before S1079) is counted again.

// A session resumed on another account (`super::refused`) has one transcript and a launch for each account, the later ones naming it
// (their `session`). Each launch is counted from its own start to the next launch of that session, so no dollar is put on two keys.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use karo_gate_measure_usage::measure::usage_log::list_prices::{price, Unlisted};
use serde_json::{json, Map, Value};

// The longest a launch's session takes to write its first line.
// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spend_from_transcripts`
pub const WITHIN_S: f64 = 600.0;
// The tokens already counted, by transcript, in the lane's agents' directory.
pub const CACHE: &str = "key-spend.json";
// A message's counts in the transcript, in the order [`Tokens`] has them.
const FIELDS: [&str; 4] = [
    "input_tokens",
    "cache_creation_input_tokens",
    "cache_read_input_tokens",
    "output_tokens",
];

// Tokens by model: fresh, cache written, cache read, output.
type Tokens = BTreeMap<String, [u64; 4]>;

// The part of a transcript that one launch paid for, by its records' times; the whole where neither end is given.
#[derive(Clone, Copy, Default)]
struct Span<'a> {
    from: Option<&'a str>,
    until: Option<&'a str>,
}

impl Span<'_> {
    // Whether a record of the time `at` is in it, whole seconds compared.
    fn holds(self, at: &str) -> bool {
        let whole = |t: &str| t.get(..19).unwrap_or_default().to_owned();
        let at = whole(at);
        self.from.is_none_or(|f| at >= whole(f)) && self.until.is_none_or(|u| at < whole(u))
    }

    // What the cache keeps its tokens under, for the transcript `file`.
    fn key(self, file: &Path) -> String {
        let file = file.to_string_lossy();
        match (self.from, self.until) {
            (None, None) => file.into_owned(),
            (from, until) => format!(
                "{file} {}..{}",
                from.unwrap_or_default(),
                until.unwrap_or_default()
            ),
        }
    }
}

// What was spent: the dollars, and each model with no price of its own beside the one it was priced as.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Spent {
    pub usd: f64,
    pub unlisted: Unlisted,
}

impl Spent {
    // Adds `tokens` at the list prices, a cache write at the 5-minute one.
    fn add(&mut self, tokens: &Tokens) {
        for (model, [fresh, write, read, output]) in tokens {
            let p = price(model);
            if !p.own {
                self.unlisted.insert(model.clone(), p.row);
            }
            let [fresh_usd, write_usd, _, read_usd, output_usd] = p.dollars;
            let each = [
                (fresh, fresh_usd),
                (write, write_usd),
                (read, read_usd),
                (output, output_usd),
            ];
            #[expect(clippy::cast_precision_loss, reason = "token counts far under 2^52")]
            let sum: f64 = each.iter().map(|(n, usd)| **n as f64 * usd).sum();
            self.usd += sum / 1e6;
        }
    }
}

// The directory of Claude Code's transcripts in the runner's environment `env`: `$CLAUDE_CONFIG_DIR/projects`, else
// `$HOME/.claude/projects`.
#[must_use]
pub fn projects(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| env("HOME").map(|h| Path::new(&h).join(".claude")))
        .map(|d| d.join("projects"))
}

// The launches recorded in the clone of `common`, and in the one beside it where two projects are worked: a key's budget is one for both.
// PROCESS: `POOL_TREES_KEPT_BUSY.two_projects_one_scheduler`
pub(super) fn launches(common: &Path, pair: Option<&karo_lane::pair::Pair>) -> String {
    let of = |common: &Path| {
        std::fs::read_to_string(karo_lane_facts::launched::path(common)).unwrap_or_default()
    };
    let beside = pair.map_or_else(String::new, |p| of(p.beside(common)));
    format!("{}\n{beside}", of(common))
}

// The launches of [`launches`], each line that reads.
fn rows(common: &Path) -> Vec<Value> {
    launches(common, karo_lane::pair::of(common).as_ref())
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// The transcript of each of `account`'s launches among `rows` begun in the keys' month `month`, and the part of it that launch paid for.
fn parts<'a>(
    rows: &'a [Value],
    projects: &'a Path,
    account: &'a str,
    month: &'a str,
) -> impl Iterator<Item = (PathBuf, Span<'a>)> + 'a {
    rows.iter().filter_map(move |l| {
        let utc = l["utc"].as_str().unwrap_or_default();
        if l["account"] != account || super::month::of(utc) != month {
            return None;
        }
        let session = session_of(projects, l)?;
        let id = session.file_stem().unwrap_or_default().to_string_lossy();
        let later = rows.iter().filter(|r| r["session"] == id.as_ref());
        let later = later.filter_map(|r| r["utc"].as_str());
        let span = Span {
            from: l["session"].as_str().map(|_| utc),
            until: later.filter(|u| *u > utc).min(),
        };
        Some((session, span))
    })
}

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over`
// Whether `account`'s key had served a request before `at`, in the keys' month `at` is in: a turn with tokens in the part of a transcript
// that one of its launches of that month paid for. Launches are read until one is found, and none begun after `at`.
#[must_use]
pub fn served(common: &Path, projects: Option<&Path>, account: &str, at: &str) -> bool {
    let Some(projects) = projects else {
        return false;
    };
    let mut rows = rows(common);
    rows.retain(|l| l["utc"].as_str().is_some_and(|u| u < at));
    let month = super::month::of(at);
    let found = parts(&rows, projects, account, &month).any(|(session, span)| {
        let until = span.until.or(Some(at));
        files(&session).iter().any(|f| {
            let text = std::fs::read_to_string(f).unwrap_or_default();
            !count(&text, Span { until, ..span }).is_empty()
        })
    });
    found
}

// What this month so far was spent by `account`'s builders in the clone of `common`, the launches begun in the keys' month `month` (`YYYY-MM`, [`super::month`]) counted; nothing where
// `projects` is unknown.
#[must_use]
pub fn spent(common: &Path, projects: Option<&Path>, account: &str, month: &str) -> Spent {
    let mut spent = Spent::default();
    let Some(projects) = projects else {
        return spent;
    };
    let rows = rows(common);
    let cache_file = karo_lane_facts::launched::path(common).with_file_name(CACHE);
    let mut cache: Map<String, Value> = std::fs::read_to_string(&cache_file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let before = cache.clone();
    for (session, span) in parts(&rows, projects, account, month) {
        for f in files(&session) {
            spent.add(&cached(&mut cache, &f, span));
        }
    }
    if cache != before {
        // a cache that cannot be written is read again next time, never a wrong sum
        let _ = std::fs::write(&cache_file, Value::Object(cache).to_string());
    }
    spent
}

// What the session of the transcript `session` spent, its sub-agents with it, whoever paid.
#[must_use]
pub fn of_session(session: &Path) -> Spent {
    let mut spent = Spent::default();
    for f in files(session) {
        let text = std::fs::read_to_string(f).unwrap_or_default();
        spent.add(&count(&text, Span::default()));
    }
    spent
}

// The transcript of the launch `row`: the session it resumed, else the one it began ([`transcript`]).
#[must_use]
pub fn session_of(projects: &Path, row: &Value) -> Option<PathBuf> {
    let tree = row["tree"].as_str().unwrap_or_default();
    let Some(id) = row["session"].as_str() else {
        return transcript(projects, tree, row["utc"].as_str().unwrap_or_default());
    };
    let file = folder(projects, tree).join(format!("{id}.jsonl"));
    file.is_file().then_some(file)
}

// The directory of `projects` that holds the transcripts of the sessions started in `tree`.
fn folder(projects: &Path, tree: &str) -> PathBuf {
    projects.join(tree.replace(['/', '.'], "-"))
}

// The session transcript of a launch into `tree` at `utc` under `projects` (see the module's comment); none where none is found.
#[must_use]
pub fn transcript(projects: &Path, tree: &str, utc: &str) -> Option<PathBuf> {
    let dir = folder(projects, tree);
    let t0 = karo_os::iso::epoch(utc);
    let entries = std::fs::read_dir(dir).ok()?;
    entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .filter_map(|p| first_at(&p).map(|at| (at, p)))
        .filter(|(at, _)| *at >= t0 && *at <= t0 + WITHIN_S)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
}

// The epoch second of the first timestamp in the transcript `file` (its fraction dropped); none where none reads.
fn first_at(file: &Path) -> Option<f64> {
    use std::io::BufRead as _;
    let f = std::fs::File::open(file).ok()?;
    std::io::BufReader::new(f)
        .lines()
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .find_map(|v| {
            let t = v["timestamp"].as_str()?;
            let whole = format!("{}Z", t.get(..19)?);
            Some(karo_os::iso::epoch(&whole)).filter(|e| *e > 0.0)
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

// The tokens of transcript `file`, from `cache` where its bytes are the cached ones, else counted and cached.
fn cached(cache: &mut Map<String, Value>, file: &Path, span: Span<'_>) -> Tokens {
    let bytes = std::fs::metadata(file).map_or(0, |m| m.len());
    let key = span.key(file);
    if let Some(tokens) = cache
        .get(&key)
        .filter(|c| c["bytes"] == bytes)
        .and_then(|c| serde_json::from_value(c["tokens"].clone()).ok())
    {
        return tokens;
    }
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let tokens = count(&text, span);
    cache.insert(key, json!({"bytes": bytes, "tokens": tokens}));
    tokens
}

// The tokens of a transcript's text within `span` by model: each assistant message once (by its id), one of no tokens left out (Claude Code writes
// its own notices as messages of a model `<synthetic>`).
fn count(text: &str, span: Span<'_>) -> Tokens {
    let mut seen = HashSet::new();
    let mut tokens = Tokens::new();
    for r in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let m = &r["message"];
        let at = r["timestamp"].as_str().unwrap_or_default();
        if r["type"] != "assistant" || !span.holds(at) || !seen.insert(m["id"].to_string()) {
            continue;
        }
        let each = FIELDS.map(|f| m["usage"][f].as_u64().unwrap_or(0));
        if each == [0; 4] {
            continue;
        }
        let model = m["model"].as_str().unwrap_or("a model not named");
        let sum = tokens.entry(model.to_owned()).or_default();
        for (s, n) in sum.iter_mut().zip(each) {
            *s += n;
        }
    }
    tokens
}
