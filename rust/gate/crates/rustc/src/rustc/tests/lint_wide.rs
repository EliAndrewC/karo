// `rust lint --wide`, validation's lint, which `make static` runs (for `make done` and `make land`). With a width set, it runs every
// owed crate's passes side by side under one wide build slot, each in a target directory of its own, and never takes the small lane,
// which is left to the builders. With no width set it does so only for a large batch.

use std::path::Path;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use super::super::routed;
use super::alone::{fixture, lane_of, put};
use super::fakes::{errs, noted, passes, says, Call};
use super::phases::phases;
use crate::checks::scratch;
use crate::rustc::slot::mark::FILE;
use crate::rustc::{Ran, World};
use karo_os::tempdir::Held;

// A fake cargo whose clippy call, while none has yet had another running beside it, waits for one (30 s at the most: it is woken as the
// next starts), and notes `overlap` or `alone` in `seen` and its target directory, slot mark and jobserver (`pool` where it has one) in
// `dirs`.
fn overlapping() -> impl Fn(&Call) -> Ran {
    // the calls running, and whether two have met
    let running = (Mutex::new((0, false)), Condvar::new());
    move |c| {
        if !c.opens("clippy ") {
            return says(0, "");
        }
        let (now, woken) = &running;
        let mut at = now.lock().unwrap();
        at.0 += 1;
        at.1 |= at.0 > 1;
        woken.notify_all();
        let most = Duration::from_secs(30);
        at = woken.wait_timeout_while(at, most, |at| !at.1).unwrap().0;
        let seen = if at.1 { "overlap" } else { "alone" };
        noted(c.beside, "seen", seen);
        let held = match c.var("KARO_BUILD_SLOT_HELD") {
            "" => "none",
            held => held,
        };
        let pool = if c.var("CARGO_MAKEFLAGS").is_empty() {
            ""
        } else {
            "pool"
        };
        let line = format!("{} {held} {pool}", c.var("CARGO_TARGET_DIR"));
        noted(c.beside, "dirs", &line);
        at.0 -= 1;
        says(0, "")
    }
}

// A fake cargo whose clippy calls over crate `a` fail, each pass with its own words on stderr.
fn a_red(c: &Call) -> Ran {
    if !c.opens("clippy ") || !c.line().contains("/rust/a/") {
        return says(0, "");
    }
    let second = c.words.iter().any(|w| w == "--all-features");
    let pass = if second { "second" } else { "first" };
    errs(101, &format!("{pass} pass red\n"))
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

// The start marks of the marks' file at `path`, its `Token` lines passed over.
fn holds(path: &Path) -> Vec<String> {
    let mut marks = lines(path);
    marks.retain(|m| m.contains("\"ev\":\"Hold\""));
    marks
}

// `world` with the knob `KARO_LINT_WIDE` set to `width`.
fn wide(world: Held<World>, root: &Path, width: &str) -> Held<World> {
    world.map(|w| World {
        root: karo_text::env::Rooted::with(root, &[("KARO_LINT_WIDE", width)]),
        ..w
    })
}

// The steps of the `Phase` lines written past the first `before`.
fn steps_since(root: &Path, before: usize) -> Vec<String> {
    phases(root)[before..]
        .iter()
        .map(|l| l["step"].as_str().unwrap_or_default().to_owned())
        .collect()
}

// SLOW: four passes that wait for one another, and a second run over the same tree that must ask none.
#[test]
fn validation_s_lint_runs_its_passes_side_by_side_in_one_wide_slot_and_never_the_lane() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-slot");
    let world = wide(lane_of(&root, overlapping(), &dir), &root, "3").map(|w| World {
        slots: crate::rustc::slot::Slots {
            pool: Some(super::pool::pool_at(&dir, 8, 0)),
            ..w.slots
        },
        ..w
    });
    let before = phases(&root).len();
    let got = routed(&world, &words(&["lint", "--wide"]));
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(
        got.stdout.contains("lint clean on 2 crate(s)"),
        "{}",
        got.stdout
    );
    // the two crates' four passes side by side, never one at a time
    let seen = lines(&world.target.join("seen"));
    assert_eq!(seen.len(), 4, "{seen:?}");
    assert!(
        seen.iter().filter(|s| *s == "overlap").count() >= 2,
        "{seen:?}"
    );
    // each in a target directory of its own under the tree's, and under the one slot's mark, so that nothing beneath it takes a slot
    // again; and on the jobserver that the one slot's take joined, shared among the three side by side
    for line in lines(&world.target.join("dirs")) {
        let (rest, jobs) = line.rsplit_once(' ').unwrap();
        assert_eq!(jobs, "pool", "{line}");
        let (target, held) = rest.split_once(' ').unwrap();
        assert!(
            target.starts_with(&format!("{}/lint-wide-", world.target.display())),
            "{line}"
        );
        assert_eq!(held, "1", "{line}");
    }
    // one wide slot's mark, the lint's, naming both crates; no lane taken, a lint line a crate
    let marks = holds(&dir.join(FILE));
    assert_eq!(marks.len(), 1, "{marks:?}");
    let mark: serde_json::Value = serde_json::from_str(&marks[0]).unwrap();
    assert_eq!(mark["slot"], "wide");
    assert_eq!(mark["step"], "lint");
    assert_eq!(mark["crates"], serde_json::json!(["rust/b", "rust/a"]));
    let steps = steps_since(&root, before);
    assert!(!steps.iter().any(|s| s == "slot-small"), "{steps:?}");
    assert_eq!(
        steps.iter().filter(|s| *s == "lint").count(),
        2,
        "{steps:?}"
    );
    // both green and kept: the next run asks nothing
    let again = routed(&world, &words(&["lint", "--wide"]));
    assert_eq!(again.code, 0);
    assert_eq!(
        again.stdout.matches("unchanged on").count(),
        2,
        "{}",
        again.stdout
    );
    assert_eq!(lines(&world.target.join("seen")).len(), 4);
    // nothing owed takes no slot: the all-kept run writes no second mark
    assert_eq!(holds(&dir.join(FILE)).len(), 1);
}

#[test]
fn a_crate_s_red_passes_are_its_answer_beside_the_rest_green() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-red");
    let world = wide(lane_of(&root, a_red, &dir), &root, "3");
    let got = routed(&world, &words(&["lint", "--wide"]));
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.contains("lint FAILED on rust/a"),
        "{}",
        got.stderr
    );
    assert!(got.stderr.contains("first pass red"), "{}", got.stderr);
    assert!(got.stderr.contains("second pass red"), "{}", got.stderr);
    assert!(!got.stderr.contains("FAILED on rust/b"), "{}", got.stderr);
    assert!(
        got.stderr.contains("1 crate(s) failed lint"),
        "{}",
        got.stderr
    );
    // one place: a red first pass stops no second
    let dir = scratch("lint-wide-red-one");
    let one = wide(lane_of(&root, a_red, &dir), &root, "1");
    let got = routed(&one, &words(&["lint", "--wide"]));
    assert_eq!(got.code, 1);
    assert!(got.stderr.contains("first pass red"), "{}", got.stderr);
    let clippy: Vec<String> = lines(&one.target.join("calls"))
        .into_iter()
        .filter(|c| c.starts_with("clippy "))
        .collect();
    let on = |c: &str| clippy.iter().filter(|l| l.contains(c)).count();
    // (`b` stands green from the run above)
    assert_eq!((on("rust/a/"), on("rust/b/")), (2, 0), "{clippy:?}");
}

// Catches a wide lint killed partway losing the green of a crate whose passes had all ended (S3552).
#[test]
fn a_wide_lint_killed_partway_keeps_the_green_of_each_crate_that_ended() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-killed");
    // one place, and `a` built on `b`, so `b`'s two passes have ended when `a`'s second starts
    let dies = |c: &Call| {
        let second = c.words.iter().any(|w| w == "--all-features");
        assert!(!(second && c.line().contains("/rust/a/")), "killed");
        says(0, "")
    };
    let first = wide(lane_of(&root, dies, &dir), &root, "1");
    let lint = words(&["lint", "--wide"]);
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| routed(&first, &lint)));
    assert!(killed.is_err());
    let next = wide(lane_of(&root, passes, &dir), &root, "1");
    let got = routed(&next, &lint);
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(
        got.stdout.contains("lint unchanged on rust/b"),
        "{}",
        got.stdout
    );
    assert!(
        !got.stdout.contains("unchanged on rust/a"),
        "{}",
        got.stdout
    );
}

#[test]
fn a_width_of_none_and_a_lint_with_no_flag_keep_the_lane() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-none");
    let none = wide(lane_of(&root, passes, &dir), &root, "0");
    let before = phases(&root).len();
    assert_eq!(routed(&none, &words(&["lint", "--wide"])).code, 0);
    let steps = steps_since(&root, before);
    assert_eq!(
        steps.iter().filter(|s| *s == "slot-small").count(),
        4,
        "{steps:?}"
    );
    // the flag is the lint's alone
    let test = routed(&none, &words(&["test", "--wide"]));
    assert_eq!(test.code, 2);
    assert!(test.stderr.starts_with("usage:"), "{}", test.stderr);
}

// Asserts COMPILER_PLACES_SHARED.large_lint_side_by_side.
// Catches a small batch sent side by side, where that is slower: with no knob set, two crates keep the lane, a pass at a time.
#[test]
fn a_small_batch_with_no_knob_set_keeps_the_lane() {
    let (root, _) = fixture();
    let dir = scratch("lint-wide-default");
    let world = lane_of(&root, passes, &dir);
    let before = phases(&root).len();
    assert_eq!(routed(&world, &words(&["lint", "--wide"])).code, 0);
    let steps = steps_since(&root, before);
    assert_eq!(
        steps.iter().filter(|s| *s == "slot-small").count(),
        4,
        "{steps:?}"
    );
    // the lane's own marks, never the wide slot's
    let marks = holds(&dir.join(FILE));
    let slots: Vec<serde_json::Value> = marks
        .iter()
        .map(|m| serde_json::from_str::<serde_json::Value>(m).unwrap()["slot"].clone())
        .collect();
    assert!(!slots.contains(&serde_json::json!("wide")), "{marks:?}");
}

// Asserts COMPILER_PLACES_SHARED.large_lint_side_by_side.
// Catches a large batch, validation's, left to one pass at a time: with no knob set, 24 owed crates go side by side in one wide slot.
#[test]
fn a_large_batch_with_no_knob_set_goes_side_by_side_in_one_wide_slot() {
    let (root, _) = fixture();
    for i in 0..22 {
        std::fs::create_dir_all(root.join(format!("rust/c{i:02}/src"))).unwrap();
        put(&root, &format!("rust/c{i:02}/Cargo.toml"), "[package]\n");
        put(&root, &format!("rust/c{i:02}/src/lib.rs"), "//! x\n");
    }
    let dir = scratch("lint-wide-large");
    let world = lane_of(&root, passes, &dir);
    let before = phases(&root).len();
    let got = routed(&world, &words(&["lint", "--wide"]));
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    assert!(
        got.stdout.contains("lint clean on 24 crate(s)"),
        "{}",
        got.stdout
    );
    let steps = steps_since(&root, before);
    assert!(!steps.iter().any(|s| s == "slot-small"), "{steps:?}");
    let marks = holds(&dir.join(FILE));
    assert_eq!(marks.len(), 1, "{marks:?}");
    assert!(marks[0].contains("\"slot\":\"wide\""), "{marks:?}");
}

#[test]
fn a_crate_s_answer_joins_its_red_passes_words_under_the_first_one_s_code() {
    use crate::rustc::lint::joined;
    use crate::rustc::phase::Compiled;
    use crate::rustc::run::Ran;
    let of = |count: Option<usize>| Compiled {
        count,
        units: vec![serde_json::json!(count)],
        ..Compiled::default()
    };
    let ran = |code: i32, said: &str| Ran {
        code,
        stdout: String::new(),
        stderr: said.to_owned(),
    };
    // a green pass between two red ones adds its count alone, and a red one only what was not said yet
    let (got, count) = joined(vec![
        (ran(0, "first"), of(Some(1))),
        (ran(101, "error: a\n"), of(Some(2))),
        (ran(0, "third"), of(Some(4))),
        (ran(1, "error: a\nerror: b\n"), of(None)),
    ]);
    assert_eq!(
        (got.code, got.stderr.as_str(), count.count),
        (101, "error: a\nerror: b\n", None)
    );
    // all green: the last pass, its counts summed, none where one gave none
    let (got, count) = joined(vec![(ran(0, "a"), of(Some(1))), (ran(0, "b"), of(None))]);
    assert_eq!((got.stderr.as_str(), count.count), ("b", None));
    // each pass's crates are said
    assert_eq!(count.units.len(), 2);
}

// A fake cargo whose clippy calls over crate `a` fail as a lint does, naming a place, and note each call over it.
fn a_red_placed(c: &Call) -> Ran {
    if !c.opens("clippy ") || !c.line().contains("/rust/a/") {
        return says(0, "");
    }
    noted(c.beside, "red-calls", "a");
    errs(101, "error: unused\n  --> a/src/lib.rs:1:1\n")
}

// Asserts EXPENSIVE_RUN_NOT_REPEATED.red_stands_unchanged.
// Catches a red lint worked out again though nothing it reads changed, wide and a crate at a time, or after an edit taken back; and one
// kept over a moved text or a fresh run.
// SLOW: each of its lint runs starts fake programs and writes their files, and what it asks is the order of those runs
#[test]
fn a_red_lint_stands_until_its_text_moves() {
    for (name, width) in [("lint-red-kept-wide", "3"), ("lint-red-kept", "0")] {
        let (root, _) = fixture();
        let dir = scratch(name);
        let world = wide(lane_of(&root, a_red_placed, &dir), &root, width);
        let lint = words(&["lint", "--wide"]);
        assert_eq!(routed(&world, &lint).code, 1);
        let ran = || lines(&world.target.join("red-calls")).len();
        let first = ran();
        let before = phases(&root).len();
        let again = routed(&world, &lint);
        // the lane reads the red crate from its line
        let reds = phases(&root).split_off(before);
        assert!(
            reds.iter().any(|l| l["step"] == "lint" && l["code"] != 0),
            "{reds:?}"
        );
        assert_eq!((again.code, ran()), (1, first), "{}", again.stderr);
        assert!(again.stderr.contains("lint FAILED on rust/a"));
        assert!(again.stderr.contains("--> a/src/lib.rs:1:1"));
        assert!(again.stderr.contains("its last red stands"));
        // a comment alone moves the text the red was found in
        let source = root.join("rust/a/src/lib.rs");
        let was = std::fs::read(&source).unwrap();
        std::fs::write(&source, "// moved\n").unwrap();
        assert_eq!(routed(&world, &lint).code, 1);
        assert!(ran() > first);
        let second = ran();
        std::fs::write(&source, was).unwrap();
        assert_eq!((routed(&world, &lint).code, ran()), (1, second));
        let fresh = world.map(|w| World {
            no_reuse: true,
            ..w
        });
        assert_eq!(routed(&fresh, &lint).code, 1);
        assert!(lines(&fresh.target.join("red-calls")).len() > second);
    }
}
