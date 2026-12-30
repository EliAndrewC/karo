// The rules of step 2a tried on chains that are lists of words: which prefixes a search runs, how, and whom it charges.

use super::*;
use crate::attribute;
use crate::place::Place;

type Has<'a> = &'a dyn Fn(&str) -> bool;
type Reds<'a> = &'a dyn Fn(Has) -> Option<String>;

// A chain, oldest first, each change the files it adds; its cure, by its index and the length of the prefix that holds its base; and what a
// tree of its files is red with. `stuck` is the change that does not come out.
struct Chain<'a> {
    changes: &'a [&'a str],
    cure: Option<(usize, usize)>,
    develop: &'a str,
    stuck: Option<usize>,
    red: Reds<'a>,
}

fn units(text: &str) -> Vec<String> {
    let place = Place::read(std::path::Path::new("/no/tree"), &[]);
    let reds = attribute::reds(&[], ("", ""), &place, text);
    reds.into_iter().map(|r| r.unit).collect()
}

impl Chain<'_> {
    // The output of the `run` of the prefix of length `k`, none where it is green.
    fn said(&self, k: usize, run: Run) -> Option<String> {
        let held = |i: usize| {
            let cured = run != Run::Alone && self.cure.is_some_and(|c| c.0 == i);
            (i < k || cured) && run != Run::Without(i)
        };
        let files: Vec<&str> = (0..self.changes.len())
            .filter(|i| held(*i))
            .flat_map(|i| self.changes[i].split(' '))
            .chain(self.develop.split(' '))
            .collect();
        (self.red)(&|f| files.contains(&f))
    }

    // The search's end over this chain, and each run it made, in order.
    fn searched(&self) -> (String, Vec<(usize, Run)>) {
        let n = self.changes.len();
        let whole = self.said(n, Run::Search).unwrap();
        let red = units(&whole);
        let cures: Vec<Cure> = self
            .cure
            .iter()
            .map(|(at, base)| Cure {
                at: *at,
                base: *base,
                commit: "cure".to_owned(),
            })
            .collect();
        let runs = std::cell::RefCell::new(Vec::new());
        let came = |k: usize, run: Run| -> Result<Ran, String> {
            runs.borrow_mut().push((k, run));
            Ok(match self.said(k, run) {
                None => Ran::Green,
                Some(now) if attribute::another((&whole, &red), &now, &|| units(&now)) => {
                    Ran::Another
                }
                Some(_) => Ran::Red,
            })
        };
        let said = |k: usize, run: Run| self.said(k, run).unwrap_or_default();
        let found = crate::bisect::first_red_from(0, n, &[], &mut |k| {
            let (ran, _) = judged(&cures, (k, &red), &mut |k, run| came(k, run), &said)?;
            Ok(ran != Ran::Red)
        })
        .unwrap();
        let base = rooted(&cures, found + 1);
        let end = charged(&cures, found, &mut |k, run| came(k, run), &mut || {
            let mut without = |i: usize| {
                if self.stuck == Some(i) {
                    return Ok(None);
                }
                let ran = came(base, Run::Without(i))?;
                Ok(Some((ran, said(base, Run::Without(i)))))
            };
            first_less(found..base, &said(base, Run::Search), &mut without, &units)
        });
        let end = match end.unwrap() {
            Found::Red(i, None) => format!("change {i}"),
            Found::Red(_, Some(cure)) => cure,
            Found::Untold(among) => format!("untold {among:?}"),
            Found::Stray(_) | Found::Develops(_) => unreachable!(),
        };
        (end, runs.into_inner())
    }
}

fn panicked(test: &str, dir: &str) -> String {
    format!("thread '{test}' panicked at gate/crates/{dir}/src/x.rs:1:5:\n")
}

// The reds of a tree: the cure's absent base, the red of `develop` the cure mends, and the red change's own.
fn reds(has: Has) -> (bool, bool, bool) {
    let cured = has("uses");
    let mends = has("broken") && !cured;
    (cured && !has("mod"), mends, has("bad"))
}

fn silent(has: Has) -> Option<String> {
    let (absent, mends, own) = reds(has);
    (absent || mends || own || has("worse")).then(String::new)
}

fn chain<'a>(changes: &'a [&'a str], cure: (usize, usize), red: Reds<'a>) -> Chain<'a> {
    Chain {
        changes,
        cure: Some(cure),
        develop: "",
        stuck: None,
        red,
    }
}

// Red with the cure for its absent base alone: the prefix is passed. The red change past it is charged, or the cure where the red is its own.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_prefix_red_with_the_cure_alone_is_passed_and_a_red_cure_charged_at_its_place() {
    let (end, runs) = chain(&["one", "two", "mod", "bad", "uses"], (4, 3), &silent).searched();
    assert_eq!(end, "change 3");
    assert_eq!(runs[..2], [(2, Run::Search), (2, Run::Alone)]);
    let (end, _) = chain(&["one", "two", "mod", "uses bad"], (3, 3), &silent).searched();
    assert_eq!(end, "cure");
}

// Red with the cure and without: the change's own, and the run without the cure is not made again at the charge.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_change_red_with_and_without_the_cure_is_charged() {
    let (end, runs) = chain(&["bad", "mod", "uses"], (2, 2), &silent).searched();
    assert_eq!(end, "change 0");
    let made = [
        (1, Run::Search),
        (1, Run::Alone),
        (2, Run::Search),
        (2, Run::Without(0)),
    ];
    assert_eq!(runs, made);
}

// Without the cure the prefix fails a case the snapshot fails too, for another reason; with it the crate does not build. The prefix that
// holds the cure's base is green, so it is passed.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_prefix_red_twice_is_passed_where_the_cure_s_base_is_green() {
    let named = |has: Has| {
        let (absent, mends, own) = reds(has);
        let said = if absent {
            String::new()
        } else {
            panicked("x::one", "checks")
        };
        (absent || mends || own).then_some(said)
    };
    let mut c = chain(&["one", "two", "mod", "bad", "uses"], (4, 3), &named);
    c.develop = "broken";
    let (end, runs) = c.searched();
    assert_eq!(end, "change 3");
    assert_eq!(runs[2], (3, Run::Search), "{runs:?}");
}

// The two runs of a prefix share no case, so it is passed though the cure's base is red; the red change fails the same cases both times.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_prefix_red_in_two_cases_that_differ_is_passed_though_the_cure_s_base_is_red() {
    let apart = |has: Has| {
        let (absent, mends, own) = reds(has);
        let one = (mends || own).then(|| panicked("x::one", "checks"));
        let two = (absent || own).then(|| panicked("x::two", "checks"));
        (one.is_some() || two.is_some()).then(|| one.into_iter().chain(two).collect())
    };
    let mut c = chain(&["one", "two", "bad", "mod", "uses"], (4, 4), &apart);
    c.develop = "broken";
    let (end, runs) = c.searched();
    // passed at once, its cure's base not run, and the search goes on
    let made = [(2, Run::Search), (2, Run::Alone), (3, Run::Search)];
    assert_eq!(end, "change 2");
    assert_eq!(runs[..3], made);
}

// Two changes, each red in a crate of its own: the removal of the one turns its crate green and leaves the other's red.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn of_two_changes_red_in_their_own_crates_the_first_whose_removal_is_less_red_is_charged() {
    let by_crate = |has: Has| {
        let (absent, mends, own) = reds(has);
        let named = [(own, "checks"), (has("worse"), "lane")];
        let said: String = named
            .iter()
            .filter(|(red, _)| *red && !absent && !mends)
            .map(|(_, dir)| panicked(dir, dir))
            .collect();
        (absent || mends || !said.is_empty()).then_some(said)
    };
    let mut c = chain(&["two", "bad", "worse", "mod", "uses"], (4, 4), &by_crate);
    c.develop = "broken";
    let (end, runs) = c.searched();
    assert_eq!(end, "change 1");
    assert_eq!(runs.last(), Some(&(4, Run::Without(1))));
}

// No one removal takes the red away, or the red change does not come out: none is charged, and the one that does not come out is not run.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_red_that_no_removal_takes_away_is_charged_to_none() {
    let asked = |runs: &[(usize, Run)]| -> Vec<usize> {
        let of = |r: &(usize, Run)| match r.1 {
            Run::Without(i) => Some(i),
            _ => None,
        };
        runs.iter().filter_map(of).collect()
    };
    let (end, runs) = chain(&["bad", "worse", "mod", "uses"], (3, 3), &silent).searched();
    assert_eq!(end, "untold 0..3");
    assert_eq!(asked(&runs), [0, 1, 2]);
    let mut c = chain(&["bad", "two", "mod", "uses"], (3, 3), &silent);
    c.stuck = Some(0);
    let (end, runs) = c.searched();
    assert_eq!(end, "untold 0..3");
    assert_eq!(asked(&runs), [1, 2]);
}

// A prefix red with no test named may hide the snapshot's red, so the search ends on it; one that names another test is passed.
// Asserts RED_CHARGED_TO_ITS_CAUSE.cured_red_passed_over.
#[test]
fn a_prefix_red_in_no_named_test_is_read_as_the_snapshot_s_red() {
    let changes = ["notes", "b", "stall", "d", "mend", "regex"];
    let end = |quiet: bool| {
        let red = |has: Has| {
            let of = [
                (has("notes") && !has("mend"), "carry"),
                (has("stall"), "watch"),
                (has("regex"), "checks"),
            ];
            let failed: Vec<&str> = of.iter().filter(|r| r.0).map(|r| r.1).collect();
            let named = !quiet || has("mend");
            let said = failed.iter().filter(|_| named).map(|t| panicked(t, t));
            (!failed.is_empty()).then(|| said.collect())
        };
        let mut c = chain(&changes, (0, 0), &red);
        c.cure = None;
        c.searched().0
    };
    assert_eq!(end(true), "change 0");
    assert_eq!(end(false), "change 2");
}

// A suite is red before the change it is charged to where it is red there with the cures and, one of them lacking its base, without them
// too, in a case both share; a fix that ends either run leaves the charge standing.
// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_suite_stands_before_its_change_only_where_no_cure_is_its_reason() {
    let suite = |case: &str| {
        format!("HOOK TESTS FAILED: sync-with-main.sh (whole log kept: /x)\n  FAIL  {case}\n")
    };
    let unit = units(&suite("one"));
    assert_eq!(unit.len(), 1);
    let stands = |rootless: bool, with: Option<String>, bare: Option<String>| {
        let mut runs = Vec::new();
        let own = before(&unit, rootless, &mut |run| {
            runs.push(run);
            let said = if run == Run::Before { &with } else { &bare };
            Ok::<_, String>(said.clone())
        });
        (own.unwrap() == unit, runs.len())
    };
    let one = || Some(suite("one"));
    let green = || Some(String::new());
    assert_eq!(stands(false, one(), None), (true, 1));
    assert_eq!(stands(false, green(), None), (false, 1));
    assert_eq!(stands(true, one(), one()), (true, 2));
    assert_eq!(stands(true, one(), green()), (false, 2));
    assert_eq!(stands(true, one(), Some(suite("two"))), (false, 2));
    assert_eq!(stands(true, one(), None), (false, 2));
    assert_eq!(stands(true, None, one()), (false, 1));
}

// Whether a run with one change left out shows less red than the whole one: only where each red unit names a case, since a unit with
// none may hide the case that is missing.
const UNIT: &str = "rust/gate/crates/checks test";

// Asserts RED_CHARGED_TO_ITS_CAUSE.absence_not_charged.
#[test]
fn a_run_shows_less_red_only_where_it_names_some_of_the_whole_s_cases_and_hides_none() {
    let said = |tests: &[&str]| {
        let lines = tests
            .iter()
            .map(|t| format!("thread '{t}' panicked at gate/crates/checks/src/x.rs:1:5:\n"));
        cases(&lines.collect::<String>())
    };
    let units = |of: &[&str]| -> Vec<String> { of.iter().map(|u| (*u).to_owned()).collect() };
    let whole = said(&["x::one", "x::two"]);
    let one = said(&["x::one"]);
    assert!(fewer(&whole, &one, &units(&[UNIT])));
    assert!(!fewer(&whole, &whole, &units(&[UNIT])), "none is missing");
    let new = said(&["x::new"]);
    assert!(!fewer(&whole, &new, &units(&[UNIT])), "another red");
    assert!(!fewer(&whole, &[], &[]), "no case named");
    let hidden = units(&[UNIT, "rust/gate/crates/lane test"]);
    assert!(!fewer(&whole, &one, &hidden), "a crate that does not build");
}
