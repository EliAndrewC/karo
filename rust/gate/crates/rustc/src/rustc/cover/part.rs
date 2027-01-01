// A COVERAGE TASK'S NAMED TESTS, RUN IN THE COVERAGE FOLDER (538 T33). `make rust-test ONLY=` built into the tree's ordinary folder, which
// holds none of what a coverage run compiled: in trial 4 of 538 the first such run of `measure` compiled 26 crates, six minutes after
// coverage had compiled 27 of the same code. So where a held tree's coverage has run over every crate asked, a filtered `make
// rust-test` builds by the coverage run's own call, in its folder, and runs the named tests of that program. The next coverage run
// then finds it built. No report is made, and no green kept: the coverage run after it keeps the crate's.
//
// The tests are run as any other (`side.rs`), so a failing one is told in the same words. Their profiles go nowhere (`side::cargo_s`). No new
// test is refused here as slow: the bars are those of a plain build, and this one's tests take up to several times as long.
//
// WHAT STAYS IN THE ORDINARY FOLDER: a run of whole crates, one of `make builder-checks`, a crate that no coverage run of this hold took, and a
// crate with tests outside its library, which the coverage build does not hold.
// PROCESS: COVERAGE_FLOOR_FULL.own_lines_own_tests

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::super::{only, side, unit_tests_only, Ran, World};
use super::{build, cover_dir, cover_env, tries};

// The make target whose filtered runs are served here.
const TARGET: &str = "rust-test";

// Whether the run's tests are to be run in the coverage folder.
pub(in crate::rustc) fn serves(world: &World, cmd: &str, crates: &[PathBuf]) -> bool {
    let named = cmd == "test"
        && world.make == TARGET
        && !world.only.is_empty()
        && !only::by_name(&world.only)
        && !world.no_reuse;
    named
        && crates
            .iter()
            .all(|m| unit_tests_only(m) && cover_dir(world, m).join("target").is_dir())
        && tries::covered(world, crates)
}

// The run of the program `exe`, built for coverage.
fn job(manifest: &Path, exe: String) -> side::Job {
    side::Job {
        timed: false,
        ..side::Job::whole(manifest, vec![exe])
    }
}

// The named tests of `crates`, each crate's answer: its tests', or its build's where that failed.
pub(in crate::rustc) fn tested(world: &World, crates: &[PathBuf]) -> BTreeMap<PathBuf, Ran> {
    let mut families: BTreeMap<PathBuf, Vec<&PathBuf>> = BTreeMap::new();
    for manifest in crates {
        let of = families.entry(cover_dir(world, manifest)).or_default();
        of.push(manifest);
    }
    let mut said =
        "rust-checks: built in the coverage folder, whose builds the next coverage run takes\n"
            .to_owned();
    let (mut ready, mut red) = (Vec::new(), BTreeMap::new());
    for (work, group) in families {
        let env = cover_env(world, group[0], &work);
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
    let ((), mut done) = side::beside(world, ("test", None), ready.len(), |start| {
        for (manifest, exe) in ready {
            start(job(&manifest, exe));
        }
    });
    done.append(&mut red);
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    // A program built for coverage is held to no bar of time. It would catch a good new test refused for what the instruments cost it.
    // Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
    #[test]
    fn a_program_built_for_coverage_is_held_to_no_time() {
        let of = job(Path::new("rust/a/Cargo.toml"), "exe".to_owned());
        assert!(!of.timed && of.exes == ["exe"]);
        assert!(side::Job::whole(Path::new("a"), Vec::new()).timed);
    }
}
