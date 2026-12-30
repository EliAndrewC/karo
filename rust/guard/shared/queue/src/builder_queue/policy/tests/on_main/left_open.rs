// Tasks left open with their rest filed, and boxes ticked in the archive.

use super::*;

// A task whose last hand-in, on a branch, leaves it open with its rest filed as a task still open (`Leaves open: T250 -> T254`)
// waits on that task: a brief of it would build the rest's work again. Its rest ticked, it is owed its tick or
// promotion. A hand-in on no branch yet (not on staging) holds nothing.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_12_09_case_a_task_left_open_with_its_rest_filed_waits_on_that_rest() {
    let (_dir, clone) = world("left-open", &format!("461 all{WORDS}\n462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/462-efficiency-backlog"), "- [ ] T250 [bugfix] its LANDING= half built\n- [ ] T254 [bugfix] its hand-in half\n- [ ] T122 [bugfix] readers\n- [x] T246 [bugfix] the rest, built\n- [ ] T260 [bugfix] its ARISEN form\n- [ ] T262 [bugfix] its rest\n- [ ] T270 [bugfix] on no branch\n- [ ] T271 [bugfix] its rest\n- [ ] T272 [bugfix] its rest filed in 461\n");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let left = commit(
        &clone,
        "462 T250: LANDING=\n\nCompletes: T250\nLeaves open: T250 -> T254\n",
    );
    let rest_done = commit(&clone, "462 T122: readers\n\nLeaves open: T122 -> T246\n");
    // a rest filed in 461, a feature no hand-in of the log names, is read from 461's own boxes
    let across = commit(&clone, "462 T272: part\n\nLeaves open: T272 -> 461:T82\n");
    let queued = commit(
        &clone,
        "462 T260: part\n\nLeaves open: T260 (ARISEN) -> T262\n",
    );
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let nowhere = commit(&clone, "462 T270: part\n\nLeaves open: T270 -> T271\n");
    git(&clone, &["update-ref", "refs/heads/staging", &queued]);
    put(
        &clone.join(".git/builder-pool.log"),
        &[
            done("462 T250", &left),
            done("462 T122", &rest_done),
            done("462 T272", &across),
            done("462 T260", &queued),
            done("462 T270", &nowhere),
        ]
        .concat(),
    );
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    // T122, its rest T246 ticked, is done - owed its promotion (its hand-in on staging alone), not offered
    for gone in ["462 T250", "462 T260", "462 T272", "462 T122"] {
        assert!(
            !offered.contains(&gone.to_owned()),
            "{gone} offered: {offered:?}"
        );
    }
    let owed: Vec<String> = r
        .owed
        .iter()
        .map(|o| format!("{} {}", o.name(), o.promotion()))
        .collect();
    assert_eq!(owed, ["462 T122 true"]);
    for kept in ["462 T254", "462 T262", "462 T270", "462 T271"] {
        assert!(offered.contains(&kept.to_owned()), "{kept}: {offered:?}");
    }
    let why = |n: &str| r.passed.iter().find(|p| p.name == n).map(|p| p.why.clone());
    assert_eq!(
        why("462 T250").as_deref(),
        Some(
            format!(
                "its hand-in {} says Leaves open: T250 -> T254, so it waits on T254",
                &left[..10]
            )
            .as_str()
        )
    );
    assert!(why("462 T260").is_some_and(|w| w.contains("waits on T262")));
    assert!(why("462 T272").is_some_and(|w| w.contains("waits on 461:T82")));
}

// A `Leaves open:` line's ids keep their own feature, a bare one the hand-in's. A rest filed in another feature (`-> 461:T254`) is
// that feature's task: 462 T250, its rest 461's T254 closed, waits on nothing, though 462 has an unrelated T254 open; 462 T260
// waits on 461 T262, open in 461 alone. A spanning hand-in's bare `T281` is 462's, so 464 T281 waits on nothing.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_rest_filed_in_another_feature_is_looked_up_in_that_feature() {
    use super::super::super::on_main::{left, At};
    use karo_lane::lane_log::HandIn;
    let v = |t: &[&str]| t.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let hand_in = |tasks: &[&str], commit: &str| HandIn {
        feature: "462".to_owned(),
        tasks: v(tasks),
        commit: commit.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let hand_ins = [
        hand_in(&["T250"], "c250"),
        hand_in(&["T260"], "c260"),
        hand_in(&["T281", "464:T281"], "c281"),
        hand_in(&["T290"], "c290"),
    ];
    let open: BTreeMap<String, Vec<String>> = [
        ("462", v(&["T250", "T254", "T260", "T281", "T282", "T290"])),
        ("461", v(&["T262", "T291"])),
        ("464", v(&["T281", "T282"])),
    ]
    .into_iter()
    .map(|(k, ids)| (k.to_owned(), ids))
    .collect();
    let messages: BTreeMap<String, String> = [
        ("c250", "Leaves open: T250 -> 461:T254"),
        ("c260", "Leaves open: T260 -> 461:T262"),
        ("c281", "Leaves open: T281 -> T282"),
        ("c290", "Leaves open: 462:T290 -> 461:T291, T254"),
    ]
    .into_iter()
    .map(|(c, m)| (c.to_owned(), m.to_owned()))
    .collect();
    let at: BTreeMap<String, At> = ["c250", "c260", "c281", "c290"]
        .into_iter()
        .map(|c| (c.to_owned(), At::Staging))
        .collect();
    let got: Vec<(String, Vec<String>)> = left(&hand_ins, &open, &messages, &at)
        .into_iter()
        .map(|l| (l.name(), l.rest))
        .collect();
    assert_eq!(
        got,
        [
            ("462 T260".to_owned(), v(&["461:T262"])),
            ("462 T281".to_owned(), v(&["T282"])),
            ("462 T290".to_owned(), v(&["461:T291", "T254"])),
        ]
    );
}

// A task its placed hand-in leaves open is owed its tick once every rest it names is closed (ticked or withdrawn), as one its
// message completes: the lane's owed tick then makes it, where the box would otherwise stay open for good. Its neighbors: a rest
// still open waits, a rest itself left open in turn holds its task until it ticks (one step later), a hand-in on no branch holds
// nothing, a second `Leaves open:` line naming no rest keeps it open, and a hand-in on staging alone is owed its promotion.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn the_2026_12_09_case_a_task_left_open_is_owed_its_tick_once_its_rest_is_closed() {
    use super::super::super::on_main::{owed, At};
    let v = |t: &[&str]| t.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let cases: [(&str, &str, Option<At>); 11] = [
        (
            "T01",
            "477 T01: not measurable\n\nLeaves open: T01 -> T270\n",
            Some(At::Main),
        ),
        ("T02", "Leaves open: T02 -> T03", Some(At::Main)),
        ("T04", "Leaves open: T04 -> T05", Some(At::Main)),
        ("T05", "Leaves open: T05 -> T06", Some(At::Main)),
        ("T07", "Leaves open: T07 -> T08", Some(At::Main)),
        (
            "T08",
            "Completes: T30\nLeaves open: T08 -> T09",
            Some(At::Develop),
        ),
        ("T10", "Leaves open: T10 -> T11", None),
        ("T12", "Leaves open: T12 -> 461:T13", Some(At::Staging)),
        (
            "T14",
            "Leaves open: T14 -> T15\nLeaves open: T14 (its rerun)",
            Some(At::Main),
        ),
        ("T17", "Leaves open: T17 -> T18, T19", Some(At::Main)),
        ("T21", "Leaves open: T21 -> T22, T23", Some(At::Main)),
    ];
    let hand_ins: Vec<karo_lane::lane_log::HandIn> = cases
        .iter()
        .map(|(t, _, _)| karo_lane::lane_log::HandIn {
            feature: "477".into(),
            tasks: v(&[t]),
            commit: format!("c{t}"),
            at: String::new(),
            repair_of: None,
            build_half: false,
        })
        .collect();
    let messages: BTreeMap<String, String> = cases
        .iter()
        .map(|(t, m, _)| (format!("c{t}"), (*m).to_owned()))
        .collect();
    let at: BTreeMap<String, At> = cases
        .iter()
        .filter_map(|(t, _, a)| Some((format!("c{t}"), (*a)?)))
        .collect();
    let open: BTreeMap<String, Vec<String>> = [
        (
            "477".to_owned(),
            v(&[
                "T01", "T02", "T03", "T04", "T05", "T06", "T07", "T08", "T10", "T12", "T14", "T17",
                "T19", "T21",
            ]),
        ),
        ("461".to_owned(), v(&["T20"])),
    ]
    .into();
    let none = BTreeMap::new();
    let said: Vec<String> = owed(&hand_ins, &open, &messages, &at, &none, &none)
        .iter()
        .map(|o| format!("{} {:?}: {}", o.name(), o.at, o.why()))
        .collect();
    assert_eq!(
        said,
        [
            "477 T01 Main: its done line's cT01 is on origin/main, and its rest T270 is closed (Leaves open: T01 -> T270)",
            "477 T08 Develop: its done line's cT08 is on develop, and its rest T09 is closed (Leaves open: T08 -> T09)",
            "477 T12 Staging: its done line's cT12 is on staging, not yet on develop, and its rest 461:T13 is closed (Leaves open: T12 -> 461:T13)",
            "477 T21 Main: its done line's cT21 is on origin/main, and its rests T22, T23 are closed (Leaves open: T21 -> T22, T23)",
        ]
    );
}

// A box open in tasks.md whose id tasks-done.md holds ticked - a merge can put one back beside its archived tick - is settled: no
// tick is owed it, though its hand-in is on main.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn an_open_box_whose_id_is_archived_ticked_is_owed_no_tick() {
    let (_dir, clone) = world("owed-archived", &format!("462 all{WORDS}\n"));
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        "- [ ] T594 [bugfix] built, on main, archived\n- [ ] T595 [bugfix] built, on main\n",
    );
    put(
        &clone.join("specs/open/features/462-efficiency-backlog/tasks-done.md"),
        "# archived\n\n- [x] T594 [bugfix] built, on main, archived\n      verify: DONE. ticked\n",
    );
    let x = commit(&clone, "462 T594: built");
    let y = commit(&clone, "462 T595: built");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(
        &clone.join(".git/builder-pool.log"),
        &[done("462 T594", &x), done("462 T595", &y)].concat(),
    );
    let owed: Vec<String> = ranked(&clone, "")
        .owed
        .iter()
        .map(crate::builder_queue::policy::on_main::Owed::name)
        .collect();
    assert_eq!(owed, ["462 T595"]);
}
