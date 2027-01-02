// A NEW TEST THAT IS SLOW TURNS ITS BUILDER'S RUN RED, AS A FAILING ONE DOES, AND A CHANGED ONE IS NAMED. The bars of a unit test's time, 10 and 100 ms,
// stood in writing with nothing that timed a test as it was written: of the 1,333 tests that three days added, 122 outside an `e2e` module took 100 ms or more, four fifths of the time
// of them all (`docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/new-slow-tests/results.md`).
//
// The first times are those of the run made anyway (`alive::TIMES`), and nothing is refused on one: beside others on a busy machine a test takes
// up to eight times as long. Only where a test is past a bar there is the change asked whose it is (`new_slow/whose.rs`), and only one that the
// change writes or alters is timed again, once the crate's programs have all passed: alone, up to `RUNS` times while it stays past the bar it is held to, with the
// machine's load taken out (`lone.rs`). It is past a bar where every one of those runs was, and its least time is the one told.
//
// WHAT LETS A NEW ONE BY stands directly above it (`new_slow/excuse.rs`): a reason, which passes it under the upper bar and holds it to that one alone, or the
// checklist answered, which passes it at any time that is under `MARGIN` times the one it expects. All that a run refuses are named at once, with the forms of both.
//
// A CHANGED TEST IS ONLY NAMED: nothing yet tells whether the change made it slow. One with a row in the named lists of feature 491 is not, and those rows say nothing for a new test. One
// past a bar by its time, on a machine too busy for that to be sure, is named as that and written on the crate's `test` line; so is a new one that the clock read past `LENIENT` in every run and
// that the load taken out let by, so that a check grown too lenient can be seen. Both of a builder's goals refuse, once every program of the crate has
// run: a whole `make rust-test` that only named one would keep the crate's green, and `make builder-checks` takes a kept green with no test
// run. Promotion does neither: nobody is writing the test there, and a slow one costs every later run of its crate.
//
// WHAT IT TAKES is the log's line `slow-alone`, inside the `test` line's own span.
//
// A COVERAGE RUN KEEPS NO TESTS' GREEN where the change writes a test of the crate (`owed`), so that the builder's next run of its
// checks times it, on the coverage build where there is one (`cover/part.rs`).
//
// NOT SEEN: a run through `cargo test` (`FRESH=1`, which gives no times), and a reason taken out again above a test whose program it leaves the same.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten

pub(super) mod excuse;
mod whose;

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::Path;

use serde_json::{json, Value};

use super::git_starts::BUILDERS;
use super::lone::{self, Alone, Timer, Took, FAR, RUNS};
use super::{alive, phase, shown, start, World};
use excuse::Excuse;
use whose::{Ours, Whose};

// The bars, in seconds: the GM's two.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
const BARS: [(f64, &str); 2] = [(0.010, "10 ms or more"), (0.100, "100 ms or more")];
// The places of the two among them.
// PROCESS: NONE - a place in the list above
const LOW: usize = 0;
// PROCESS: NONE - a place in the list above
const HIGH: usize = 1;
// The place, after them, of the test's own bar, by the time that its checklist expects.
// PROCESS: NONE - a place in the list above
const OWN: usize = 2;
// How many times the time it expects a signed test may take. A GUESS, feature 535's for a suite.
// PROCESS: GUESS
const MARGIN: f64 = 3.0;
// The seconds by the clock from which a new test let by is written down all the same. A GUESS.
// PROCESS: GUESS
const LENIENT: f64 = 0.5;
// Feature 491's named lists of tests kept though slow, which take no new rows: a file a task, a row a test, its name first and then a tab.
pub(super) const KEPT: &str = "specs/closed/features/491-fast-tests/kept-slow";

// The tests that the named lists hold. Some rows put the crate before the test's name, or a remark after it.
pub(super) fn kept(root: &Path) -> BTreeSet<String> {
    let files = std::fs::read_dir(root.join(KEPT)).into_iter().flatten();
    let texts = files.filter_map(|f| std::fs::read_to_string(f.ok()?.path()).ok());
    let names = |text: String| -> Vec<String> {
        let rows = text.lines().filter_map(|l| l.split_once('\t'));
        let test = |cell: &str| {
            cell.split(' ')
                .find(|w| w.contains("::"))
                .map(str::to_owned)
        };
        rows.map(|(cell, _)| test(cell).unwrap_or_else(|| cell.to_owned()))
            .collect()
    };
    texts.flat_map(names).collect()
}

// Whether a builder's tree still owes the crate `krate` a run of its tests that times them, so that no clean coverage run answers for them: coverage holds no
// test to a bar, and `make builder-checks` runs none of a crate whose green is kept, so a test written in a piece of coverage work was timed by nothing.
// Only a held tree asks: promotion refuses nothing here, and its delta is the whole batch's.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
pub(super) fn owed(root: &Path, krate: &str) -> bool {
    start::own_start(root).is_some() && whose::wrote_tests(root, krate)
}

// A test timed alone: its least time, the bars that every run of it surely was past, those that every run's time alone was, and whether every run was past
// `LENIENT` by the clock, the load not taken out.
struct Timed {
    name: String,
    whose: Whose,
    excuse: Excuse,
    least: Took,
    over: [bool; 3],
    past: [bool; 3],
    read: bool,
}

// What a test is told for.
#[derive(Clone, Copy, PartialEq)]
enum Told {
    Refused(usize),
    Named(usize),
    Unsure,
}

// The bars that a test so excused is held to, by their places.
fn held_to(excuse: &Excuse) -> Range<usize> {
    match excuse {
        Excuse::Signed(_) => OWN..OWN + 1,
        Excuse::Tag => HIGH..OWN,
        _ => LOW..OWN,
    }
}

// The seconds of a bar: the GM's two, and for a signed test its own, never under the lower of them.
fn bar(excuse: &Excuse, place: usize) -> f64 {
    match excuse {
        Excuse::Signed(expected) if place == OWN => {
            (MARGIN * expected.as_secs_f64()).max(BARS[LOW].0)
        }
        _ => BARS[place.min(HIGH)].0,
    }
}

impl Timed {
    // The highest bar it is past, or that the machine was too busy to say so for sure; none under the lowest it is held to. A new test is refused at the
    // highest it surely is past.
    fn told(&self) -> Option<Told> {
        let held = || held_to(&self.excuse).rev();
        let sure = held().find(|i| self.over[*i]);
        if let Some(bar) = sure.filter(|_| self.whose == Whose::New) {
            return Some(Told::Refused(bar));
        }
        let bar = held().find(|i| self.past[*i])?;
        Some(if self.over[bar] {
            Told::Named(bar)
        } else {
            Told::Unsure
        })
    }

    fn refused(&self) -> bool {
        matches!(self.told(), Some(Told::Refused(_)))
    }

    fn said(&self) -> String {
        let (calm, load) = (self.least.calm(), self.least.load());
        let why = match &self.excuse {
            Excuse::Bad(why) => format!(" [{why}]"),
            Excuse::Tag => " [its reason passes it only under 100 ms]".to_owned(),
            Excuse::Signed(expected) => {
                format!(" [its checklist expects {:.3} s]", expected.as_secs_f64())
            }
            Excuse::None => String::new(),
        };
        format!("{} {calm:.3} s ({load}){why}", self.name)
    }

    fn row(&self) -> Value {
        json!({"test": self.name, "s": self.least.calm(), "read": self.least.seconds, "load": self.least.ratio, "wait": self.least.wait, "new": self.whose == Whose::New})
    }
}

// The test `name`, which took `first` seconds beside others, timed: none where what stands above it passes it at that time already, or the program gave no time for it.
fn timed(
    timer: &mut Timer,
    (name, first): (String, f64),
    ours: Ours,
    alone: Alone,
) -> Option<Timed> {
    let excuse = excuse::read(&ours.above);
    let held = held_to(&excuse).start;
    let bars = [LOW, HIGH, OWN].map(|place| bar(&excuse, place));
    if first < bars[held] {
        return None;
    }
    let most = FAR * bars[held].max(bars[HIGH]);
    let (mut over, mut past) = ([true; 3], [true; 3]);
    let mut least: Option<Took> = None;
    let mut read = true;
    for _ in 0..RUNS {
        let took = timer.run((&name, first), Some(most), alone)?;
        for (i, bar) in bars.iter().enumerate() {
            over[i] &= took.over(*bar);
            past[i] &= took.past(*bar);
        }
        read &= took.seconds >= LENIENT.max(bars[held]);
        least = least.filter(|l| l.calm() <= took.calm()).or(Some(took));
        if took.ended || !over[held] {
            break;
        }
    }
    least.map(|least| Timed {
        name,
        whose: ours.whose,
        excuse,
        least,
        over,
        past,
        read,
    })
}

// Of a crate's run: its new tests of 100 ms or more, the tests that a busy machine let by and the slowest of all its tests
// (`alive::keep_slowest`), for its `test` line, and whether one is refused.
#[derive(Default)]
pub(super) struct Slow {
    pub(super) high: Vec<String>,
    pub(super) spared: Vec<Value>,
    pub(super) slowest: Vec<(f64, String)>,
    pub(super) refused: bool,
}

// What a builder's green run of the crate `manifest`, whose per-test lines of one program are `ran`, is told of its new and changed tests past a
// bar, a line a kind and bar, and what would pass those refused; `told` takes the rest. `alone` runs that program with the words it is given.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
pub(super) fn named(
    world: &World,
    manifest: &Path,
    ran: &[String],
    alone: Alone,
    told: &mut Slow,
) -> String {
    let past = lone::tests(ran).filter(|(t, _)| *t >= BARS[LOW].0);
    let slow: Vec<(String, f64)> = past.map(|(t, n)| (n.to_owned(), t)).collect();
    if slow.is_empty() || !BUILDERS.contains(&world.make.as_str()) {
        return String::new();
    }
    let kept = kept(&world.root);
    let krate = shown(world, manifest);
    let names: Vec<&str> = slow.iter().map(|(n, _)| n.as_str()).collect();
    let whose = whose::whose(&world.root, &krate, &names);
    let listed = |name: &str, ours: &Ours| ours.whose == Whose::Changed && kept.contains(name);
    let ours = slow.into_iter().zip(whose);
    let ours: Vec<_> = ours
        .filter_map(|(test, ours)| Some((test, ours?)))
        .filter(|((name, _), ours)| !listed(name, ours))
        .collect();
    let mut timer = Timer::new(&*world.beat);
    let mut all: Vec<Timed> = phase::stretch(world, "slow-alone", &[manifest.to_owned()], || {
        let each = ours.into_iter();
        each.filter_map(|(test, ours)| timed(&mut timer, test, ours, alone))
            .collect()
    });
    all.sort_by(|a, b| b.least.calm().total_cmp(&a.least.calm()));
    let mut said = String::new();
    let mut line = |kind: &str, of: Told| {
        let tests = all.iter().filter(|t| t.told() == Some(of));
        let tests: Vec<String> = tests.map(Timed::said).collect();
        let (bar, or) = match of {
            Told::Refused(OWN) => (format!("REFUSED at {EXPECTS}"), RECOUNTED),
            Told::Named(OWN) => (EXPECTS.to_owned(), RECOUNTED),
            Told::Refused(i) => (format!("REFUSED at {}", BARS[i].1), ""),
            Told::Named(i) => (BARS[i].1.to_owned(), EXCUSED),
            Told::Unsure => ("on a machine too busy to be sure".to_owned(), EXCUSED),
        };
        if !tests.is_empty() {
            said += &format!("{} {kind}TESTS of {krate}, {bar}: {} - rewrite each to hand the code its values, or in a smaller form (docs/process/TESTS_DECIDE_ON_VALUES/){or}\n", alive::SLOW, tests.join(", "));
        }
    };
    for bar in [OWN, HIGH, LOW] {
        line("NEW ", Told::Refused(bar));
    }
    for bar in [OWN, HIGH, LOW] {
        line("CHANGED ", Told::Named(bar));
    }
    line("", Told::Unsure);
    for t in &all {
        let new = t.whose == Whose::New;
        if t.told() == Some(Told::Unsure) || (new && t.read && !t.refused()) {
            told.spared.push(t.row());
        }
        if t.refused() && t.over[HIGH] {
            told.high.push(t.name.clone());
        }
    }
    let refused: Vec<&Timed> = all.iter().filter(|t| t.refused()).collect();
    if !refused.is_empty() {
        told.refused = true;
        said += &excuse::forms(
            refused
                .iter()
                .any(|t| t.over[HIGH] || t.excuse != Excuse::None),
        );
    }
    said
}

// What a test that is only named may be given in place of a faster form.
const EXCUSED: &str = ", or say above it why it is slow (// SLOW: <why>)";
// How a bar of the test's own is told, and what may be given there in place of a faster form.
const EXPECTS: &str = "over 3 times the time that its own checklist expects";
const RECOUNTED: &str = ", or count again at line 7 where it left out something the test must do, never because the test is slow";
