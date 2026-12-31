// A NEW TEST THAT IS SLOW, NAMED TO WHOEVER WROTE IT, OR REFUSED. The bars of a unit test's time, 10 and 100 ms,
// stood in writing with nothing that timed a test as it was written: of the 1,333 tests that three days added, 122 outside an `e2e` module took 100 ms or more, four fifths of the time
// of them all (`docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/new-slow-tests/results.md`).
//
// The times are those of the run made anyway (`alive::TIMES`). Only where a test is past a bar is the change asked which tests it adds, and
// only those are run again, alone, up to `RUNS` times while they stay past it, the least time kept: beside others on a busy machine a test takes up
// to eight times as long.
//
// NAMED FROM 10 MS, REFUSED FROM `REFUSED`. A time moves with the machine's load, so one near a bar is only said: alone, the least of three, 142
// of 507 sound tests still passed 100 ms at a load of 60 to 80. At `REFUSED` 3 did. A row in the named lists lets a test by at any time,
// whose reason is then there to read. Both of a builder's goals refuse, once every program of the crate has run: a whole `make rust-test` that
// only named one would keep the crate's green, and `make builder-checks` takes a kept green with no test run. Promotion does neither: nobody
// is writing the test there, and a slow one costs every later run of its crate.
//
// NOT SEEN: a test that a macro writes, one of a run through `cargo test` (`FRESH=1`, which gives no times), and one that
// bears the name of a test the change removes from its crate, which is taken for the same test moved.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten, TESTS_DECIDE_ON_VALUES.slow_new_test_named

use std::collections::BTreeSet;
use std::path::Path;

use super::git_starts::BUILDERS;
use super::times::RUNS;
use super::{alive, own, shown, start, Ran, World};

// The lower bar, in seconds: the GM's ruling.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
const LOW: f64 = 0.010;
// The upper.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
const HIGH: f64 = 0.100;
// The time, in seconds, from which one is refused.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_new_test_named
const REFUSED: f64 = 0.500;
// A time alone, in seconds, that no other is taken for: the least of three passed it for none of the 507.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_new_test_named
const SURE: f64 = 1.0;
// The named lists of tests kept though slow: a file a task, a row a test, its name first and then a tab.
pub(super) const KEPT: &str = "specs/closed/features/491-fast-tests/kept-slow";

// The functions that `diff` adds and does not also remove.
pub(super) fn added(diff: &str) -> BTreeSet<&str> {
    let of = |sign: char| -> BTreeSet<&str> {
        let lines = diff.lines().filter_map(|l| l.strip_prefix(sign));
        lines.filter_map(function).collect()
    };
    &of('+') - &of('-')
}

// The function that a line of code opens.
fn function(line: &str) -> Option<&str> {
    let line = line.trim_start();
    let line = line.strip_prefix("pub ").unwrap_or(line);
    let line = line.strip_prefix("async ").unwrap_or(line);
    line.strip_prefix("fn ")?.split(['(', '<']).next()
}

// The functions that the tree's change adds to the crate at `krate`, an untracked file's among them.
fn since(root: &Path, krate: &str) -> BTreeSet<String> {
    let sides = karo_base::untracked::since(root, &start::base_of(root));
    let mut args = vec!["diff", "--no-renames", "--no-color", "-U0"];
    args.extend(sides.iter().map(String::as_str));
    args.extend(["--", krate]);
    let mut diff = crate::plan::git_line(root, &args);
    for file in karo_base::untracked::under(root, &[krate]) {
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        text.lines().for_each(|l| {
            diff.push_str("\n+");
            diff.push_str(l);
        });
    }
    added(&diff).into_iter().map(str::to_owned).collect()
}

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

// The tests of `lines` past the lower bar that are no `e2e` module's.
fn past(lines: &[String]) -> Vec<(f64, String)> {
    let all = alive::timed(lines).into_iter();
    let all = all.map(|(t, n)| (t, n.strip_suffix(" - should panic").unwrap_or(n)));
    let unit = all.filter(|(t, n)| *t >= LOW && !n.split("::").any(|m| m == "e2e"));
    unit.map(|(t, n)| (t, n.to_owned())).collect()
}

// The tests `slow`, each with the least of its times alone, those that fell under the lower bar left out. `alone` runs the test program with
// the words it is given.
fn least(slow: Vec<(f64, String)>, alone: &dyn Fn(&[String]) -> Ran) -> Vec<(f64, String)> {
    // what a test took beside others says nothing of what it takes
    let mut left: Vec<(f64, String)> = slow.into_iter().map(|(_, n)| (0.0, n)).collect();
    for run in 0..RUNS {
        let ask = |t: f64| run == 0 || t < SURE;
        let asked: Vec<String> = left
            .iter()
            .filter(|(t, _)| ask(*t))
            .map(|(_, n)| n.clone())
            .collect();
        if asked.is_empty() {
            break;
        }
        let words = [
            own(&alive::TIMES),
            asked,
            own(&["--exact", "--test-threads=1"]),
        ]
        .concat();
        let now = past(&alive::split(&alone(&words).stdout).1);
        left.retain_mut(|(least, n)| {
            let took = now.iter().find(|(_, m)| m == n).map(|(t, _)| *t);
            let stays = took.is_some() || !ask(*least);
            *least = match took {
                Some(t) if run > 0 => t.min(*least),
                _ => took.unwrap_or(*least),
            };
            stays
        });
    }
    left
}

// Of a crate's run: its new tests of 100 ms or more, for its `test` line, and whether one is refused.
#[derive(Default)]
pub(super) struct Slow {
    pub(super) high: Vec<String>,
    pub(super) refused: bool,
}

// What a builder's green run of the crate `manifest`, whose per-test lines are `ran`, is told of its new tests past a bar, a line a bar; `told`
// takes the rest. `alone` runs the test program with the words it is given.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_new_test_named
pub(super) fn named(
    world: &World,
    manifest: &Path,
    ran: &[String],
    alone: &dyn Fn(&[String]) -> Ran,
    told: &mut Slow,
) -> String {
    let mut slow = past(ran);
    if slow.is_empty() || !BUILDERS.contains(&world.make.as_str()) {
        return String::new();
    }
    let krate = shown(world, manifest);
    let new = since(&world.root, &krate);
    slow.retain(|(_, n)| new.contains(n.rsplit("::").next().unwrap_or(n)));
    if !slow.is_empty() {
        let kept = kept(&world.root);
        slow.retain(|(_, n)| !kept.contains(n));
    }
    let mut slow = least(slow, alone);
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    let high = slow.partition_point(|(t, _)| *t >= HIGH);
    let refused = slow.partition_point(|(t, _)| *t >= REFUSED);
    let line = |bar: &str, tests: &[(f64, String)]| {
        let tests: Vec<String> = tests.iter().map(|(t, n)| format!("{n} {t:.3} s")).collect();
        let slow = alive::SLOW;
        (!tests.is_empty()).then(|| format!("{slow} NEW TESTS of {krate}, {bar}: {} - rewrite each to hand the code its values, or in a smaller form (docs/process/TESTS_DECIDE_ON_VALUES/), or give its reason in a row of {KEPT}/<task>.tsv\n", tests.join(", ")))
    };
    let lines = [
        line("REFUSED", &slow[..refused]),
        line("100 ms or more", &slow[refused..high]),
        line("10 ms or more", &slow[high..]),
    ];
    told.refused |= refused > 0;
    told.high.extend(slow.drain(..high).map(|(_, n)| n));
    lines.into_iter().flatten().collect()
}
