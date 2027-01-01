// THE RUNS OF EVERY STEP, from the logs that stand already: the timed lines of the event logs and the calls that ran a command, the lane's log for the
// checks of promotion, and the times that the hooks keep of themselves. Nothing is timed for it.
//
// Every log is read on to its end, though only runs that ended by `until` are given: a run that goes on over midnight is told by its last
// line, and belongs to the day it ended.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
//
// A builder who changes what is counted reads 14 days with the old program and the new, and waits for both: each piece of a log is told by a thread of its own.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use karo_lane_facts::machine_load::ran::start;
use karo_os::guard_times::{self, Counted};
use karo_os::iso::{parse, utc};
use karo_text::names::{lane_dir, LANE_LOG, STOP_TIMING};
use serde_json::Value;

use super::day::count;
use super::line::{peek, Line};
use super::settings::{fits, Settings};
use super::worked::{self, By, Command, Part, Worked};

// The event logs' folder, under the git common directory.
const EVENTS: &str = "karo-events";
// How far before the first day a log is read from, for the lines of a run that began before it.
// PROCESS: GUESS
const BACK_S: f64 = 7200.0;
// How many pieces of a log are read at once, and the bytes of one: some 2,000 lines, 0.3 s of work for a builder's program. Few enough that the machine's
// other work keeps its cores.
// PROCESS: GUESS
const THREADS: usize = 8;
// PROCESS: GUESS
const PIECE: u64 = if cfg!(test) { 1 << 10 } else { 1 << 20 };

// One run of a step.
#[derive(Debug, Clone)]
pub struct Run {
    pub step: Arc<str>,
    pub from: f64,
    pub to: f64,
    // what it took, which is less than its span where the machine slept
    pub secs: f64,
    // it ended in a failure or a refusal, so its time is not what the step's work takes
    pub red: bool,
    pub waited: bool,
    pub cpu: Option<f64>,
    // how much of `secs` went to its own work, where its line says so: other work took turns with it for the rest
    pub worked: Option<f64>,
    // what finds it again in its log
    pub id: Arc<str>,
    // for each of the settings' amounts, how many times as long as one of it the run may take, one at the least
    pub of: Vec<(Arc<str>, f64)>,
    pub fields: Vec<(Arc<str>, Arc<str>)>,
    // what tells how many it was of, where its own line does not
    pub by: By,
}

// Each text once, however many runs hold it.
#[derive(Default)]
struct Words(HashMap<String, Arc<str>>);

impl Words {
    fn of(&mut self, word: &str) -> Arc<str> {
        if let Some(known) = self.0.get(word) {
            return Arc::clone(known);
        }
        let new: Arc<str> = word.into();
        self.0.insert(word.to_owned(), Arc::clone(&new));
        new
    }
}

struct Reader<'a> {
    set: &'a Settings,
    words: Words,
    runs: Vec<Run>,
    // the lines of whole commands, by step, tree and run
    wholes: Vec<(String, Run)>,
    // the runs of the followed commands, from the first line to the last: by command, session and tree, then by the run's id
    followed: BTreeMap<String, BTreeMap<Arc<str>, Run>>,
    // the lines before and after such runs, by command, session and tree
    about: BTreeMap<String, Vec<(f64, About)>>,
    // the calls that went on in the background, by their ids, and those that a session sat through
    moved: BTreeSet<String>,
    calls: Vec<(String, Run)>,
    worked: Worked,
    // the lines that hold no whole JSON
    cut: usize,
}

// What stands about a followed run by the clock: where a call began, where a run did, where a call ended.
enum About {
    Begun,
    Run(Arc<str>),
    Ended,
}

// What was read, and what of it could not be judged, in words.
pub struct Read {
    pub runs: Vec<Run>,
    pub counted: Vec<Counted>,
    pub left: Vec<String>,
}

// Every run that ended from `from` to `until`, in UTC seconds; `hooks` is the folder of the hooks' own times.
#[must_use]
pub fn runs(common: &Path, hooks: &Path, set: &Settings, (from, until): (f64, f64)) -> Read {
    let mut r = Reader::new(set);
    let mut left = Vec::new();
    let logs = std::fs::read_dir(common.join(EVENTS));
    if logs.is_err() {
        left.push("no event logs stand there".to_owned());
    }
    let mut logs: Vec<_> = logs
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path())
        .collect();
    logs.retain(|f| f.extension().is_some_and(|e| e == "jsonl") && written(f) >= from);
    logs.sort();
    for log in logs {
        if let Err(e) = r.events(&log, from - BACK_S) {
            left.push(format!("{}: {e}", log.display()));
        }
    }
    r.lane(&lane_dir(common).join(LANE_LOG));
    let counted = guard_times::read(hooks, (from, until));
    let slow_alone = r.hooks(hooks, (from, until), &counted);
    if slow_alone > 0 {
        left.push(format!("{slow_alone} times of hooks from before their quick runs were counted, so that their usual time is not known"));
    }
    if r.cut > 0 {
        left.push(format!(
            "{} lines of the event logs that do not read",
            r.cut
        ));
    }
    r.whole();
    let wholes = once(std::mem::take(&mut r.wholes));
    r.runs.extend(wholes);
    let Reader {
        mut runs,
        followed,
        moved,
        calls,
        mut worked,
        mut words,
        ..
    } = r;
    runs.extend(followed.into_values().flat_map(BTreeMap::into_values));
    runs.extend(
        calls
            .into_iter()
            .filter(|(id, _)| !moved.contains(id))
            .map(|(_, run)| run),
    );
    runs.retain(|r| r.to >= from && r.to < until);
    worked.told();
    for run in runs.iter_mut().filter(|r| r.cpu.is_none()) {
        run.cpu = worked.cpu(&run.by, (run.from, run.to));
    }
    for run in runs.iter_mut().filter(|r| r.of.is_empty()) {
        let n = [&set.events.worked.field, &set.events.named.called]
            .map(|what| (what, worked.count(&run.by, (run.from, run.to), what)));
        run.of = amounts(set, &mut words, |f| {
            n.iter().find(|(what, _)| *what == f).and_then(|(_, n)| *n)
        });
    }
    let mixed = &set.events.mixed;
    for run in &mut runs {
        // one estimate cannot hold for both kinds of its work
        if mixed.steps.iter().any(|s| **s == *run.step)
            && worked
                .count(&run.by, (run.from, run.to), &mixed.called)
                .is_some()
        {
            run.step = words.of(&format!("{}-{}", run.step, mixed.called));
        }
    }
    Read {
        runs,
        counted,
        left,
    }
}

// How many times as long as one of each of the settings' amounts a run may take, `held` saying how many of a field it had; one at the least. Many are worked on
// side by side, so a run of ten times as many is not let take ten times as long ([`Settings::grows`]).
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
fn amounts(
    set: &Settings,
    words: &mut Words,
    held: impl Fn(&str) -> Option<usize>,
) -> Vec<(Arc<str>, f64)> {
    let all = set.events.amounts.iter();
    let all = all.filter_map(|(word, (field, holds))| {
        let n = (count(held(field)?) / holds).max(1.0);
        let power = set.grows.get(field).copied().unwrap_or(1.0);
        Some((words.of(word), n.powf(power)))
    });
    all.collect()
}

// The amounts of a run of `n` of what the settings have work counted by; none where nothing tells how many.
fn amounts_of(set: &Settings, words: &mut Words, n: Option<usize>) -> Vec<(Arc<str>, f64)> {
    amounts(set, words, |f| n.filter(|_| f == set.events.worked.field))
}

// When `file` was last written, in UTC seconds.
fn written(file: &Path) -> f64 {
    let at = file.metadata().and_then(|m| m.modified()).ok();
    let at = at.and_then(|t| t.duration_since(UNIX_EPOCH).ok());
    at.map_or(0.0, |t| t.as_secs_f64())
}

// `at` as the logs write it.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "seconds since 1970, after it"
)]
#[must_use]
pub fn stamp(at: f64) -> String {
    utc(at.max(0.0) as u64)
}

// Each amount of `more` put into `of`, the larger of the two where both name it.
pub(super) fn most(of: &mut Vec<(Arc<str>, f64)>, more: &[(Arc<str>, f64)]) {
    for (word, n) in more {
        match of.iter_mut().find(|(w, _)| w == word) {
            Some((_, had)) => *had = (*had).max(*n),
            None => of.push((Arc::clone(word), *n)),
        }
    }
}

// A command as a step's name, `check x --all` as `check-x-all`; none where it has no word. It ends with the first option: what follows is that
// option's value, a commit say, and each would be a step of its own.
// PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind
fn worded(command: &str) -> Option<String> {
    let mut words = Vec::new();
    for word in command.split_whitespace() {
        words.extend(
            word.split(|c: char| !c.is_alphanumeric() && c != '_')
                .filter(|w| !w.is_empty()),
        );
        if word.starts_with("--") {
            break;
        }
    }
    (!words.is_empty()).then(|| words.join("-"))
}

// The whole commands, each line of one given by its step, tree and run. Each program that one command starts writes such a line, and all of them begin where
// the command did (`by_name` in `walked.rs`), so they are one run, told by the one that ended last. One that begins after the last had ended is another command's, whose
// process got the same number.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
fn once(lines: Vec<(String, Run)>) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut last: HashMap<String, usize> = HashMap::new();
    for (of, run) in lines {
        match last.get(&of).and_then(|at| runs.get_mut(*at)) {
            Some(had) if run.from <= had.to && had.from <= run.to => {
                if run.to >= had.to {
                    *had = run;
                }
            }
            _ => {
                last.insert(of, runs.len());
                runs.push(run);
            }
        }
    }
    runs
}

// `run`, lines of a followed run, put to those had of it. It computed what those of its lines say that tell.
fn longer(runs: &mut BTreeMap<Arc<str>, Run>, run: Run) {
    let Some(whole) = runs.get_mut(&run.id) else {
        runs.insert(Arc::clone(&run.id), run);
        return;
    };
    whole.from = whole.from.min(run.from);
    if run.to >= whole.to {
        (whole.to, whole.red) = (run.to, run.red);
    }
    whole.secs = whole.to - whole.from;
    whole.cpu = [whole.cpu, run.cpu]
        .into_iter()
        .flatten()
        .reduce(|a, b| a + b);
    most(&mut whole.of, &run.of);
}

// What the lines of `piece` tell, those before `day` left out.
fn told<'a>(set: &'a Settings, mut piece: &[u8], day: &str) -> Reader<'a> {
    let (mut r, mut line) = (Reader::new(set), Vec::new());
    while piece.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
        r.event(&line, day);
        line.clear();
    }
    r
}

impl<'a> Reader<'a> {
    fn new(set: &'a Settings) -> Self {
        Self {
            set,
            words: Words::default(),
            runs: Vec::new(),
            wholes: Vec::new(),
            followed: BTreeMap::new(),
            about: BTreeMap::new(),
            moved: BTreeSet::new(),
            calls: Vec::new(),
            worked: Worked::default(),
            cut: 0,
        }
    }

    // What the next piece told, put after all before it.
    fn join(&mut self, next: Self) {
        self.runs.extend(next.runs);
        self.wholes.extend(next.wholes);
        for (of, runs) in next.followed {
            let had = self.followed.entry(of).or_default();
            runs.into_values().for_each(|run| longer(had, run));
        }
        for (of, marks) in next.about {
            self.about.entry(of).or_default().extend(marks);
        }
        self.moved.extend(next.moved);
        self.calls.extend(next.calls);
        self.worked.join(next.worked);
        self.cut += next.cut;
    }

    fn events(&mut self, log: &Path, from: f64) -> std::io::Result<()> {
        let day = stamp(from);
        let day = day.trim_end_matches('Z');
        let mut file = File::open(log)?;
        let at = start(&mut file, day)?;
        file.seek(SeekFrom::Start(at))?;
        let mut log = BufReader::with_capacity(1 << 20, file);
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        loop {
            let mut pieces = Vec::new();
            while pieces.len() < cores.min(THREADS) {
                let mut piece = Vec::new();
                if log.by_ref().take(PIECE).read_to_end(&mut piece)? == 0 {
                    break;
                }
                log.read_until(b'\n', &mut piece)?;
                pieces.push(piece);
            }
            if pieces.is_empty() {
                return Ok(());
            }
            let set = self.set;
            std::thread::scope(|s| {
                let telling = pieces
                    .into_iter()
                    .map(|p| s.spawn(move || told(set, &p, day)));
                let telling: Vec<_> = telling.collect();
                for t in telling {
                    self.join(t.join().expect("no line ends its reader"));
                }
            });
        }
    }

    fn event(&mut self, line: &[u8], day: &str) {
        // what a line is of stands first in it, and its tail may be long
        let head = karo_text::lossy::text(&line[..line.len().min(600)]);
        let ev = peek(&head, "ev").unwrap_or_default();
        let call = ev.starts_with("PostToolUse") || ev == "BgEnd";
        if !(ev == "Phase" || call && head.contains("\"make"))
            || peek(&head, "t").is_some_and(|t| t < day)
        {
            return;
        }
        match Line::read(line) {
            Some(v) if call => self.call(&v, ev == "BgEnd"),
            Some(v) => self.phase(&v),
            None => self.cut += 1,
        }
    }

    // A timed line of a step: `<command, or the source where none ran it>:<step>`.
    fn phase(&mut self, v: &Line) {
        let (Some(from), Some(to)) = (v.time("t0"), v.time("t1")) else {
            return;
        };
        let (make, src, own) = (v.text("make"), v.text("src"), v.text("step"));
        let command = if make.is_empty() { src } else { make };
        let step = format!("{command}:{own}");
        let of = format!("{src} {step}");
        if own.is_empty() || self.set.events.leaves_out(&of) {
            return;
        }
        let apart = &self.set.events.apart;
        let step = if apart.steps.iter().any(|f| fits(f, &of)) {
            worded(v.text(&apart.field)).map_or(step, |w| format!("{command}:{w}"))
        } else {
            step
        };
        // a session that was guessed at, by whom the tree is held, did not wait
        let waited = v.has("sid") && !v.has("fallback");
        let mut run = self.run(&step, v, (from, to), waited);
        if !run.id.is_empty() {
            let key = format!("{make} {} {}", v.text("clone"), run.id);
            let key = self.words.of(&key);
            if own == self.set.events.whole {
                run.by = By::Line(Arc::clone(&key));
            }
            self.works(key, v, (from, to));
        }
        let each = &self.set.events.each;
        if own == each.step && !v.has(&each.unless) {
            // a run of several has no time for each
            if let [one] = v.words(&each.field)[..] {
                let step = self.words.of(&format!("{}:{one}", each.called));
                self.runs.push(Run {
                    step,
                    ..run.clone()
                });
            }
        }
        if self.set.events.followed.iter().any(|m| m == make) {
            self.follow(
                own,
                &run,
                &format!("{make} {} {}", v.text("sid"), v.text("clone")),
                (make, v.has("nested")),
            );
        }
        // after the followed run was told of its parts: building the tool that does a work is none of it
        if run.of.is_empty() {
            let n = worked::built(&self.set.events.worked.built, v);
            run.of = amounts_of(self.set, &mut self.words, n);
        }
        if own == self.set.events.whole && !run.id.is_empty() {
            let of = format!("{step} {} {}", v.text("clone"), run.id);
            self.wholes.push((of, run));
        } else {
            self.runs.push(run);
        }
    }

    // The line `v` put to its command's run `key`, with what it worked on.
    fn works(&mut self, key: Arc<str>, v: &Line, span: (f64, f64)) {
        let (by, named, mixed) = (
            &self.set.events.worked,
            &self.set.events.named,
            &self.set.events.mixed,
        );
        let whole = v.text("step") == self.set.events.whole;
        let n = v.length(&by.field);
        let (make, own) = (v.text("make"), v.text("step"));
        let is = |s: &String| s == own || s.split_once(':') == Some((make, own));
        let n = n.filter(|_| by.steps.iter().any(is));
        let part = n.map(|n| {
            let names = v.words(&by.field).into_iter();
            let names = names.map(|w| self.words.of(w)).collect();
            let of = self.words.of(&by.field);
            Part { of, span, n, names }
        });
        let one = (own == named.step).then(|| Part {
            of: self.words.of(&named.called),
            span,
            n: 1,
            names: vec![self.words.of(v.text(&named.field))],
        });
        let kind = mixed.with.iter().any(|s| s == own).then(|| Part {
            of: self.words.of(&mixed.called),
            span,
            n: 1,
            names: Vec::new(),
        });
        if let Some(cpu) = v.number("cpu").filter(|_| whole) {
            let of = (self.words.of(make), self.words.of(v.text("sid")));
            self.worked.spent(of, span, cpu);
        }
        let line = Command {
            make: self.words.of(v.text("make")),
            clone: self.words.of(v.text("clone")),
            sid: self.words.of(v.text("sid")),
            wholes: whole.then_some(span).into_iter().collect(),
            parts: part
                .into_iter()
                .chain(one)
                .chain(kind)
                .map(Arc::new)
                .collect(),
        };
        self.worked.add(key, line);
    }

    // The line `run` of the step `own` put to its followed run. The lines before and after a run name none: were they
    // one run of their own, it would last as long as the session's work. The processor seconds of a `nested` one are in those of the step about it.
    // PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
    fn follow(&mut self, own: &str, run: &Run, of: &str, (make, nested): (&str, bool)) {
        if run.id.is_empty() {
            let (before, after) = &self.set.events.about;
            let is = if own == before {
                (run.from, About::Begun)
            } else if own == after {
                (run.to, About::Ended)
            } else {
                return;
            };
            self.about.entry(of.to_owned()).or_default().push(is);
            return;
        }
        let step = self.words.of(&format!("make:{make}"));
        let runs = self.followed.entry(of.to_owned()).or_default();
        let part = Run {
            step,
            cpu: run.cpu.filter(|_| !nested),
            worked: None,
            secs: run.to - run.from,
            ..run.clone()
        };
        longer(runs, part);
    }

    // Each followed run from where its call began to where that ended. By the clock: the log holds the line before a run after those of the run.
    fn whole(&mut self) {
        for (of, mut marks) in std::mem::take(&mut self.about) {
            let Some(runs) = self.followed.get_mut(&of) else {
                continue;
            };
            marks.extend(
                runs.values()
                    .map(|r| (r.from, About::Run(Arc::clone(&r.id)))),
            );
            marks.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut begun, mut last) = (None, None);
            for (at, mark) in marks {
                match mark {
                    About::Begun => (begun, last) = (Some(at), None),
                    About::Run(id) => {
                        if let Some(r) = runs.get_mut(&id) {
                            r.from = begun.take().unwrap_or(r.from);
                            r.secs = r.to - r.from;
                        }
                        last = Some(id);
                    }
                    // a call that began no run ends none
                    About::Ended => {
                        if let Some(r) = last.take().and_then(|id| runs.get_mut(&id)) {
                            r.to = r.to.max(at);
                            r.secs = r.to - r.from;
                        }
                    }
                }
            }
        }
    }

    // A session's call of one command. A call of several has no time for each, and a followed command's runs are told by their own lines.
    fn call(&mut self, v: &Line, ended: bool) {
        let make = v.text("make");
        let own = make.is_empty() || v.words("makes").len() > 1;
        let id = v.text("id").to_owned();
        if ended {
            self.moved.insert(id.clone());
        }
        // one that goes on in the background is told at its end
        if own || v.has("bg") && !ended || self.set.events.followed.iter().any(|m| m == make) {
            return;
        }
        let Some(to) = v.time("t") else {
            return;
        };
        let step = format!("make:{make}");
        // a command that runs what it is given has no time of its own
        if self.set.events.leaves_out(&format!("call {step}")) {
            return;
        }
        let from = if ended {
            v.time("t0")
        } else {
            v.number("ms").map(|ms| to - ms / 1000.0)
        };
        if let Some(from) = from {
            let mut run = self.run(&step, v, (from, to), !ended);
            run.id = self.words.of(&id);
            run.by = By::Call(self.words.of(make), self.words.of(v.text("sid")));
            run.red |=
                v.text("ev") == "PostToolUseFailure" || v.number("exit").is_some_and(|c| c != 0.0);
            if ended {
                self.runs.push(run);
            } else {
                self.calls.push((id, run));
            }
        }
    }

    fn run(&mut self, step: &str, v: &Line, (from, to): (f64, f64), waited: bool) -> Run {
        let set = self.set;
        let of = amounts(set, &mut self.words, |f| v.length(f));
        let fields = set.events.in_common.iter();
        let fields = fields.filter_map(|f| Some((f, v.said(f)?)));
        let fields = fields.map(|(f, said)| (self.words.of(f), self.words.of(&said)));
        let fields = fields.collect();
        Run {
            step: self.words.of(step),
            from,
            to,
            secs: (to - from - v.number("asleep").unwrap_or_default()).max(0.0),
            red: v.number("code").is_some_and(|c| c != 0.0),
            waited,
            cpu: v.number("cpu"),
            worked: v.number("worked"),
            id: self.words.of(&v.said("run").unwrap_or_default()),
            of,
            fields,
            by: By::Own,
        }
    }

    // The runs of a tier's checks: the whole, and each check by its first word. Nobody sits through one.
    fn lane(&mut self, log: &Path) {
        let text = std::fs::read(log).unwrap_or_default();
        for l in String::from_utf8_lossy(&text)
            .lines()
            .filter(|l| l.contains("\"event\":\"run\""))
        {
            let v: Value = serde_json::from_str(l).unwrap_or_default();
            let stage = self.set.stages.get(v["tier"].as_str().unwrap_or_default());
            let to = v["utc"].as_str().and_then(parse);
            let (Some(stage), Some(to), Some(whole)) = (stage, to, v["minutes"].as_f64()) else {
                continue;
            };
            let id = self.words.of(v["id"].as_str().unwrap_or_default());
            let mut commands = self.set.events.worked.stages.iter();
            let command = commands.find(|(f, _)| f.is_empty() || v.get(f).is_some());
            let by = command.map_or(By::Own, |(_, make)| By::Stage(self.words.of(make)));
            let checks = v["checks"].as_array().into_iter().flatten();
            let checks = checks.filter_map(|c| {
                let name = c["target"].as_str()?.split(' ').next()?;
                let cpu = c["cpu"].as_f64();
                Some((name, c["minutes"].as_f64()?, cpu, c["code"] != 0))
            });
            let checks: Vec<_> = checks.collect();
            // the whole computed what its checks did, and is told so only where each of them says it
            let all: Option<Vec<f64>> = checks.iter().map(|(_, _, cpu, _)| *cpu).collect();
            let all = all.filter(|a| !a.is_empty()).map(|a| a.iter().sum());
            let all = ("run", whole, all, v["code"] != 0);
            for (name, minutes, cpu, red) in checks.into_iter().chain([all]) {
                let step = self.words.of(&format!("{stage}:{name}"));
                self.runs.push(Run {
                    step,
                    from: to - whole * 60.0,
                    to,
                    secs: minutes * 60.0,
                    red,
                    waited: false,
                    cpu,
                    worked: None,
                    id: Arc::clone(&id),
                    of: Vec::new(),
                    fields: Vec::new(),
                    by: by.clone(),
                });
            }
        }
    }

    // The hooks' own times, and how many of them tell of slow runs alone, which would make a hook's usual time that of its worst ones: those of
    // the days before the first that was `counted`.
    fn hooks(&mut self, dir: &Path, (since, until): (f64, f64), counted: &[Counted]) -> usize {
        let begun = counted.iter().map(|c| c.from).fold(until, f64::min);
        let mut slow_alone = 0;
        // the file before this one, by the name its writer moves it to
        for name in [
            STOP_TIMING.replace(".tsv", ".1.tsv"),
            STOP_TIMING.to_owned(),
        ] {
            let text = std::fs::read(dir.join(name)).unwrap_or_default();
            for l in String::from_utf8_lossy(&text).lines() {
                let f: Vec<&str> = l.split('\t').collect();
                let [at, event, guard, secs, session, ref rest @ ..] = f[..] else {
                    continue;
                };
                let (Some(to), Ok(secs)) = (parse(at), secs.parse::<f64>()) else {
                    continue;
                };
                // a guard's own part lies inside the guard's row
                if to < since || guard.contains('/') {
                    continue;
                }
                let all = guard == "(all)";
                let kept = if all {
                    &self.set.hooks.whole
                } else {
                    &self.set.hooks.guards
                };
                if !kept.iter().any(|e| e == event) {
                    slow_alone += usize::from(to < begun);
                    continue;
                }
                let step = format!("hook:{}", if all { event } else { guard });
                // a row of a tree older than S3679 ends before them
                // PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
                let cpu = rest.get(2).and_then(|s| s.parse().ok());
                let tree = rest.first().copied().unwrap_or_default();
                let said = [("clone", tree), ("sid", session), ("event", event)];
                let fields = said
                    .map(|(k, v)| (self.words.of(k), self.words.of(v)))
                    .to_vec();
                self.runs.push(Run {
                    step: self.words.of(&step),
                    from: to - secs,
                    to,
                    secs,
                    red: false,
                    waited: true,
                    cpu,
                    worked: None,
                    id: self.words.of(session),
                    of: Vec::new(),
                    fields,
                    by: By::Own,
                });
            }
        }
        slow_alone
    }
}
