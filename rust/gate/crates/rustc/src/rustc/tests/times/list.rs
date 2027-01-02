// `make test-times LIST=1`: the list of slow tests written, over a fake cargo and a stand-in test binary.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::*;
use crate::rustc::new_slow::KEPT;
use crate::rustc::times::list::{write, How, LIST};

const NO_WAIT: How = How {
    rounds: 1,
    apart: Duration::ZERO,
};

// The stand-in binary's tests: what each takes among the others, run one at a time, and alone.
const TESTS: [(&str, &str, &str); 8] = [
    ("m::whole", "ok <0.300s>", "0.250"),
    ("m::known_whole", "ok <0.300s>", "0.120"),
    ("m::known", "ok <0.090s>", "0.040"),
    ("m::slow", "ok <0.090s>", "0.030"),
    ("m::first", "ok <0.050s>", "0.004"),
    ("m::again", "ok <0.060s>", "0.050"),
    ("m::quick", "ok <0.002s>", "0.050"),
    ("m::off", "ignored", "0.050"),
];

fn binary(c: &fakes::Call) -> Ran {
    let lines =
        |of: &dyn Fn(&(&str, &str, &str)) -> String| TESTS.iter().map(of).collect::<String>();
    if c.words[0] == "--list" {
        return fakes::says(0, &lines(&|(n, _, _)| format!("{n}: test\n")));
    }
    // those near the bar run one at a time once more: `m::again` is fast there
    if c.words[3] == "--test-threads=1" && c.words.len() > 4 {
        fakes::noted(c.beside, "screens", &c.words[5..].join(" "));
        let said = |(n, said, _): &(&str, &str, &str)| {
            let said = if *n == "m::again" {
                "ok <0.003s>"
            } else {
                *said
            };
            let asked = c.words[5..].iter().any(|w| w == n);
            asked
                .then(|| format!("test {n} ... {said}\n"))
                .unwrap_or_default()
        };
        return fakes::says(0, &lines(&said));
    }
    if c.words.iter().any(|w| w == "--exact") {
        let (name, _, took) = TESTS.iter().find(|(n, _, _)| *n == c.words[3]).unwrap();
        fakes::noted(c.beside, "runs", name);
        return fakes::says(0, &format!("test {name} ... ok <{took}s>\n"));
    }
    assert!(c.words.iter().any(|w| w == "--test-threads=1"));
    fakes::says(0, &lines(&|(n, said, _)| format!("test {n} ... {said}\n")))
}

// Two crates, of which `rust/b` names no test binary, with the list as it stands holding `rows`.
fn listed_world(rows: &str) -> (TempDir, Held<World>) {
    let (root, _, _) = two_crates();
    std::fs::write(root.join("rust/a/Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
    let world = fakes::world_of(&root, |c| {
        let crate_a = c.words.last().unwrap().ends_with("rust/a/Cargo.toml");
        let build = c.opens("test --no-run ") && crate_a;
        fakes::says(
            0,
            &if build {
                fakes::names(c, "a-lib", "lib")
            } else {
                String::new()
            },
        )
    });
    fakes::give(&world.target.join("a-lib"), binary);
    std::fs::create_dir_all(root.join(LIST).parent().unwrap()).unwrap();
    std::fs::write(root.join(LIST), rows).unwrap();
    std::fs::create_dir_all(root.join(KEPT)).unwrap();
    let kept = "test\tms\twhy\na m::known\t40\tx\nm::known_whole (its git)\t120\tx\n";
    std::fs::write(root.join(KEPT).join("T1.tsv"), kept).unwrap();
    (root, world)
}

// The rows of the list, each without its date.
fn rows(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join(LIST)).unwrap();
    let rows = text.lines().filter(|l| l.starts_with("rust/"));
    rows.map(|l| l.rsplit_once('\t').unwrap().0.to_owned())
        .collect()
}

// Catches a test of 10 ms or more left out, one listed by its time among others, a reason not seen where its row names the crate or puts a remark after the
// name, one that excuses a test of 100 ms, a row of a crate or a test now gone left standing, and the day a row was found lost.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn every_test_of_ten_ms_alone_is_a_row_and_those_with_a_reason_are_not_counted() {
    let stood = "rust/a\tm::slow\t90.0\t10\tno\t2026-01-02\nrust/a\tm::gone\t90.0\t10\tno\t2026-01-02\nrust/gone\tm::x\t90.0\t10\tno\t2026-01-02\n";
    let (root, world) = listed_world(stood);
    let done = dispatch(&world, &["test-times".to_owned(), "--list".to_owned()]);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
    let want = [
        "rust/a\tm::known\t40.0\t10\tyes",
        "rust/a\tm::known_whole\t120.0\t100\tno",
        "rust/a\tm::slow\t30.0\t10\tno",
        "rust/a\tm::whole\t250.0\t100\tno",
    ];
    assert_eq!(rows(&root), want);
    let text = std::fs::read_to_string(root.join(LIST)).unwrap();
    assert!(
        text.contains("m::slow\t30.0\t10\tno\t2026-01-02\n"),
        "{text}"
    );
    assert!(
        !text.contains("m::whole\t250.0\t100\tno\t2026-01-02\n"),
        "{text}"
    );
    let said = "3 of 10 ms or more, 2 of these 100 ms or more; 1 more have a reason\n";
    assert!(done.stdout.ends_with(said), "{}", done.stdout);
    let asked = dispatch(&world, &["test-times".to_owned(), "--counts".to_owned()]);
    assert_eq!((asked.code, asked.stdout), (0, done.stdout));
    // one fast among the others is not timed alone, and one fast alone is not run again
    assert_eq!(runs(&world).iter().filter(|r| *r == "m::first").count(), 1);
    let never = ["m::quick", "m::again", "m::off"];
    assert!(!runs(&world).iter().any(|r| never.contains(&r.as_str())));
    let screens = runs_of(&world.target, "screens");
    assert_eq!(screens.len(), 2);
    assert!(screens[0].contains("m::again") && !screens[0].contains("m::quick"));
    assert!(!screens[1].contains("m::again"), "{screens:?}");
}

// Catches a time written that a busy machine gave, a test so left unread taken for a fast one or not taken again, and a run that left one and is green.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_time_read_on_a_busy_machine_is_taken_again_and_never_written() {
    let stood = "rust/a\tm::slow\t90.0\t10\tno\t2026-01-02\n";
    let busy_for = |loops: usize| {
        let (root, world) = listed_world(stood);
        let met_so_far = AtomicUsize::new(0);
        let world = world.map(|w| World {
            beat: Box::new(move |_| {
                let busy = met_so_far.fetch_add(1, Ordering::Relaxed) < loops;
                Some(met(if busy { 5.0 } else { 1.0 }))
            }),
            ..w
        });
        (root, world)
    };
    let (root, world) = busy_for(usize::MAX);
    let done = write(&world, &["rust/a".to_owned()], &NO_WAIT);
    assert_eq!(done.code, 1);
    assert_eq!(rows(&root), ["rust/a\tm::slow\t90.0\t10\tno"]);
    let said = "NOT READ rust/a m::whole: the machine was too busy";
    assert!(done.stderr.contains(said), "{}", done.stderr);
    assert!(done.stderr.contains("LIST=1 CRATE=\"rust/a\""));
    // busy for the first runs alone: what they left is read in the round after
    let (root, world) = busy_for(15);
    let done = write(&world, &["rust/a".to_owned()], &NO_WAIT);
    assert_eq!((done.code, rows(&root).len()), (0, 4), "{}", done.stderr);
}

// Catches the rows of a crate that did not build taken out, a test with no time taken for a fast one, and a list that could not be written told as one that was.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn what_could_not_be_timed_is_told_and_keeps_its_row() {
    let stood = "rust/a\tm::slow\t90.0\t10\tno\t2026-01-02\n";
    let (root, world) = listed_world(stood);
    fakes::give(&world.target.join("a-lib"), |c| {
        fakes::says(
            0,
            if c.words[0] == "--list" {
                "m::slow: test\n"
            } else {
                ""
            },
        )
    });
    let done = write(&world, &["rust/a".to_owned()], &NO_WAIT);
    assert_eq!((done.code, rows(&root).len()), (1, 1));
    assert!(done
        .stderr
        .contains("NOT READ rust/a m::slow: it gave no time"));
    std::fs::remove_dir_all(root.join(LIST).parent().unwrap()).unwrap();
    let done = write(&world, &["rust/a".to_owned()], &NO_WAIT);
    assert!(done.stderr.contains("cannot be written"), "{}", done.stderr);
    let (root, _, _) = two_crates();
    let world = fakes::world_of(&root, |_| fakes::errs(101, "error: could not compile\n"));
    std::fs::create_dir_all(root.join(LIST).parent().unwrap()).unwrap();
    std::fs::write(root.join(LIST), stood).unwrap();
    let done = write(&world, &["rust/a".to_owned()], &NO_WAIT);
    assert_eq!((done.code, rows(&root).len()), (1, 1));
    assert!(done.stderr.contains("rust/a: the tests did not build"));
}

// Catches a program of quick tests run through once more for each screen.
// Asserts TESTS_DECIDE_ON_VALUES.slow_test_rewritten.
#[test]
fn a_program_of_quick_tests_alone_is_run_through_once() {
    let (root, world) = listed_world("");
    fakes::give(&world.target.join("a-lib"), |c| {
        fakes::noted(c.beside, "quick", &c.words.join(" "));
        let listed = c.words[0] == "--list";
        let said = if listed {
            "m::quick: test\n"
        } else {
            "test m::quick ... ok <0.002s>\n"
        };
        fakes::says(0, said)
    });
    let done = dispatch(&world, &["test-times".to_owned(), "--list".to_owned()]);
    assert_eq!((done.code, rows(&root).len()), (0, 0), "{}", done.stderr);
    assert_eq!(runs_of(&world.target, "quick").len(), 2);
}
