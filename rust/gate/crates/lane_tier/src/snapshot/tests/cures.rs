// A `[blocking]` hand-in run as a cure on a prefix that lacks a change it was built on (`red/cures.rs`): red there for that absence
// alone, it is not charged with it, and the search goes on to the change the red is of.

use super::waits::{ejected, hand, lists_apart, step_once, world};
use super::*;

// The file of feature 77's blocking task T01, and its text.
pub(super) const CURE: (&str, &str) = (
    "specs/open/features/77-x/tasks/F77.T01.md",
    "---\nid: F77.T01\ntitle: the lane is broken\ntype: Lane\nblocking: yes\n---\n",
);

// The blocking hand-in: `uses.txt`, red without the `mod.txt` of the change it was built on, and `files`.
pub(super) fn cure(w: &World, files: &[(&str, &str)], built_on: &[&String]) -> String {
    let mut all = vec![CURE, ("uses.txt", "u\n")];
    all.extend(files);
    let on: Vec<String> = built_on.iter().map(|c| (*c).clone()).collect();
    hand(w, "T01", &all, &on)
}

// Each run of the first snapshot's prefix ending at `p`: whether alone, and its exit.
fn runs_at(w: &World, p: &str) -> Vec<(bool, i64)> {
    prefix_runs(w, "check-1")
        .iter()
        .filter(|r| r["prefix"] == p)
        .map(|r| (r["alone"] == true, r["code"].as_i64().unwrap()))
        .collect()
}

// The line of the cure `b` names its base's commit `d` alone, with no list of what it was built on.
fn base_named(w: &World, b: &str, d: &str) {
    lists_apart(w, &[&b.to_owned()]);
    std::fs::remove_file(w.common.join(karo_text::names::POOL_BUILT)).unwrap();
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap();
    let own = format!("\"commit\":\"{b}\"");
    assert!(text.contains(&own), "{text}");
    let named = text.replace(&own, &format!("{own},\"base_at\":\"{d}\""));
    std::fs::write(&log, named).unwrap();
}

// The cure's list of what it was built on stands in its `done` line here, in the lists' own file in the next, and in the third its line
// names its base's commit alone. The rules of the search alone are tried in `red/bisect/judged/tests.rs`.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_cure_red_for_a_change_the_prefix_lacks_is_not_charged_and_the_red_change_is() {
    let w = world("cures-absent");
    let start = w.tip(DEVELOP);
    let a = hand(&w, "T02", &[("one.txt", "1\n")], &[]);
    // the search's first prefix ends here, before what the cure was built on
    let y = hand(&w, "T05", &[("two.txt", "2\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    let x = hand(&w, "T04", &[("bad.txt", "b\n")], &[]);
    let b = cure(&w, &[], &[&a, &y, &d]);
    step_once(&w);
    assert_eq!(ejected(&w).first(), Some(&x), "never the cure {b}");
    assert!(!ejected(&w).contains(&b));
    // red with the cure, green alone; and no prefix that lacks the cure moves develop
    assert_eq!(runs_at(&w, &y), [(false, 2), (true, 0)]);
    let first = of(&w, "moved")
        .into_iter()
        .find(|l| l["id"] == "check-1" && l["from"] == start.as_str());
    assert!(first.is_none(), "{first:?}");
}

// The tier's step over `checks`, each red in what `red` says of the tree's files: `None` where it is green.
pub(super) fn said_step(
    w: &World,
    checks: &[&str],
    red: &dyn Fn(&dyn Fn(&str) -> bool) -> Option<String>,
) {
    let run = |tree: &Path, _: &str, attempt: &Path| {
        let said = red(&|f| tree.join(f).exists());
        std::fs::write(attempt, said.as_deref().unwrap_or_default()).unwrap();
        i32::from(said.is_some()) * 2
    };
    let checks: Vec<String> = checks.iter().map(|c| (*c).to_owned()).collect();
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &|c| brought(&w.common, c),
        make: &run,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &|_: &Path| {},
        env: &no_env,
        second: None,
    };
    step(&tier, &mut None).unwrap();
}

pub(super) fn panicked(test: &str) -> String {
    format!("thread '{test}' panicked at gate/crates/checks/src/x.rs:1:5:\n")
}

// `develop` holding `broken.txt`, the red the cure mends: each prefix is red without the cure.
pub(super) fn broken(tag: &str) -> World {
    let w = world(tag);
    hand(&w, "T06", &[("broken.txt", "b\n")], &[]);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    w
}

// The reds of a tree of [`broken`]: the cure's absent base, the red the cure mends, and the red change's own.
fn reds(has: &dyn Fn(&str) -> bool) -> (bool, bool, bool) {
    let cured = has("uses.txt");
    let mends = has("broken.txt") && !cured;
    (cured && !has("mod.txt"), mends, has("bad.txt"))
}

// The search's first prefix ends at `y`, before the cure's base `d`: red with the cure for that absence, and without it for the red
// it mends. The prefix that ends at `d` is green, so `y` is passed over and the red change past the base is ejected.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_prefix_red_twice_in_no_named_case_is_passed_where_the_cure_s_base_is_green() {
    let w = broken("cures-two-silent");
    let a = hand(&w, "T02", &[("one.txt", "1\n")], &[]);
    let y = hand(&w, "T05", &[("two.txt", "2\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    let x = hand(&w, "T04", &[("bad.txt", "b\n")], &[]);
    let b = cure(&w, &[], &[&a, &y, &d]);
    lists_apart(&w, &[&b]);
    said_step(&w, &["rust-test"], &silent);
    assert_eq!(runs_at(&w, &y), [(false, 2), (true, 2)]);
    assert_eq!(ejected(&w), [x]);
    // the longer prefix is run once, and answered where the search comes to it
    let at_base = prefix_runs(&w, "check-1");
    let same: Vec<bool> = at_base
        .iter()
        .filter(|r| r["prefix"] == d.as_str())
        .map(|r| r["same"].is_string())
        .collect();
    assert_eq!(same, [false, true], "{at_base:?}");
}

// The suite of a placed change is red before it with the cures and without, in a case each time that is not the other's: it is red
// there for the cure's sake alone, and the change is not spared.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_placed_change_is_not_spared_for_two_reds_of_its_suite() {
    let w = broken("cures-two-spared");
    let hook = ("scripts/sync-with-main.sh", "#!/bin/sh\n");
    let a = hand(&w, "T02", &[("one.txt", "1\n")], &[]);
    let x = hand(&w, "T04", &[hook, ("bad.txt", "b\n")], &[]);
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    cure(&w, &[], &[&a, &d]);
    said_step(&w, &["hooks-changed"], &|has| {
        let (absent, mends, own) = reds(has);
        let said: String = [(absent, "absent"), (mends, "mended"), (own, "own")]
            .iter()
            .filter(|(red, _)| *red)
            .map(|(_, case)| format!("  FAIL  {case}\n"))
            .collect();
        (!said.is_empty())
            .then(|| format!("HOOK TESTS FAILED: sync-with-main.sh (whole log kept: /x)\n{said}"))
    });
    assert!(of(&w, "spared").is_empty(), "{:?}", of(&w, "spared"));
    assert_eq!(ejected(&w), [x]);
    let before: Vec<(bool, i64)> = lines(&w.common)
        .iter()
        .filter(|l| l["event"] == "run" && l["prefix"] == a.as_str())
        .map(|l| (l["before"] == true, l["code"].as_i64().unwrap()))
        .collect();
    assert_eq!(before, [(true, 2), (false, 2)]);
}

// A chain whose first prefix asked ends at `y`, red with the cure and without it, each naming no case: `y`, then what `then` hands in,
// then the cure's base `d` and the cure.
fn red_base(tag: &str, then: &[(&str, &str)]) -> (World, String, Vec<String>, String) {
    let w = broken(tag);
    let y = hand(&w, "T05", &[("two.txt", "2\n")], &[]);
    let after: Vec<String> = then
        .iter()
        .map(|(task, file)| hand(&w, task, &[(file, "b\n")], &[]))
        .collect();
    let d = hand(&w, "T03", &[("mod.txt", "m\n")], &[]);
    let b = cure(&w, &[], &[&d]);
    base_named(&w, &b, &d);
    (w, y, after, d)
}

// The changes the base run was run again without, each with its exit.
fn without(w: &World) -> Vec<(String, i64)> {
    prefix_runs(w, "check-1")
        .iter()
        .filter_map(|r| {
            Some((
                r["without"].as_str()?.to_owned(),
                r["code"].as_i64().unwrap(),
            ))
        })
        .collect()
}

fn silent(has: &dyn Fn(&str) -> bool) -> Option<String> {
    let (absent, mends, own) = reds(has);
    (absent || mends || own || has("worse.txt")).then(String::new)
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn of_the_changes_up_to_a_red_base_the_one_whose_removal_is_green_is_ejected() {
    let (w, y, after, _) = red_base("cures-brought", &[("T04", "bad.txt")]);
    said_step(&w, &["rust-test"], &silent);
    assert_eq!(ejected(&w), after, "not {y}");
    assert_eq!(without(&w).last(), Some(&(after[0].clone(), 0)));
}

// Two changes that bring one red: no removal takes it away, so none is charged, and the red is one repair at `staging`'s tip.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_red_that_no_one_removal_takes_away_ejects_nothing_and_is_filed_as_the_hand_ins() {
    let then = [("T04", "bad.txt"), ("T02", "worse.txt")];
    let (w, y, after, d) = red_base("cures-untold", &then);
    said_step(&w, &["rust-test"], &silent);
    assert!(ejected(&w).is_empty(), "{:?}", ejected(&w));
    let asked: Vec<String> = without(&w).into_iter().map(|(c, _)| c).collect();
    assert!(asked.contains(&after[0]) && asked.contains(&after[1]) && asked.contains(&d));
    let filed = |l: &Value| l["repair"].is_string();
    let owed: Vec<Value> = of(&w, "owed").into_iter().filter(filed).collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    let said = owed[0]["line"].as_str().unwrap();
    for c in [&after[0], &after[1], &d] {
        assert!(said.contains(&c[..8]), "{said}");
    }
    // its output names no unit: the red checks stand for them
    assert!(said.contains("is red in rust-test"), "{said}");
    assert!(!asked.contains(&y) || said.contains(&y[..8]), "{said}");
}
