// A NEW OR CHANGED TEST THAT IS SLOW, NAMED TO WHOEVER WROTE IT, OR REFUSED. The bars of a unit test's time, 10 and 100 ms,
// stood in writing with nothing that timed a test as it was written: of the 1,333 tests that three days added, 122 outside an `e2e` module took 100 ms or more, four fifths of the time
// of them all (`docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/new-slow-tests/results.md`).
//
// The first times are those of the run made anyway (`alive::TIMES`), and nothing is refused on one: beside others on a busy machine a test takes
// up to eight times as long. Only where a test is past a bar there is the change asked whose it is (`new_slow/whose.rs`), and only one that the
// change writes or alters is timed again, once the crate's programs have all passed: alone, up to `RUNS` times while it stays past the lower bar, with the
// machine's load taken out (`lone.rs`). It is past a bar where every one of those runs was, and its least time is the one told.
//
// NAMED FROM 10 MS, REFUSED FROM `REFUSED` WHERE IT IS NEW. A changed test is only named: nothing yet tells whether the change made it slow. One
// past a bar by its time, on a machine too busy for that to be sure, is named as that and written on the crate's `test` line; so is a new one that the clock read past `REFUSED` in every run and
// that only the load taken out brought under it, so that a check grown too lenient can be seen. A row in the
// named lists lets a test by at any time, whose reason is then there to read. Both of a builder's goals refuse, once every program of the crate has
// run: a whole `make rust-test` that only named one would keep the crate's green, and `make builder-checks` takes a kept green with no test
// run. Promotion does neither: nobody is writing the test there, and a slow one costs every later run of its crate.
//
// NOT SEEN: a run through `cargo test` (`FRESH=1`, which gives no times).
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten, TESTS_DECIDE_ON_VALUES.slow_new_test_named

mod whose;

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::git_starts::BUILDERS;
use super::lone::{self, Alone, Timer, Took, FAR, RUNS};
use super::{alive, shown, World};
use whose::Whose;

// The bars, in seconds: the GM's two, and the one from which a new test is refused.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten, TESTS_DECIDE_ON_VALUES.slow_new_test_named
const BARS: [(f64, &str); 3] = [
    (0.010, "10 ms or more"),
    (0.100, "100 ms or more"),
    (0.500, "REFUSED"),
];
// The place of the refusal among them, and of the upper bar.
// PROCESS: NONE - a place in the list above
const REFUSED: usize = 2;
// PROCESS: NONE - a place in the list above
const HIGH: usize = 1;
// The named lists of tests kept though slow: a file a task, a row a test, its name first and then a tab.
pub(super) const KEPT: &str = "specs/closed/features/491-fast-tests/kept-slow";

// The tests that the named lists hold.
pub(super) fn kept(root: &Path) -> BTreeSet<String> {
    let files = std::fs::read_dir(root.join(KEPT)).into_iter().flatten();
    let texts = files.filter_map(|f| std::fs::read_to_string(f.ok()?.path()).ok());
    let names = |text: String| -> Vec<String> {
        let rows = text.lines().filter_map(|l| l.split_once('\t'));
        rows.map(|(name, _)| name.to_owned()).collect()
    };
    texts.flat_map(names).collect()
}

// A test timed alone: its least time, the bars that every run of it was past, those that every run's time alone was, and whether every run was past
// the refusal by the clock, the load not taken out.
struct Timed {
    name: String,
    whose: Whose,
    least: Took,
    over: [bool; 3],
    past: [bool; 3],
    read: bool,
}

impl Timed {
    // The highest bar that it is told for, and whether the machine was too busy to say so for sure: none under the lowest. A changed
    // test has no refusal.
    fn bar(&self) -> Option<(usize, bool)> {
        let top = if self.whose == Whose::New {
            REFUSED
        } else {
            HIGH
        };
        let bar = (0..=top).rev().find(|i| self.past[*i])?;
        Some((bar, !self.over[bar]))
    }

    // A new test that only the load taken out keeps from its refusal.
    fn brought_under(&self) -> bool {
        self.whose == Whose::New && self.read && !self.over[REFUSED]
    }

    fn said(&self) -> String {
        let (calm, load) = (self.least.calm(), self.least.load());
        format!("{} {calm:.3} s ({load})", self.name)
    }

    fn row(&self) -> Value {
        json!({"test": self.name, "s": self.least.calm(), "read": self.least.seconds, "load": self.least.ratio, "new": self.whose == Whose::New})
    }
}

// The test `name`, which took `first` seconds beside others, timed: none where the program gave no time for it.
fn timed(
    timer: &mut Timer,
    (name, first): (String, f64),
    whose: Whose,
    alone: Alone,
) -> Option<Timed> {
    let most = FAR * BARS[REFUSED].0;
    let (mut over, mut past) = ([true; 3], [true; 3]);
    let mut least: Option<Took> = None;
    let mut read = true;
    for _ in 0..RUNS {
        let took = timer.run((&name, first), Some(most), alone)?;
        for (i, (bar, _)) in BARS.iter().enumerate() {
            over[i] &= took.over(*bar);
            past[i] &= took.past(*bar);
        }
        read &= took.seconds >= BARS[REFUSED].0;
        least = least.filter(|l| l.calm() <= took.calm()).or(Some(took));
        if took.ended || !over[0] {
            break;
        }
    }
    least.map(|least| Timed {
        name,
        whose,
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
// bar, a line a kind and bar; `told` takes the rest. `alone` runs that program with the words it is given.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_new_test_named
pub(super) fn named(
    world: &World,
    manifest: &Path,
    ran: &[String],
    alone: Alone,
    told: &mut Slow,
) -> String {
    let past = lone::tests(ran).filter(|(t, _)| *t >= BARS[0].0);
    let mut slow: Vec<(String, f64)> = past.map(|(t, n)| (n.to_owned(), t)).collect();
    if slow.is_empty() || !BUILDERS.contains(&world.make.as_str()) {
        return String::new();
    }
    let kept = kept(&world.root);
    slow.retain(|(n, _)| !kept.contains(n));
    let krate = shown(world, manifest);
    let names: Vec<&str> = slow.iter().map(|(n, _)| n.as_str()).collect();
    let whose = whose::whose(&world.root, &krate, &names);
    let mut timer = Timer::new(&*world.beat);
    let ours = slow.into_iter().zip(whose);
    let mut all: Vec<Timed> = ours
        .filter_map(|(test, whose)| timed(&mut timer, test, whose?, alone))
        .collect();
    all.sort_by(|a, b| b.least.calm().total_cmp(&a.least.calm()));
    let mut said = String::new();
    let mut line = |kind: &str, bar: &str, of: &dyn Fn(&Timed) -> bool| {
        let tests: Vec<String> = all.iter().filter(|t| of(t)).map(Timed::said).collect();
        if !tests.is_empty() {
            said += &format!("{} {kind}TESTS of {krate}, {bar}: {} - rewrite each to hand the code its values, or in a smaller form (docs/process/TESTS_DECIDE_ON_VALUES/), or give its reason in a row of {KEPT}/<task>.tsv\n", alive::SLOW, tests.join(", "));
        }
    };
    for (kind, whose) in [("NEW ", Whose::New), ("CHANGED ", Whose::Changed)] {
        for (i, (_, bar)) in BARS.iter().enumerate().rev() {
            line(kind, bar, &|t| {
                t.whose == whose && t.bar() == Some((i, false))
            });
        }
    }
    let unsure = |t: &Timed| t.bar().is_some_and(|(_, unsure)| unsure);
    line("", "on a machine too busy to be sure", &unsure);
    for t in &all {
        if unsure(t) || t.brought_under() {
            told.spared.push(t.row());
        }
        if t.whose == Whose::New && t.over[HIGH] {
            told.high.push(t.name.clone());
        }
        told.refused |= t.bar() == Some((REFUSED, false));
    }
    said
}
