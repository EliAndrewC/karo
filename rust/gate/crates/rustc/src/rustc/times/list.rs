// THE LIST OF SLOW UNIT TESTS: `make test-times LIST=1`. Each crate's tests are run one at a time, those that took 10 ms or more there again, and each
// that no such run showed under it, or that gave no time, is then timed alone with the machine's load taken out (`lone.rs`), up to `RUNS` times while it stays at that bar. The least of
// those times is its own. A test of 10 ms or more is a row of the file, those of `e2e` modules too; an ignored one is not run.
//
// A TIME READ WHILE THE MACHINE WAS BUSY IS NEVER WRITTEN: a test that waited its turn for over two thirds of each of its runs, by the loops beside them, is
// taken again once the other crates are done, in rounds some time apart. What is still unread after the last is named, its row left as it stood, and the
// run is red.
//
// THE FILE IS WRITTEN AFTER EACH CRATE, so that a run cut off keeps what it has read, and the crates it had not come to are asked by `CRATE=`. A
// run of all crates drops the rows of a crate that is gone. A row keeps the date it was first found.
//
// THE COUNTS ARE OF THE ROWS WITH NO REASON, reckoned when asked and never stored: a number in the file would be settled by hand between any two
// changes that each take a row out. A reason in feature 491's lists is one only under 100 ms; from there on the row is counted.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use super::super::lone::{Alone, Timer, RUNS};
use super::super::{alive, crates, held_crates, new_slow, own, World};
use super::{build, shown, together, unbuilt, Built, Program, Together, BAR};
use crate::Reply;

// The flags of `rust test-times` that ask for the list written, and for its counts.
pub(in crate::rustc) const FLAG: &str = "--list";
pub(in crate::rustc) const COUNTS: &str = "--counts";
// The list, outside the crates: a row taken out makes no crate's tests run again.
pub(in crate::rustc) const LIST: &str = "docs/process/TESTS_DECIDE_ON_VALUES/slow-tests.tsv";
// The lower of the GM's two bars, in seconds; the upper is `BAR`.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
const LOW: f64 = 0.010;
// How many runs of a crate's tests, one at a time, screen them. At one run a crate of 300 was not done after 14 minutes at a load of 45 (2027-01-01). A GUESS.
// PROCESS: GUESS
const SCREENS: usize = 3;
const HEAD: &str = "\
# The unit tests that take 10 ms or more, each timed alone with the machine's load taken out; written by `make test-times LIST=1`, never by hand.
# ms: that time. bar: the higher of the two, 10 and 100 ms, that it is past. reason: whether feature 491's lists (specs/closed/features/491-fast-tests/kept-slow)
# give one, which they can only under 100 ms. found: the day it was first listed. `make test-times LIST=counts` counts the rows with no reason.
crate\ttest\tms\tbar\treason\tfound
";

// How often, and how long apart, the tests that a busy machine left unread are taken again. GUESSES.
pub(in crate::rustc) struct How {
    pub(in crate::rustc) rounds: usize,
    pub(in crate::rustc) apart: Duration,
}
// PROCESS: GUESS
pub(in crate::rustc) const HOW: How = How {
    rounds: 10,
    apart: Duration::from_secs(60),
};

// A row beside its key, the crate and the test.
#[derive(Clone)]
struct Row {
    ms: f64,
    reason: bool,
    found: String,
}
type Rows = BTreeMap<(String, String), Row>;

// The rows of the list's text; a line that is none is passed over.
fn read(text: &str) -> Rows {
    let rows = text.lines().filter(|l| !l.starts_with('#'));
    let rows = rows.filter_map(|l| {
        let [krate, test, ms, _, reason, found] =
            l.split('\t').collect::<Vec<_>>().try_into().ok()?;
        let row = Row {
            ms: ms.parse().ok()?,
            reason: reason == "yes",
            found: found.to_owned(),
        };
        Some(((krate.to_owned(), test.to_owned()), row))
    });
    rows.collect()
}

fn text(rows: &Rows) -> String {
    let mut out = HEAD.to_owned();
    for ((krate, test), row) in rows {
        let bar = if row.ms >= 1000.0 * BAR { 100 } else { 10 };
        let reason = if row.reason { "yes" } else { "no" };
        let _ = writeln!(
            out,
            "{krate}\t{test}\t{:.1}\t{bar}\t{reason}\t{}",
            row.ms, row.found
        );
    }
    out
}

fn standing(root: &Path) -> Rows {
    read(&std::fs::read_to_string(root.join(LIST)).unwrap_or_default())
}

// The two counts, as they are told.
fn counted(rows: &Rows) -> String {
    let owed = || rows.values().filter(|r| !r.reason);
    format!(
        "test-times: {LIST}, the tests with no reason given: {} of 10 ms or more, {} of these 100 ms or more; {} more have a reason\n",
        owed().count(),
        owed().filter(|r| r.ms >= 1000.0 * BAR).count(),
        rows.len() - owed().count()
    )
}

// `make test-times LIST=counts`.
pub(in crate::rustc) fn counts(world: &World) -> Reply {
    Reply {
        stdout: counted(&standing(&world.root)),
        stderr: String::new(),
        code: 0,
    }
}

// What the runs of a test alone say: its least calm time in seconds, that the machine was too busy for each, or that it gave no time.
#[derive(Clone, Copy, PartialEq)]
enum Found {
    Takes(f64),
    Busy,
    Nothing,
}

// The test `name`, which took `first` seconds before, timed alone until it is under the lower bar.
fn timed(timer: &mut Timer, (name, first): (&str, f64), alone: Alone) -> Found {
    let (mut about, mut found) = (first, Found::Nothing);
    for _ in 0..RUNS {
        let Some(took) = timer.run((name, about), None, alone) else {
            continue;
        };
        about = took.seconds;
        found = match found {
            Found::Takes(least) if took.steady() => Found::Takes(least.min(took.calm())),
            _ if took.steady() => Found::Takes(took.calm()),
            Found::Nothing => Found::Busy,
            stands => stands,
        };
        if matches!(found, Found::Takes(s) if s < LOW) {
            break;
        }
    }
    found
}

// The tests of one program that none of `SCREENS` runs, one at a time, showed under the lower bar, each with its least time there, and how many ran in
// the first. Each later run is of those left alone: a busy machine only draws a time out, so one fast run settles a test.
fn slow_in(program: &Program) -> (Vec<(String, f64)>, usize) {
    let words = [own(&alive::TIMES), own(&["--test-threads=1"])].concat();
    let all = together(&program.run(&words).stdout);
    let mut names = program.tests();
    names.retain(|n| !matches!(all.get(n), Some(Together::Ignored)));
    let ran = names.len();
    let took = |said: &BTreeMap<String, Together>, name: &str| match said.get(name) {
        Some(Together::Ran(took, _)) => *took,
        _ => None,
    };
    let first = names.into_iter().map(|n| (took(&all, &n), n));
    let mut left: Vec<(Option<f64>, String)> = first.collect();
    for _ in 1..SCREENS {
        left.retain(|(t, _)| t.is_none_or(|t| t >= LOW));
        if left.is_empty() {
            break;
        }
        let only = left.iter().map(|(_, n)| n.clone());
        let words: Vec<String> = words
            .iter()
            .cloned()
            .chain(own(&["--exact"]))
            .chain(only)
            .collect();
        let said = together(&program.run(&words).stdout);
        for (least, name) in &mut left {
            let now = took(&said, name);
            *least = now.map(|t| least.map_or(t, |l| l.min(t))).or(*least);
        }
    }
    left.retain(|(t, _)| t.is_none_or(|t| t >= LOW));
    let left = left.into_iter().map(|(t, n)| (n, t.unwrap_or(0.0)));
    (left.collect(), ran)
}

// A test left to be taken again: its crate, its program and its name, with the time it last took.
struct Left<'a> {
    krate: &'a str,
    built: &'a Built,
    exe: &'a str,
    test: (String, f64),
    found: Found,
}

impl Left<'_> {
    fn time(&mut self, world: &World, timer: &mut Timer) {
        let (built, exe) = (self.built, self.exe);
        let program = Program { world, built, exe };
        let alone = |words: &[String], _: Option<Duration>| program.run(words);
        self.found = timed(timer, (&self.test.0, self.test.1), &alone);
    }
}

// The list as a run writes it.
struct Writing<'a> {
    world: &'a World,
    rows: Rows,
    // the rows as they stood, each with its date
    stood: Rows,
    reasons: BTreeSet<String>,
    today: String,
}

impl Writing<'_> {
    // What is found of a test, put in its row: no row for one under the bar, and its row as it stood for one not read.
    fn put(&mut self, (krate, test): (&str, &str), found: Found) {
        let key = (krate.to_owned(), test.to_owned());
        let stood = self.stood.get(&key);
        let row = match found {
            Found::Takes(s) if s >= LOW => Some(Row {
                // rounded down: a test under a bar is never told as at it
                ms: (s * 10_000.0).floor() / 10.0,
                reason: s < BAR && self.reasons.contains(test),
                found: stood.map_or(&self.today, |r| &r.found).clone(),
            }),
            Found::Takes(_) => None,
            Found::Busy | Found::Nothing => stood.cloned(),
        };
        match row {
            Some(row) => self.rows.insert(key, row),
            None => self.rows.remove(&key),
        };
    }

    // The list written whole, by a name of its own first, so that a run cut off leaves the one before.
    fn save(&self) -> Result<(), String> {
        let at = self.world.root.join(LIST);
        let new = at.with_extension("tsv.new");
        std::fs::write(&new, text(&self.rows))
            .and_then(|()| std::fs::rename(&new, &at))
            .map_err(|e| format!("test-times: {LIST} cannot be written: {e}\n"))
    }

    // Each test of `left` timed alone once more, one after another, and those still unread.
    fn take<'b>(&mut self, mut left: Vec<Left<'b>>) -> Vec<Left<'b>> {
        let world = self.world;
        let mut timer = Timer::new(&*world.beat);
        for one in &mut left {
            one.time(world, &mut timer);
        }
        for one in &left {
            self.put((one.krate, &one.test.0), one.found);
        }
        left.retain(|one| !matches!(one.found, Found::Takes(_)));
        left
    }
}

// The crates' tests built: one that does not build is told in `stderr`, and its rows stand.
fn all_built(world: &World, named: &[String], stderr: &mut String) -> Vec<(String, Option<Built>)> {
    let (found, said) = held_crates::kept(&world.root, crates(&world.root, named));
    eprint!("{said}");
    let mut each = |manifest: &std::path::PathBuf| {
        let krate = shown(&world.root, manifest);
        let built = build(world, manifest).map_err(|ran| *stderr += &unbuilt(&krate, &ran));
        (krate, built.ok())
    };
    found.iter().map(&mut each).collect()
}

// `make test-times LIST=1`: the crates `named`, or all, timed and the list written; its counts on stdout, and exit 1 where a crate did not build or a
// test was left unread.
pub(in crate::rustc) fn write(world: &World, named: &[String], how: &How) -> Reply {
    let mut stderr = String::new();
    let all = all_built(world, named, &mut stderr);
    let mut rows = standing(&world.root);
    let stood = rows.clone();
    if named.is_empty() {
        rows.retain(|(krate, _), _| all.iter().any(|(k, _)| k == krate));
    }
    let today = karo_os::iso::utc(karo_os::iso::now_secs());
    let mut list = Writing {
        world,
        rows,
        stood,
        reasons: new_slow::kept(&world.root),
        today: today.chars().take(10).collect(),
    };
    let mut left = Vec::new();
    for (krate, built) in &all {
        let Some(built) = built else { continue };
        list.rows.retain(|(k, _), _| k != krate);
        let (mut slow, mut tests) = (Vec::new(), 0);
        for exe in &built.exes {
            let (names, ran) = slow_in(&Program { world, built, exe });
            tests += ran;
            let of = |test| Left {
                krate,
                built,
                exe,
                test,
                found: Found::Nothing,
            };
            slow.extend(names.into_iter().map(of));
        }
        let near = slow.len();
        let still = list.take(slow);
        let listed = list.rows.keys().filter(|(k, _)| k == krate).count();
        eprintln!("test-times: {krate}: {tests} test(s), {near} timed alone, {listed} listed, {} to take again", still.len());
        left.extend(still);
        if let Err(why) = list.save() {
            stderr += &why;
            break;
        }
    }
    for _ in 0..how.rounds {
        if left.is_empty() {
            break;
        }
        std::thread::sleep(how.apart);
        left = list.take(left);
        eprintln!("test-times: taken again, {} still to take", left.len());
        let _ = list.save();
    }
    for one in &left {
        let why = match one.found {
            Found::Nothing => "it gave no time",
            _ => "the machine was too busy, or its load is not known",
        };
        let _ = writeln!(
            stderr,
            "test-times: NOT READ {} {}: {why}",
            one.krate, one.test.0
        );
    }
    if !left.is_empty() {
        let of: BTreeSet<&str> = left.iter().map(|l| l.krate).collect();
        let of: Vec<&str> = of.into_iter().collect();
        let _ = writeln!(
            stderr,
            "  fix: at a calmer hour, make test-times LIST=1 CRATE=\"{}\"",
            of.join(" ")
        );
    }
    let code = i32::from(!stderr.is_empty());
    Reply {
        stdout: counted(&list.rows),
        stderr,
        code,
    }
}
