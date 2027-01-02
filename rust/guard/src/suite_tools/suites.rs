// `karo-guard suites <base> <tree>`: the suites that a change to a guard owes, run in the tree of the builder who made it, for `make
// builder-checks`. `<tree>` is the git tree the checks read, `<base>` where the work began. Run it in the builder's tree.
//
// [`pick`] (`karo_paths`) says which suites are owed: few, since promotion runs every suite that a change could reach. They run some at a time. A red one
// makes the call red. One past its bar with the machine's load taken out is run again alone and judged ([`judge`]); still past it, it is
// named, and makes the call red as a failing one does (T08 of F535). A suite's bar is made from its own expected time (F535, plan D7), which
// `expected-suites.sh sums` adds up; one with neither that nor a line of the list is said to have none and is not judged.
//
// Each suite's answer is a line of `builder-suites` in the tree's own git directory, beside the crates' greens (`builder-green`): `<suite>
// <content> <seconds> <bar or -> within|past|unjudged`. The content is that of the changed files that made the suite owed, so a later run of the
// checks repeats no suite until one of those moves. One past its bar is run again at each ask: no edit may be owed where the machine was at fault.
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use karo_check_rounds::checks::git_stdout;
use karo_hooks::protocol::Reply;

use judge::{bar, judged, limit, rates, sums, Timed, Verdict};
use karo_paths::guard_suites::{self as pick, texts, Owed};

pub mod judge;

// The suites run at once, before any runs alone.
// PROCESS: GUESS
const BESIDE: usize = 4;
// The parts a suite runs its cases in, at most.
// PROCESS: GUESS
const PARTS: usize = 8;
// The answers a tree keeps, the oldest dropped.
// PROCESS: GUESS
const KEEP: usize = 200;
// What the runner says of a suite that ran on a kept guard or gate of other code than the tree's (`--suite` of tests/hooks/hookrun.sh).
const OTHER: &str = "run on a kept build of older code than this tree";
// What it says after the seconds that it left out of a suite's own.
const LEFT_OUT: &str = " s of waiting for a compiler place left out";
// The list of the suites past the bar.
pub const LIST: &str = "tests/hooks/slow-suites.txt";
// The program that adds up each suite's expected time, and the table of rates that also holds how far past it is slow.
const EXPECTED: &str = "tests/hooks/expected-suites.sh";
const RATES: &str = "tests/hooks/expected-rates.tsv";

// One run of a suite.
#[derive(Clone, Debug, PartialEq)]
pub struct Ran {
    pub green: bool,
    // its seconds, those it waited for a compiler place left out
    pub secs: f64,
    // those in which nothing it started was at work
    pub waited: f64,
    pub said: String,
}

// What a run of the owed suites asks of the machine.
pub trait Machine: Sync {
    // `job` run as one of `at_once` suites
    fn suite(&self, job: &str, at_once: usize) -> Ran;
    // how many times slower than when it is calm the machine was as `run` ran; none where that is not known
    fn beside(&self, run: &mut dyn FnMut()) -> Option<f64>;
}

// An owed suite with what names its content, its expected seconds and the seconds it may take; none where nothing says.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub owed: Owed,
    pub content: String,
    pub expected: Option<f64>,
    pub bar: Option<f64>,
}

// What the runs came to: what is printed, whether a suite was red, the lines to keep and the suites named.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub said: String,
    pub red: bool,
    pub keep: Vec<String>,
    pub named: Vec<String>,
}

// The parts for each of `at_once` suites: an even share of the cores, as `make hooks-test` gives, since many suites of many parts fill the memory
// that the containers share (`tests/hooks/parts.sh`).
fn parts(cores: usize, at_once: usize) -> usize {
    (cores / at_once).clamp(1, PARTS)
}

// A run of the suite `job` as one of `at_once`, and the machine's load as it ran.
fn timed(job: &str, at_once: usize, machine: &dyn Machine) -> (Ran, Option<f64>) {
    let mut ran = Vec::new();
    let ratio = machine.beside(&mut || ran.push(machine.suite(job, at_once)));
    (ran.remove(0), ratio)
}

// The first run of each of `jobs`, some at a time.
fn first(jobs: &[&Ask], machine: &dyn Machine) -> Vec<(Ran, Option<f64>)> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(BTreeMap::new());
    let at_once = BESIDE.min(jobs.len());
    std::thread::scope(|s| {
        for _ in 0..at_once {
            s.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(ask) = jobs.get(n) else { break };
                let ran = timed(&ask.owed.job, at_once, machine);
                done.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .insert(n, ran);
            });
        }
    });
    let done = done
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    done.into_values().collect()
}

// The answer kept for `ask` among the lines `kept`, the last one written.
fn standing(kept: &str, ask: &Ask) -> Option<Verdict> {
    let line = kept.lines().rev().find_map(|l| {
        let w: Vec<&str> = l.split(' ').collect();
        match w[..] {
            [job, content, secs, _, word] if job == ask.owed.job && content == ask.content => {
                Some((secs.parse().ok()?, word.to_owned()))
            }
            _ => None,
        }
    })?;
    // the bar may have moved since
    Some(match line {
        (secs, _) if ask.bar.is_none_or(|bar| secs <= bar) => Verdict::Within(secs),
        (_, word) if word == "past" => return None,
        (secs, _) => Verdict::Unjudged(secs),
    })
}

fn told(ask: &Ask, verdict: &Verdict, out: &mut Outcome) {
    let suite = format!("test-{}.sh", ask.owed.job);
    let bar = ask.bar.unwrap_or_default();
    let expected = ask.expected.map_or_else(
        || "no expected time".to_owned(),
        |e| format!("{e:.2} s expected"),
    );
    let word = match verdict {
        Verdict::Within(secs) => {
            let none = match ask.expected {
                Some(_) => "",
                None => ": it has no expected time in expected-suites.tsv",
            };
            let slow = match ask.bar {
                Some(_) => "",
                None => ", so it is not called slow",
            };
            let _ = writeln!(
                out.said,
                "builder-checks: {suite} is green ({secs:.1} s){none}{slow}"
            );
            "within"
        }
        Verdict::Past(secs) => {
            let _ = writeln!(out.said, "builder-checks: {suite} is green, and takes {secs:.1} s alone on a calm machine, against {expected}, past its bar of {bar:.1} s: refused\n  usual causes: a sleep; a wait that runs out; a program started where a value would do; a larger number than the case needs\n  fix: time its cases, take the dearest cause out, or move what it decides to a Rust test on values and keep one real run; where its cases need the time, its line in {LIST} with the reason");
            out.red = true;
            out.named.push(ask.owed.job.clone());
            "past"
        }
        Verdict::Unjudged(secs) => {
            let _ = writeln!(out.said, "builder-checks: {suite} is green, and took {secs:.1} s alone, against {expected}, past its bar of {bar:.1} s, with too few times kept to know how busy the machine was: not judged");
            "unjudged"
        }
    };
    let (Verdict::Within(secs) | Verdict::Past(secs) | Verdict::Unjudged(secs)) = verdict;
    let bar = ask
        .bar
        .map_or_else(|| "-".to_owned(), |b| format!("{b:.1}"));
    out.keep.push(format!(
        "{} {} {secs:.1} {bar} {word}",
        ask.owed.job, ask.content
    ));
}

// The suites `asks` run and judged, but for each whose answer over the same content stands in `kept`.
pub fn run(asks: &[Ask], kept: &str, machine: &dyn Machine) -> Outcome {
    let mut out = Outcome::default();
    let mut owed = Vec::new();
    for ask in asks {
        match standing(kept, ask) {
            Some(verdict) => told(ask, &verdict, &mut out),
            None => owed.push(ask),
        }
    }
    if !owed.is_empty() {
        let jobs: Vec<String> = owed
            .iter()
            .map(|a| format!("test-{}.sh", a.owed.job))
            .collect();
        // said ahead of the runs, which can outlast the call that reads this
        eprintln!("builder-checks: this change is to files that {} guard suite(s) test, so they run here: {}", jobs.len(), jobs.join(" "));
    }
    let red = |ask: &Ask, ran: &Ran, older: bool, out: &mut Outcome| {
        // the suite may ask for what this change adds in code that no build here holds: its builder could mend nothing
        if older {
            let _ = writeln!(out.said, "builder-checks: test-{}.sh is red on a kept build older than this tree, so not counted here: look whether this change broke it; promotion judges it\n{}", ask.owed.job, ran.said.trim_end());
            return;
        }
        let _ = writeln!(
            out.said,
            "builder-checks: test-{}.sh is red\n{}",
            ask.owed.job,
            ran.said.trim_end()
        );
        out.red = true;
    };
    let ran = first(&owed, machine);
    for (ask, (ran, load)) in owed.into_iter().zip(ran) {
        let older = ran.said.contains(OTHER);
        if !ran.green {
            red(ask, &ran, older, &mut out);
            continue;
        }
        let mut alone = || {
            let (ran, ratio) = timed(&ask.owed.job, 1, machine);
            ran.green
                .then_some(Timed {
                    secs: ran.secs,
                    waited: ran.waited,
                    ratio,
                })
                .ok_or(())
        };
        let beside = Timed {
            secs: ran.secs,
            waited: ran.waited,
            ratio: load,
        };
        // with no bar there is nothing to run it again for
        match judged(beside, ask.bar.unwrap_or(f64::INFINITY), &mut alone) {
            Ok(verdict) => told(ask, &verdict, &mut out),
            // green beside the others and red alone: its log is kept by the runner
            Err(()) => red(ask, &Ran { said: "  green in its first run and red when run again alone; its log is the newest in karo-hooks-failed/ of the common git directory".to_owned(), ..ran }, older, &mut out),
        }
    }
    out
}

// The suites run for real, by the runner of `make hooks-test`.
struct Here {
    root: PathBuf,
    common: PathBuf,
    store: PathBuf,
}

// The seconds in the runner's last line, `<target>: <suite> green (<n> s)`.
fn seconds(said: &str) -> Option<f64> {
    let line = said.lines().rev().find(|l| l.contains(" green ("))?;
    let n = line.rsplit_once('(')?.1.strip_suffix(" s)")?;
    n.parse().ok()
}

// The seconds that the runner left out of those, as it says: `<n> s of waiting for a compiler place left out`.
fn left_out(said: &str) -> f64 {
    let at = said.find(LEFT_OUT).unwrap_or_default();
    let word = said[..at].rsplit(' ').next();
    word.and_then(|n| n.parse().ok()).unwrap_or_default()
}

// What the recipe that calls this hands down and a suite must not see: its own make's words, and this run's own files and answers.
const NOT_HANDED: [&str; 13] = [
    "MAKEFLAGS",
    "MFLAGS",
    "MAKEOVERRIDES",
    "MAKELEVEL",
    "CRATE",
    "KARO_MAKE_GOAL",
    "KARO_STEP_SPANS",
    "KARO_GATE_KEPT_SAID",
    "KARO_GATE_AS_BUILT",
    "KARO_LAST_RUN_STATE",
    "KARO_LAST_RUN_BESIDE",
    "KARO_GUARD_TREE",
    "KARO_GUARD_FRESH",
];

impl Machine for Here {
    fn suite(&self, job: &str, at_once: usize) -> Ran {
        let mut run = Command::new("bash");
        run.arg(self.root.join("tests/hooks/hookrun.sh"));
        run.arg("--suite").arg(&self.common).arg(&self.store);
        run.args([job, "builder-checks"]).current_dir(&self.root);
        for name in NOT_HANDED {
            run.env_remove(name);
        }
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        run.env("PARTS_MAX", parts(cores, at_once).to_string());
        if std::env::var_os("KARO_SUITE_BUILD").is_none() {
            run.env("KARO_SUITE_BUILD", "kept");
        }
        run.stdin(std::process::Stdio::null());
        // its lines on what it waits for go straight to the reader
        run.stderr(std::process::Stdio::inherit());
        run.stdout(std::process::Stdio::piped());
        let of = format!("/test-{job}.sh");
        let done = run.spawn().and_then(|c| karo_os::waited::output(c, &of));
        let ended = done.as_ref().is_ok_and(|(d, _)| d.status.success());
        let (said, waited) = said_of(done);
        let secs = seconds(&said);
        Ran {
            green: ended && secs.is_some(),
            secs: secs.unwrap_or_default(),
            waited: (waited - left_out(&said)).max(0.0),
            said,
        }
    }

    fn beside(&self, run: &mut dyn FnMut()) -> Option<f64> {
        let before = karo_os::calm::timed(&karo_os::calm::PIECE);
        run();
        let after = karo_os::calm::timed(&karo_os::calm::PIECE);
        karo_os::calm::ratio(&self.common.join("hooks-test/calm"), before, after)
    }
}

// What the suite's run said and how long it waited; where bash did not start, why.
fn said_of(done: std::io::Result<(std::process::Output, f64)>) -> (String, f64) {
    match done {
        Ok((d, waited)) => (String::from_utf8_lossy(&d.stdout).into_owned(), waited),
        Err(e) => (format!("  bash did not start: {e}"), 0.0),
    }
}

// Why the script of the expected seconds did not run.
fn unstarted(e: std::io::Error) -> String {
    format!("{EXPECTED} did not start: {e}")
}

// The run from `from`, its end and what it named, as a line of the file of the step's times, where the step has one.
fn spanned(from: f64, red: bool, named: &[String]) {
    let Some(spans) = karo_text::env::opt("KARO_STEP_SPANS").filter(|s| !s.is_empty()) else {
        return;
    };
    let line = format!(
        "suites:{from:.6}:{:.6}:{}:{}:cpu={:.3},wrote={}\n",
        seconds_now(),
        i32::from(red),
        named.join(","),
        karo_os::cpu::used(),
        karo_os::cpu::wrote()
    );
    let put = std::fs::OpenOptions::new().append(true).open(spans);
    let _ = put.and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes()));
}

fn seconds_now() -> f64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.map_or(0.0, |d| d.as_secs_f64())
}

fn reply(stdout: String, stderr: &str, code: i32) -> Reply {
    Reply {
        stdout,
        stderr: stderr.to_owned(),
        code,
    }
}

// The expected seconds of each suite of `owed` that has them, with how far past them a suite is slow. A tree with no table of rates has
// neither.
#[allow(
    clippy::type_complexity,
    reason = "the seconds beside their two margins"
)]
fn expected(root: &Path, owed: &[Owed]) -> Result<(BTreeMap<String, f64>, (f64, f64)), String> {
    let Ok(table) = std::fs::read_to_string(root.join(RATES)) else {
        return Ok((BTreeMap::new(), (0.0, 0.0)));
    };
    let slow = rates(&table).ok_or_else(|| format!("{RATES}: no bar-times and bar-over line"))?;
    let script = root.join(EXPECTED);
    let mut words = vec![script.to_str().unwrap_or(EXPECTED), "sums"];
    words.extend(owed.iter().map(|o| o.job.as_str()));
    let done = Command::new("bash")
        .args(words)
        .env_remove("KARO_EXPECTED_DIR")
        .output()
        .map_err(unstarted)?;
    if !done.status.success() {
        let why = String::from_utf8_lossy(&done.stderr);
        return Err(format!("{EXPECTED} sums failed: {}", why.trim()));
    }
    Ok((sums(&String::from_utf8_lossy(&done.stdout)), slow))
}

// The command line, `root` a tree of the repository.
#[must_use]
pub fn cli(root: &Path, args: &[String]) -> Reply {
    let [base, tree] = args else {
        return reply(String::new(), "usage: karo-guard suites <base> <tree>\n", 2);
    };
    let from = seconds_now();
    let changed = git_stdout(
        root,
        &["diff", "--name-only", "--no-renames", base, tree, "--"],
    );
    let changed: Vec<String> = changed.lines().map(str::to_owned).collect();
    let owed = pick::owed(&texts(root), &changed);
    if owed.is_empty() {
        return reply(String::new(), "", 0);
    }
    let list = std::fs::read_to_string(root.join(LIST)).unwrap_or_default();
    let list = match judge::listed(&list) {
        Ok(list) => list,
        Err(why) => {
            return reply(
                String::new(),
                &format!("builder-checks: {LIST}: {why}\n"),
                1,
            )
        }
    };
    let common = git_stdout(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    );
    let common = PathBuf::from(common);
    let own = PathBuf::from(git_stdout(root, &["rev-parse", "--absolute-git-dir"]));
    let expected = match expected(root, &owed) {
        Ok(expected) => expected,
        Err(why) => return reply(String::new(), &format!("builder-checks: {why}\n"), 1),
    };
    let content = |by: &[String]| {
        let mut ask = vec!["ls-tree", tree.as_str(), "--"];
        ask.extend(by.iter().map(String::as_str));
        let held = format!("{}\n{}", by.join(" "), git_stdout(root, &ask));
        karo_os::sha1::hex(held.as_bytes())
    };
    let asks: Vec<Ask> = owed
        .into_iter()
        .map(|owed| {
            let (sum, slow) = (expected.0.get(&owed.job).copied(), expected.1);
            Ask {
                content: content(&owed.by),
                expected: sum,
                bar: limit(&list, &owed.job, sum.map(|sum| bar(sum, slow))),
                owed,
            }
        })
        .collect();
    let file = own.join("builder-suites");
    let kept = std::fs::read_to_string(&file).unwrap_or_default();
    let machine = Here {
        root: root.to_owned(),
        store: own.join("hooks-test/messages"),
        common,
    };
    let mut out = run(&asks, &kept, &machine);
    // a suite's file edited as it ran: its answer is of neither content, and the checks ask for another run in any case
    let mut still = vec![
        "-C",
        root.to_str().unwrap_or("."),
        "diff",
        "--quiet",
        tree,
        "--",
    ];
    still.extend(
        asks.iter()
            .flat_map(|a| a.owed.by.iter().map(String::as_str)),
    );
    if karo_os::tool::ask(Path::new("/"), "git", &still, "").ok() {
        let mut lines: Vec<&str> = kept
            .lines()
            .filter(|l| !out.keep.iter().any(|k| k == l))
            .collect();
        lines.extend(out.keep.iter().map(String::as_str));
        let from = lines.len().saturating_sub(KEEP);
        let _ = karo_os::file_swap::put(&file, (lines[from..].join("\n") + "\n").as_bytes());
    }
    spanned(from, out.red, &out.named);
    if out.red {
        out.said += "  fix: mend the suite or the guard, then run make builder-checks again\n";
    }
    reply(out.said, "", i32::from(out.red))
}

#[cfg(test)]
mod tests;
