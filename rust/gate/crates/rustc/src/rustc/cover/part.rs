// A COVERAGE TASK'S TESTS, RUN IN THE COVERAGE FOLDER (538 T33, T42). `make rust-test ONLY=` built into the tree's ordinary folder, which
// holds none of what a coverage run compiled: in trial 4 of 538 the first such run of `measure` compiled 26 crates, six minutes after
// coverage had compiled 27 of the same code. `make builder-checks` did the same in trial 5: two builds of 173 and 193 s. So a crate that a
// coverage run of this hold took is built by the coverage run's own call, in its folder, for a filtered `make rust-test` and for the checks
// of a task, and its tests are run there. The next coverage run then finds it built. No report is made.
//
// A COVERAGE RUN'S OWN PASS CANNOT STAND FOR THEM in a crate the task wrote a test of: coverage times no new test and counts no real `git`
// (`new_slow::owed`), and it keeps no green where a line is left unreached. So the tests are run again, and only nothing is compiled.
//
// The tests are run as any other (`side.rs`), so a failing one is told in the same words, and the green is kept under the same key. A slow new
// test is refused by the same bars: of 779 tests timed one by one in both builds, 13 were past 10 ms only in the coverage build and 15 only in
// the ordinary one (`docs/process/COVERAGE_FLOOR_FULL/measurements/2027-01-01/538-t42-checks/results.md`). Their profiles go nowhere (`side::cargo_s`).
//
// WHAT STAYS IN THE ORDINARY FOLDER: a whole `make rust-test`, a crate that no coverage run of this hold took, and a
// crate with tests outside its library, which the coverage build does not hold.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::super::kept::{Kept, Verdict};
use super::super::once::Built;
use super::super::{only, side, unit_tests_only, Ran, World};
use super::{build, cover_dir, cover_env, tries};

// The make target whose filtered runs are served here.
const NAMED: &str = "rust-test";
// Those whose every test run is: a task's checks, and a repair's.
const CHECKS: [&str; 2] = ["builder-checks", "crate-checks"];

// The crates of `found` whose tests are to be run in the coverage folder, and the others.
pub(in crate::rustc) fn parted(
    world: &World,
    cmd: &str,
    found: &[PathBuf],
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let make = world.make.as_str();
    let asked = CHECKS.contains(&make) || (make == NAMED && !world.only.is_empty());
    if cmd != "test" || !asked || only::by_name(&world.only) || world.no_reuse {
        return (Vec::new(), found.to_vec());
    }
    let took = tries::covered(world);
    let here =
        |m: &PathBuf| took(m) && unit_tests_only(m) && cover_dir(world, m).join("target").is_dir();
    found.iter().cloned().partition(here)
}

// The tests of `crates` asked and run: a crate whose kept green stands runs nothing.
pub(in crate::rustc) fn built<'a>(
    world: &World,
    crates: &'a [PathBuf],
    inputs: Option<&Kept>,
) -> Built<'a> {
    let ask = |m: &'a PathBuf| {
        let (verdict, stands) = Verdict::standing(world, "test", m, inputs);
        (m, (verdict, stands == Some(true)))
    };
    let asked: Vec<_> = crates.iter().map(ask).collect();
    let owed = asked.iter().filter(|(_, ask)| !ask.1);
    let owed = owed.map(|(m, ask)| ((*m).clone(), ask.0.clone())).collect();
    Built {
        done: tested(world, owed, inputs),
        asked,
        ..Built::default()
    }
}

// The tests of the crates `owed`, each crate's answer: its tests', or its build's where that failed.
fn tested(
    world: &World,
    mut owed: BTreeMap<PathBuf, Verdict>,
    inputs: Option<&Kept>,
) -> BTreeMap<PathBuf, Ran> {
    if owed.is_empty() {
        return BTreeMap::new();
    }
    let mut families: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    for manifest in owed.keys() {
        let of = families.entry(cover_dir(world, manifest)).or_default();
        of.push(manifest.clone());
    }
    let mut said =
        "rust-checks: built in the coverage folder, whose builds the next coverage run takes\n"
            .to_owned();
    let (mut ready, mut red) = (Vec::new(), BTreeMap::new());
    for (work, group) in families {
        let env = cover_env(world, &group[0], &work);
        let group: Vec<&PathBuf> = group.iter().collect();
        for (manifest, built) in build(world, &env, (&group, true), &mut said) {
            match built {
                Ok(exe) => ready.push((manifest, exe.display().to_string())),
                Err(why) => {
                    red.insert(manifest, why);
                }
            }
        }
    }
    eprint!("{said}");
    let ((), mut done) = side::beside(world, ("test", inputs), ready.len(), |start| {
        for (manifest, exe) in ready {
            start(side::Job {
                verdict: owed.remove(&manifest),
                ..side::Job::whole(&manifest, vec![exe])
            });
        }
    });
    done.append(&mut red);
    done
}
