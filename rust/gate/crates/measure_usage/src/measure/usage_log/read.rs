// THE TRANSCRIPTS A TASK'S USAGE LINE IS READ FROM: which are the task's ([`Index`]), and what each holds ([`read`]) - its model turns,
// their tokens and tool calls, and when each call began and ended.
//
// A TASK'S are every transcript under the project's folders of `~/.claude/projects` whose prompt carries the task's `BUILDER-BRIEF` marker, or opens
// `CLOSE-OUT <feature> <task>` (its close-out's agents, `.claude/workflows/close-out.js`), and every agent under one of them. A prompt
// is every text before the first answer: a workflow's agent gets the user's request first and its own task second.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{BufRead as _, BufReader};
use std::ops::Bound;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use karo_base::soft_cap::object;
use karo_lane_facts::transcripts::{folders, life, once};
use karo_lane_facts::{builder_brief, builder_brief::Marker};
use memchr::memmem::Finder;
use serde_json::Value;

use super::super::events::ts;
use super::beside;
use super::rule_block::on_block;
use rows::{lines, whole, Message, Row, Usage, Whole};

pub mod rows;

// How many of a transcript's rows are read for its prompt. GUESS, a margin: a headless session's prompt comes after six rows, and a
// workflow agent's second text follows its first.
// PROCESS: NONE (a record's reading, no process decision)
const OPENING: usize = 24;
// A close-out's agent's first words.
const CLOSE_OUT: &str = "CLOSE-OUT ";

// Whose transcript one is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Head {
    Builder(Marker),
    // The feature's number, the task and the step (its ident first).
    CloseOut(String, String, String),
    Other,
}

// Every transcript of the project, each with its head.
pub struct Index {
    pub all: Vec<(PathBuf, Head)>,
    // Where in `all` those with no head of their own are, by their folder: taking every path apart for each builder was a fifth of a
    // report's instructions (534 T18).
    free: BTreeMap<PathBuf, Vec<usize>>,
}

// One transcript of a task's.
#[derive(Debug, Clone)]
pub struct Agent {
    pub head: Head,
    // Its `.meta.json`'s type; a session of its own has none, and is a `builder` where its brief says so.
    pub kind: String,
    // The session whose hooks write its calls' `Phase` lines.
    pub sid: String,
    pub turns: Vec<Turn>,
    pub calls: Vec<Call>,
}

// One model call, its streamed rows folded by message id, each figure its largest.
#[derive(Debug, Clone, Default)]
pub struct Turn {
    pub id: String,
    // What it answered: the last prompt or tool result before it.
    pub from: f64,
    // Its first row and its last.
    pub at: f64,
    pub to: f64,
    pub model: String,
    pub tok: Tok,
    // Its tool calls: the name, and the command, the path or nothing.
    pub uses: Vec<(String, String)>,
    // How many of its calls were for the six questions on a process change, one that wrote more counted by its part ([`super::rule_block::on_block`]).
    pub block: f64,
    // Whether a result it answered was a refused or failed call's, a wait not over ([`still_waited`]) being none.
    pub after_red: bool,
}

// A tool call.
#[derive(Debug, Clone, Default)]
pub struct Call {
    // The id its `PreToolUse` line carries too.
    pub id: String,
    pub tool: String,
    pub command: String,
    // The text of a script that the call wrote by the `Write` tool: the one file whose words are asked for later.
    pub wrote: String,
    // Its `description`, and the text of its message before it: what the builder said that it was for.
    pub description: String,
    pub said: String,
    // When its message was sent, until [`super::phases::Logged::started`] sets it to when the call began.
    pub t0: f64,
    // When its result came; none while it runs.
    pub t1: Option<f64>,
    // Whether its result said that the task's hand-in finished: the `make builder-done` itself, or the read of its output where the
    // harness had moved it to the background.
    pub handed_in: bool,
}

// Tokens by kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tok {
    pub fresh: i64,
    pub cache_write: i64,
    pub cache_read: i64,
    pub output: i64,
}

impl Tok {
    fn of(usage: &Usage) -> Self {
        let n = |figure: &Value| figure.as_i64().unwrap_or(0);
        Self {
            fresh: n(&usage.input_tokens),
            cache_write: n(&usage.cache_creation_input_tokens),
            cache_read: n(&usage.cache_read_input_tokens),
            output: n(&usage.output_tokens),
        }
    }

    #[must_use]
    pub fn plus(self, o: Self) -> Self {
        Self {
            fresh: self.fresh + o.fresh,
            cache_write: self.cache_write + o.cache_write,
            cache_read: self.cache_read + o.cache_read,
            output: self.output + o.output,
        }
    }

    fn most(self, o: Self) -> Self {
        Self {
            fresh: self.fresh.max(o.fresh),
            cache_write: self.cache_write.max(o.cache_write),
            cache_read: self.cache_read.max(o.cache_read),
            output: self.output.max(o.output),
        }
    }

    #[must_use]
    pub fn total(self) -> i64 {
        self.fresh + self.cache_write + self.cache_read + self.output
    }
}

// A feature's number, as a marker, a close-out and a log line may each spell it.
pub fn number(feature: &str) -> &str {
    feature.split('-').next().unwrap_or_default()
}

// The texts of a message's `content`, its tool blocks left out.
fn texts(content: &Value) -> Vec<&str> {
    match content {
        Value::String(t) => vec![t],
        Value::Array(blocks) => blocks.iter().filter_map(|b| b["text"].as_str()).collect(),
        _ => Vec::new(),
    }
}

// Whose `text` is: a marker on a line of its own, or a first line that opens [`CLOSE_OUT`] (the second, past a stand-in's `Read
// .claude/agents/...`), so a prompt that only quotes one is no close-out's.
fn head_of(text: &str) -> Option<Head> {
    if let Some(m) = builder_brief::parse(text) {
        return Some(Head::Builder(m));
    }
    let line = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(3)
        .find_map(|l| l.strip_prefix(CLOSE_OUT))?;
    let mut words = line.splitn(3, ' ').map(str::to_owned);
    let (feature, task) = (words.next()?, words.next()?);
    Some(Head::CloseOut(
        number(&feature).to_owned(),
        task,
        words.next().unwrap_or_default(),
    ))
}

// Whether a transcript's row, not yet parsed, may hold a head ([`head_of`]) or be the first answer, where the reading ends. The rest, long
// rows of instructions among them, are passed over unparsed: a sweep reads the opening of every transcript since its task began.
fn may_tell(row: &[u8]) -> bool {
    static WORDS: LazyLock<[Finder<'static>; 3]> =
        LazyLock::new(|| ["assistant", builder_brief::MARKER, CLOSE_OUT].map(Finder::new));
    WORDS.iter().any(|word| word.find(row).is_some())
}

// The head of the transcript at `path`, from its texts before the first answer.
fn head(path: &Path) -> Head {
    let (mut found, mut left) = (None, OPENING);
    lines(path, &mut |line| {
        left -= 1;
        let row = may_tell(line).then(|| serde_json::from_slice::<Whole>(line));
        if let Some(Ok(row)) = row {
            if row.kind == "assistant" {
                return false;
            }
            let mut texts = texts(&row.message.content).into_iter();
            found = texts.find_map(head_of);
        }
        found.is_none() && left > 0
    });
    found.unwrap_or(Head::Other)
}

// Every `.jsonl` under `dir` last written at or after `since`.
pub(super) fn walk(dir: &Path, since: f64, out: &mut Vec<PathBuf>) {
    for path in std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
    {
        if path.is_dir() {
            walk(&path, since, out);
        } else if path.extension().is_some_and(|x| x == "jsonl") && written(&path) >= since {
            out.push(path);
        }
    }
}

// The transcripts under each of `dirs` last written at or after `since`.
fn under_all(dirs: impl IntoIterator<Item = PathBuf>, since: f64) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for dir in dirs {
        walk(&dir, since, &mut all);
    }
    all
}

// When `path` was last written, in epoch seconds; 0 where that cannot be read.
pub fn written(path: &Path) -> f64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0.0, |d| d.as_secs_f64())
}

// The folder of the workflow whose agent's transcript `path` is; none for any other's.
fn flow(path: &Path) -> Option<&Path> {
    path.parent().filter(|d| {
        let up = d.parent().and_then(Path::file_name);
        up.is_some_and(|n| n == "workflows")
    })
}

impl Index {
    // The project's transcripts under each of `projects` ([`super::folders::projects`]) last written at or after `since`, each once.
    pub fn new(projects: &[PathBuf], since: f64) -> Self {
        let own = projects.iter().flat_map(|p| folders(p));
        Self::read(once(under_all(own, since)))
    }

    // Those of [`Self::new`] that were written in one of `spans`, each from its start to its end, none of the others opened: of a stretch nine
    // days old those were 17,500 of 18,400. One whose times cannot be read is kept.
    pub fn between(projects: &[PathBuf], spans: &[(f64, f64)]) -> Self {
        let own = projects.iter().flat_map(|p| folders(p));
        let since = spans.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
        let mut all = under_all(own, since);
        let of = |(from, to): (f64, f64)| spans.iter().any(|s| from <= s.1 && to >= s.0);
        // before one of two copies is taken: one written on after it was copied does not say when it began, and the other does
        all.retain(|p| life(p).is_none_or(of));
        Self::read(once(all))
    }

    // Every transcript under `projects`, whatever its folder is called: whose it is, [`super::sources`] tells. For tokens alone: a
    // trial's prompt may quote a task's brief. A copy is read too: there each message is counted once by its id.
    pub fn every(projects: &[PathBuf], since: f64) -> Self {
        let all = projects.iter().filter_map(|p| std::fs::read_dir(p).ok());
        let all = all.flatten().flatten();
        let mut all = under_all(all.map(|d| d.path()), since);
        all.sort();
        Self::read(all)
    }

    // Each of `paths` with its head.
    pub(super) fn read(paths: Vec<PathBuf>) -> Self {
        let heads = beside::each(&paths, |p| head(p));
        Self::made(paths.into_iter().zip(heads).collect())
    }

    fn made(all: Vec<(PathBuf, Head)>) -> Self {
        let mut free: BTreeMap<PathBuf, Vec<usize>> = BTreeMap::new();
        for (at, (path, head)) in all.iter().enumerate() {
            if *head == Head::Other {
                let folder = path.parent().unwrap_or(path);
                free.entry(folder.to_owned()).or_default().push(at);
            }
        }
        Self { all, free }
    }

    // Those of the one project directory `dir`.
    pub fn of_project(dir: &Path, since: f64) -> Self {
        Self::read(under_all([dir.to_path_buf()], since))
    }

    // The transcripts the tasks' lines are read from, each last written at or after `since`, a time no transcript of theirs is older
    // than. A builder's workflow is read whole whatever its times: whose fix round the builder is, an agent done before it may say.
    pub fn with_flows(projects: &[PathBuf], since: f64) -> Self {
        let mut all = Self::new(projects, since).all;
        let builders = all.iter().filter(|(_, h)| matches!(h, Head::Builder(_)));
        let flows: BTreeSet<&Path> = builders.filter_map(|(p, _)| flow(p)).collect();
        let mut beside = Vec::new();
        for dir in flows {
            walk(dir, 0.0, &mut beside);
        }
        beside.retain(|p| all.iter().all(|(q, _)| q != p));
        all.extend(beside.into_iter().map(|p| (p.clone(), head(&p))));
        all.sort_by(|a, b| a.0.cmp(&b.0));
        Self::made(all)
    }

    // When the oldest of them was last written; one whose time cannot be read, deleted since it was listed, is not asked.
    pub fn oldest(&self) -> f64 {
        let times = self.all.iter().map(|(p, _)| written(p));
        times.filter(|t| *t > 0.0).fold(f64::MAX, f64::min)
    }

    // Each task a builder was briefed on: its feature's number and its tasks as the marker gives them.
    pub fn briefed(&self) -> BTreeSet<(String, String)> {
        let of = |h: &Head| match h {
            Head::Builder(m) => Some((number(&m.feature).to_owned(), m.task.clone())),
            _ => None,
        };
        self.all.iter().filter_map(|(_, h)| of(h)).collect()
    }

    // Every hand-in asked in any of them, a session's among them, and when.
    pub fn asked(&self) -> Vec<(String, Vec<String>, f64)> {
        let mut out = Vec::new();
        for file in self
            .all
            .iter()
            .filter_map(|(p, _)| std::fs::File::open(p).ok())
        {
            for line in BufReader::new(file).lines().map_while(Result::ok) {
                if !line.contains("make builder-done") || !line.contains("\"tool_use\"") {
                    continue;
                }
                let row: Value = serde_json::from_str(&line).unwrap_or_default();
                let Some(at) = row["timestamp"].as_str().and_then(|t| ts(t).ok()) else {
                    continue;
                };
                let blocks = row["message"]["content"].as_array().into_iter().flatten();
                let commands = blocks.map(|b| said(&b["input"])).filter(|c| asks(c));
                out.extend(commands.flat_map(|c| hand_ins(&c)).map(|(f, t)| (f, t, at)));
            }
        }
        out
    }

    // The transcripts of one of `tasks` of `feature` (its number), each with its head.
    pub fn of(&self, feature: &str, tasks: &[String]) -> Vec<&(PathBuf, Head)> {
        let mine = |t: &str| tasks.iter().any(|w| w == t);
        let ours = |(_, h): &&(PathBuf, Head)| match h {
            Head::Builder(m) => number(&m.feature) == feature && m.task.split(',').any(mine),
            Head::CloseOut(f, t, _) => f == feature && mine(t),
            Head::Other => false,
        };
        let mut found = BTreeSet::new();
        let mut todo: Vec<&(PathBuf, Head)> = self.all.iter().filter(ours).collect();
        let mut out = Vec::new();
        while let Some(one) = todo.pop() {
            if found.insert(&one.0) {
                out.push(one);
                todo.extend(self.under(&one.0));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    // The transcripts `path`'s agent started: a session's whole `subagents` folder, a subagent's own by the parent their `.meta.json`
    // names. One with a head of its own is its own task's, found by it.
    fn under(&self, path: &Path) -> Vec<&(PathBuf, Head)> {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let each = |of: &Vec<usize>| of.iter().map(|at| &self.all[*at]).collect::<Vec<_>>();
        let Some(agent) = stem.strip_prefix("agent-") else {
            let folder = path.with_extension("");
            // a path's order is its parts', so the folders under one follow it
            let from = (Bound::Included(folder.as_path()), Bound::Unbounded);
            let under = self.free.range::<Path, _>(from);
            let under = under.take_while(|(f, _)| f.starts_with(&folder));
            return under.flat_map(|(_, of)| each(of)).collect();
        };
        let beside = path.parent().and_then(|f| self.free.get(f));
        beside
            .map(each)
            .into_iter()
            .flatten()
            .filter(|(p, _)| meta(p, "parentAgentId") == agent)
            .collect()
    }

    // The task whose close-out started the builder at `path`: the one its workflow's other agents name.
    pub fn fix_round_of(&self, path: &Path) -> Option<(String, String)> {
        let dir = flow(path)?;
        self.all.iter().find_map(|(p, h)| match h {
            Head::CloseOut(f, t, _) if p.parent() == Some(dir) => Some((f.clone(), t.clone())),
            _ => None,
        })
    }
}

// A text of `path`'s `.meta.json`, empty where it has none.
pub fn meta(path: &Path, key: &str) -> String {
    let meta = object(&path.with_extension("meta.json"));
    let text = meta.get(key).and_then(Value::as_str);
    text.unwrap_or_default().to_owned()
}

// The session a transcript's calls are logged under: the folder above `subagents`, else its own name.
pub fn session(path: &Path) -> String {
    let folder = path
        .ancestors()
        .find(|a| a.file_name().is_some_and(|n| n == "subagents"))
        .and_then(Path::parent);
    let of = folder.unwrap_or(path).file_stem().unwrap_or_default();
    of.to_string_lossy().into_owned()
}

// What of a tool call's input the rules read: a command, or the file written or read.
fn said(input: &Value) -> String {
    let text = |k: &str| input[k].as_str();
    text("command")
        .or_else(|| text("file_path"))
        .unwrap_or_default()
        .to_owned()
}

// The text that a tool call wrote to `file`, where that is a script.
fn script_text(input: &Value, file: &str) -> String {
    let script = [".sh", ".py", ".pl"].iter().any(|e| file.ends_with(e));
    let text = input["content"].as_str().filter(|_| script);
    text.unwrap_or_default().to_owned()
}

// Whether `command` asks a hand-in, and not only to bring work onto `staging`.
fn asks(command: &str) -> bool {
    command.contains("make builder-done") && !command.contains("ONTO_STAGING")
}

// What a command gives `make builder-done` as `name=`, its first word, quotes off.
fn given<'a>(words: &'a str, name: &str) -> Option<&'a str> {
    let word = words.split_whitespace().find_map(|w| w.strip_prefix(name));
    word.map(|w| w.trim_matches(['"', '\'']))
}

// Every hand-in `command` asks: the feature's number and the tasks.
fn hand_ins(command: &str) -> Vec<(String, Vec<String>)> {
    let asked = command.split("make builder-done").skip(1);
    let named = asked.filter_map(|words| Some((given(words, "F=")?, given(words, "T=")?)));
    let of = |(f, t): (&str, &str)| {
        (
            number(f).to_owned(),
            t.split(',').map(str::to_owned).collect(),
        )
    };
    named.map(of).collect()
}

// Whether `text` holds the line of a hand-in that finished: a commit made (a task's, a fix-up's, a repair's, a withdrawal's) or a
// repair answered moot, of the tree `tree` where the transcript's marker names one, so another builder's line read in a log is not it.
fn finished(text: &str, tree: &str) -> bool {
    let done = [" committed as ", " answered moot"];
    let says = |l: &str| {
        let line = l.trim_start().strip_prefix("builder-done: ");
        line.is_some_and(|l| {
            !l.starts_with("refused") && l.contains(tree) && done.iter().any(|w| l.contains(w))
        })
    };
    text.lines().any(says)
}

// Whether a turn's `text` is a builder's headline saying it handed in (the report form `builder-green.sh` prints).
fn headline(text: &str) -> bool {
    let mut lines = text.lines();
    lines.any(|l| l.starts_with("STATE: ") && l.contains("; handed in: "))
}

// What a call says whose wait ended before what it waits on: a check or a hand-in that goes on without it
// (`rust/guard/builders/src/guards/last_run_hooks`), and a review not answered yet (`rust/gate/crates/wait_reply`).
const WAITS_ON: [&str; 2] = [
    "last-run: this call was stopped, ",
    "wait-reply: no final reply yet",
];

// Whether a failed call's `text` says that it only waits on. The builders' rules have them ask so, `timeout 170 make ...` again and
// again, so its exit is no red: a red of the check comes with the call that sees its end (S2398).
fn still_waited(text: &str) -> bool {
    let says = |l: &str| WAITS_ON.iter().any(|w| l.starts_with(w));
    text.lines().any(says)
}

// A tool result's text.
pub fn result_text(block: &Value) -> String {
    match &block["content"] {
        Value::String(t) => t.clone(),
        other => texts(other).join("\n"),
    }
}

// [`on_block`], or nothing in its place.
type Block = fn(&str, &Value) -> f64;

// A transcript being read into its agent's turns and calls.
struct Rows {
    agent: Agent,
    of_turn: HashMap<String, usize>,
    of_call: HashMap<String, usize>,
    from: Option<f64>,
    red: bool,
    // the text of the message being read
    words: String,
    // how much of a call was the process block's
    block: Block,
    // the last hand-in asked, and whether one is known to have finished
    asked: Option<usize>,
    done: bool,
}

impl Rows {
    // A row of the user's side at `at`, whose text is `line`: the results of calls, a hand-in's told by `tree`. What a result says is asked of one
    // that failed, and once a hand-in was asked, so the row is read with its texts for those alone.
    fn user(&mut self, message: &Message, line: &[u8], at: f64, tree: &str) {
        let blocks = &message.content.0;
        let asks = self.asked.is_some() || blocks.iter().any(|b| b.is_error == true);
        let texts = if asks { whole(line) } else { Value::Null };
        let mut failed = false;
        for (n, b) in blocks.iter().enumerate() {
            if b.kind != "tool_result" {
                continue;
            }
            failed |= b.is_error == true && !still_waited(&result_text(&texts[n]));
            let id = b.tool_use_id.as_str().unwrap_or_default();
            if let Some(&i) = self.of_call.get(id) {
                let call = &mut self.agent.calls[i];
                call.t1 = Some(at);
                call.handed_in = self.asked.is_some() && finished(&result_text(&texts[n]), tree);
                self.done |= call.handed_in;
            }
        }
        self.red |= failed;
        self.from = Some(at);
    }

    // A row of the model's side at `at`: its turn, its words and its calls.
    fn assistant(&mut self, message: &Message, usage: &Usage, at: f64) {
        let blocks = &message.content.0;
        let Some(id) = message.id.as_str() else {
            return;
        };
        let next = self.agent.turns.len();
        let i = *self.of_turn.entry(id.to_owned()).or_insert(next);
        if i == next {
            self.words.clear();
            self.agent.turns.push(Turn {
                id: id.to_owned(),
                from: self.from.unwrap_or(at).min(at),
                at,
                model: message.model.as_str().unwrap_or("unknown").to_owned(),
                after_red: std::mem::take(&mut self.red),
                ..Turn::default()
            });
        }
        let turn = &mut self.agent.turns[i];
        turn.to = turn.to.max(at);
        turn.tok = turn.tok.most(Tok::of(usage));
        // its output never read here, the headline alone tells: the hand-in is the last one asked
        if let Some(i) = self.asked.filter(|_| !self.done) {
            self.done = blocks.iter().filter_map(|b| b.text.as_str()).any(headline);
            self.agent.calls[i].handed_in = self.done;
        }
        for b in blocks {
            if let Some(text) = b.text.as_str() {
                self.words.push_str(text);
                self.words.push('\n');
            }
            if b.kind != "tool_use" {
                continue;
            }
            let text = |of: &Value| of.as_str().unwrap_or_default().to_owned();
            let (tool, command) = (text(&b.name), said(&b.input));
            turn.block += (self.block)(&command, &b.input);
            turn.uses.push((tool.clone(), command.clone()));
            if asks(&command) {
                self.asked = Some(self.agent.calls.len());
            }
            self.of_call.insert(text(&b.id), self.agent.calls.len());
            self.agent.calls.push(Call {
                id: text(&b.id),
                tool,
                wrote: script_text(&b.input, &command),
                command,
                description: text(&b.input["description"]),
                said: self.words.clone(),
                t0: at,
                ..Call::default()
            });
        }
    }
}

// The transcript at `path` of head `head`: its turns and calls. A row that does not parse (the last of one being written) is skipped.
fn read((path, head): &(PathBuf, Head), block: Block) -> Agent {
    let agent = Agent {
        head: head.clone(),
        kind: match (meta(path, "agentType"), head) {
            (none, Head::Builder(_)) if none.is_empty() => "builder".to_owned(),
            (none, _) if none.is_empty() => super::UNKNOWN.to_owned(),
            (kind, _) => kind,
        },
        sid: session(path),
        turns: Vec::new(),
        calls: Vec::new(),
    };
    let mut of = Rows {
        agent,
        of_turn: HashMap::new(),
        of_call: HashMap::new(),
        from: None,
        red: false,
        words: String::new(),
        block,
        asked: None,
        done: false,
    };
    let tree = match head {
        Head::Builder(m) => m.tree.display().to_string(),
        _ => String::new(),
    };
    let sides = ["\"type\":\"assistant\"", "\"type\":\"user\""].map(Finder::new);
    lines(path, &mut |line| {
        // the other rows, a third of the bytes, are never parsed
        if sides.iter().all(|side| side.find(line).is_none()) {
            return true;
        }
        let row: Row = serde_json::from_slice(line).unwrap_or_default();
        if let Ok(at) = ts(&row.timestamp) {
            match (row.kind.as_str(), &row.message.usage) {
                ("user", _) => of.user(&row.message, line, at, &tree),
                ("assistant", Some(usage)) => of.assistant(&row.message, usage, at),
                _ => {}
            }
        }
        true
    });
    of.agent
}

// The agents of `found`, in the order they began, each message counted once: a session resumed into a new transcript opens with the
// rows of the one before.
pub fn agents(found: &[&(PathBuf, Head)]) -> Vec<Agent> {
    each(found, on_block)
}

// The same for a report that does not tell what the questions on a process change took: no call is looked through for them ([`Turn::block`] is 0).
pub fn agents_alone(found: &[&(PathBuf, Head)]) -> Vec<Agent> {
    each(found, |_, _| 0.0)
}

// Each is read beside the others: only a message met twice is asked of them all, and that comes after.
fn each(found: &[&(PathBuf, Head)], block: Block) -> Vec<Agent> {
    let mut all: Vec<Agent> = beside::each(found, |one| read(one, block));
    let start = |a: &Agent| a.turns.first().map_or(f64::MAX, |t| t.at);
    all.sort_by(|a, b| start(a).total_cmp(&start(b)));
    let mut seen = HashSet::new();
    for agent in &mut all {
        agent.turns.retain(|t| seen.insert(t.id.clone()));
    }
    all
}

#[cfg(test)]
mod tests;
