// The processor seconds on a step's line (`spent.rs`): its own programs' and no neighbor's, and none said where none ran.

use std::collections::BTreeMap;
use std::time::SystemTime;

use super::phases::phases;
use super::{kept_crates, own, scratch, world_with};
use crate::rustc::phase::{wrote_compiled, Compiled};
use crate::rustc::run::run;
use crate::rustc::spent::{of, since, thread};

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
