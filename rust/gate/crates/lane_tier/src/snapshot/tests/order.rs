// The order of a promotion's checks, and the run that a quick one ends: what takes seconds is asked before anything compiles, in an order
// nobody lists; a quick check's failure is told and asked of `develop` before the first compile; and no check left so is taken for passed.

use serde_json::json;

use super::super::order;
use super::*;
use crate::tier::line;

// The tier's targets as the real Makefile has them, and a few more. `later` compiles through a script that a script names.
const MAKEFILE: &str = "\
check-tier:
\t@:
builder-steps:
\t@top=\"$$(pwd)\"; \"$$top/scripts/gates/karo-gate.sh\" check builder-steps \"$$top\"
noted:
\t@\"$$(pwd)/scripts/noted.sh\" --all
rust-changed:
\t\"$$(pwd)/scripts/gates/karo-gate.sh\" rust test --own develop
later:
\t@sh scripts/later.sh
lost:
\t@sh scripts/no-such.sh
";

// A world whose base holds the Makefile, its scripts and `more`.
fn world_with(tag: &str, more: &[(&str, &str)]) -> World {
    let w = World::new(tag);
    let base = [
        ("Makefile", MAKEFILE),
        ("scripts/noted.sh", "# no cargo here\necho noted\n"),
        ("scripts/later.sh", "sh scripts/build.sh\n"),
        (
            "scripts/build.sh",
            "sh scripts/later.sh\ncargo build --release\n",
        ),
    ];
    for (file, text) in base.iter().chain(more) {
        commit(&w.root, file, text);
    }
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", r, "HEAD"]);
    }
    w
}

pub(super) fn world(tag: &str) -> World {
    world_with(tag, &[])
}

fn named(checks: &[&str]) -> Vec<String> {
    checks.iter().map(|c| (*c).to_owned()).collect()
}

pub(super) fn tier<'a>(
    w: &'a World,
    checks: &'a [String],
    tree: &'a dyn Fn(&str) -> Result<PathBuf, String>,
    make: &'a dyn Fn(&Path, &str, &Path) -> i32,
) -> Tier<'a> {
    Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks,
        tree,
        make,
        together: None,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    }
}

// One step of the tier over `checks`, `make` its stand-in.
pub(super) fn stepped(
    w: &World,
    checks: &[&str],
    make: &dyn Fn(&Path, &str, &Path) -> i32,
) -> bool {
    let checks = named(checks);
    let t = |c: &str| brought(&w.common, c);
    step(&tier(w, &checks, &t, make), &mut None).unwrap()
}

// The order of `checks` on the world's checkout: the quick ones and the slow.
fn ordered(w: &World, checks: &[&str]) -> (Vec<String>, Vec<String>) {
    let checks = named(checks);
    let t = |c: &str| brought(&w.common, c);
    let make =
        |tree: &Path, target: &str, attempt: &Path| super::super::make(tree, target, attempt);
    let o = order::of(&tier(w, &checks, &t, &make), &w.root, &checks);
    (o.quick, o.slow)
}

// A run in the tier's log that asked `target` and took `minutes`.
fn ran(w: &World, target: &str, minutes: f64) {
    let said =
        json!({"id": "check-0", "checks": [{"target": target, "code": 0, "minutes": minutes}]});
    line(&w.common, "run", &said).unwrap();
}

// Catches a check that compiles put among the quick ones: by its own command, through a script's script, or because nothing could be read.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_check_is_quick_by_what_its_command_calls_and_slow_where_that_cannot_be_read() {
    let w = world("check-order-kind");
    // however short its runs were, one that can compile is no quick one
    ran(&w, "rust-changed", 0.0);
    let (quick, slow) = ordered(
        &w,
        &[
            "rust-changed",
            "later",
            "lost",
            "no-such-target",
            "builder-steps",
            "noted",
        ],
    );
    assert_eq!(quick, ["builder-steps", "noted"]);
    assert_eq!(slow, ["later", "lost", "no-such-target", "rust-changed"]);
}

// Catches an order taken from the list, from one run or from runs long past, and a new check put last.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn checks_run_by_the_median_of_their_last_twenty_runs_and_a_new_one_first() {
    let w = world("check-order-median");
    // no run yet: as the setting names them
    let all = ["noted", "builder-steps"];
    assert_eq!(ordered(&w, &all).0, all);
    // of 31 runs the 11 oldest, long ones, are out of the reading, and one slow run since does not move the median
    for _ in 0..11 {
        ran(&w, "builder-steps", 900.0);
    }
    for n in 0..20 {
        ran(&w, "builder-steps", if n == 7 { 50.0 } else { 0.01 });
        ran(&w, "noted", 0.5);
    }
    assert_eq!(ordered(&w, &all).0, ["builder-steps", "noted"]);
    // a run that named the check with more words is a run of that check, and one never run goes first of its kind
    ran(&w, "rust-changed RUST_OWN=abc", 3.0);
    let (_, slow) = ordered(&w, &["rust-changed", "later"]);
    assert_eq!(slow, ["later", "rust-changed"]);
}

// Two quick checks fail: the run ends before the first compile, `develop` is asked for neither, and both are named. Catches a compile run
// for a batch that cannot be promoted, and a red told of one check alone.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_quick_red_ends_the_run_with_nothing_compiled_and_names_every_quick_red() {
    let w = world("check-order-two");
    w.hand_in("a.md");
    let compiled = RefCell::new(0);
    let checks = ["rust-changed", "builder-steps", "noted"];
    stepped(&w, &checks, &|_, target, _| {
        *compiled.borrow_mut() += i32::from(target == "rust-changed");
        i32::from(target != "rust-changed")
    });
    let told: Vec<Value> = of(&w, "failed")
        .iter()
        .map(|l| l["check"].clone())
        .collect();
    let both = json!(["builder-steps", "noted"]);
    assert_eq!(json!(told), both);
    assert!(of(&w, "asked-develop").is_empty());
    let run = of(&w, "run").remove(0);
    assert_eq!((&run["ended"], &run["red"]), (&both, &both));
    assert_eq!(run["unrun"], json!(["rust-changed"]));
    assert_eq!(compiled.into_inner(), 0);
}

// A check whose red is only reported ends nothing, is asked of nobody and is named under `reported`, a quick one too.
// Asserts GATE_PREFLIGHT_FIRST.promotion_cheap_first.
#[test]
fn a_reported_check_s_red_ends_no_run() {
    let lint = format!("{MAKEFILE}lint-changed:\n\t@echo l\n");
    let w = world_with("check-order-reported", &[("Makefile", &lint)]);
    let s = w.hand_in("a.md");
    stepped(&w, &["rust-changed", "lint-changed"], &|_, target, _| {
        i32::from(target == "lint-changed")
    });
    let run = of(&w, "run").remove(0);
    assert_eq!(run["reported"], json!(["lint-changed"]));
    assert_eq!(run["checks"][0]["target"], "lint-changed");
    assert!(of(&w, "failed").is_empty() && of(&w, "asked-develop").is_empty());
    assert_eq!(w.tip(DEVELOP), s);
}
