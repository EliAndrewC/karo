// The processor seconds on a step's line (`spent.rs`): its own programs' and no neighbor's, and none said where none ran.

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use super::phases::phases;
use super::{kept_crates, own, scratch, world_with};
use crate::rustc::phase::{pass, stretch_beside, wrote_compiled, wrote_lint, Compiled};
use crate::rustc::run::{run, Ran};
use crate::rustc::spent::{noted, of, since, thread};
use crate::rustc::World;

// A shell whose own child works until the two hundredths of a second that `/proc` counts of it are full, and one that only waits. A loop of so
// many turns takes as long as the shell is slow: of 60,000 it was 0.4 s, twice.
const WORKS: &str = "sh -c 'n=0; while [ $n -lt 2 ]; do read -r s < /proc/$$/stat; set -- ${s##*) }; n=$((${12}+${13})); done'; exit 3";
const WAITS: &str = "sleep 0.03";

fn sh(script: &str) -> i32 {
    run("sh", &own(&["-c", script]), &BTreeMap::new()).code
}

// Catches a field read one off, a name holding a space or `)` shifting them, and a file that is no such line given a figure.
#[test]
fn the_four_times_are_summed_whatever_the_name() {
    let dir = scratch("spent-stat");
    let at = dir.join("stat");
    let line = "7 (a b) c) S 1 2 3 4 5 6 7 8 9 10 150 50 200 100 20 0 1\n";
    std::fs::write(&at, line).unwrap();
    assert_eq!(of(&at), Some(5.0));
    std::fs::write(&at, "7 (a) S 1 2 3\n").unwrap();
    assert_eq!((of(&at), of(&dir.join("none"))), (None, None));
}

// Catches a thread's clock that stands still, or that counts a wait.
#[test]
fn a_thread_s_own_processor_time_goes_on_only_as_it_works() {
    let began = thread();
    let mut now = began;
    while now <= began {
        now = thread();
    }
    std::thread::sleep(std::time::Duration::from_millis(5));
    assert!(thread() - now < 0.005);
}

// Catches a program's children left out, a wait counted as work, an exit code lost to the reading, a step given what a neighbor on
// another thread used, one given what ran before it, and 0 said where nothing ran;
// of the bytes written beside them, a neighbor's told, a child's lost and a figure where nothing ran.
#[test]
fn a_step_has_its_own_programs_seconds_alone() {
    let (root, _, _) = kept_crates();
    let world = world_with(&root, "exit 0");
    let line = |began| {
        let crates = [root.join("rust/a/Cargo.toml")];
        wrote_compiled(&world, "build", &crates, (began, 0), &Compiled::default());
        phases(&root).pop().unwrap()["cpu"].as_f64()
    };
    let began = SystemTime::now();
    assert_eq!(line(began), None);
    let beside = std::thread::scope(|s| s.spawn(|| (sh(WORKS), since(began))).join().unwrap());
    assert_eq!((beside.0, beside.1.unwrap() > 0.0), (3, true));
    assert_eq!(line(began), None);
    assert_eq!(sh(WAITS), 0);
    let waited = line(began).unwrap();
    assert_eq!(sh(WORKS), 3);
    let worked = line(began).unwrap();
    assert!(waited < 0.03 && worked > waited, "{waited} {worked}");
    assert_eq!(line(SystemTime::now()), None);
    // the build's folder is on a disk
    let at = std::env::current_exe().unwrap();
    let at = at.with_extension(format!("spent-{}", std::process::id()));
    let writes = format!("head -c 3000000 /dev/zero > '{0}'; rm '{0}'", at.display());
    let told = || {
        line(began);
        phases(&root).pop().unwrap()["wrote"].as_u64()
    };
    std::thread::scope(|s| s.spawn(|| sh(&writes)).join().unwrap());
    let before = told().unwrap();
    assert_eq!(sh(&writes), 0);
    let wrote = told().unwrap() - before;
    assert!(
        before < 3_000_000 && (3_000_000..4_000_000).contains(&wrote),
        "{before} {wrote}"
    );
    line(SystemTime::now());
    assert!(phases(&root).pop().unwrap()["wrote"].is_null());
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Catches a reading beside other threads given what those used, or not given the programs it started itself.
#[test]
fn a_stretch_beside_other_threads_has_its_own_thread_s_seconds_alone() {
    let (root, _, _) = kept_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        unsaid: Duration::ZERO,
        ..w
    });
    let its = [root.join("rust/a/Cargo.toml")];
    let line = |go: &dyn Fn()| {
        stretch_beside(&world, "cover-read", &its, go);
        let said = phases(&root).pop().unwrap();
        assert_eq!(said["crates"][0], "rust/a");
        said["cpu"].as_f64().unwrap()
    };
    let beside = line(&|| {
        std::thread::scope(|s| {
            s.spawn(|| noted(50.0, 0));
        });
    });
    assert!(beside < 50.0, "{beside}");
    assert!(line(&|| noted(50.0, 0)) >= 50.0);
}

// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
// Catches a lint line with one pass's seconds or bytes written alone or with no bytes, one given those of another crate's pass on the same
// thread, and a figure where no program ran.
#[test]
fn a_lint_s_line_has_the_seconds_and_bytes_of_all_its_passes() {
    let (root, _, _) = kept_crates();
    let world = world_with(&root, "exit 0");
    let ran = |spent: Option<(f64, u64)>| {
        pass(|| {
            spent
                .into_iter()
                .for_each(|(used, wrote)| noted(used, wrote));
            Ran {
                code: 0,
                stdout: String::new(),
                stderr: String::new(),
            }
        })
    };
    let (first, second) = std::thread::scope(|s| {
        let other = s.spawn(|| ran(Some((3.0, 300))).1);
        let first = ran(Some((2.0, 200))).1;
        ran(Some((40.0, 4000)));
        (first, other.join().unwrap())
    });
    let worked = first.worked.unwrap() + second.worked.unwrap();
    let both = first.and(second);
    assert!((both.worked.unwrap() - worked).abs() < 1e-9);
    let line = |count: &Compiled| {
        let krate = root.join("rust/a/Cargo.toml");
        wrote_lint(&world, &krate, (SystemTime::now(), 0), count, None);
        phases(&root).pop().unwrap()
    };
    let said = line(&both);
    let cpu = said["cpu"].as_f64().unwrap();
    assert!(
        (5.0..40.0).contains(&cpu) && said["worked"].is_f64(),
        "{said}"
    );
    assert_eq!(said["wrote"], 500);
    let none = line(&Compiled::default());
    assert!(none["wrote"].is_null());
    assert!(none["cpu"].is_null() && none["worked"].is_null(), "{none}");
}
