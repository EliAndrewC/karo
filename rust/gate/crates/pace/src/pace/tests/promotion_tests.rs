// Promotion's figures: judged by the changes it carried, its inputs gone and its figures without an answer.

use super::*;

// Catches a longer promotion that carried more changes called worse than a short one that carried few, a filing or a change taken out again
// counted as carried, and what is past its limit named without its crates or the changes that waited.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_is_judged_by_the_changes_it_carried_and_not_by_its_length() {
    let w = World::new("pace-promotion");
    let text = unit("karo_text", "a", "opt 0", 100.0, "dep karo_os");
    // the look before: one change, four minutes
    git(&w.place.tree, &["checkout", "-q", "-b", "staging"]).unwrap();
    let base = w.tip();
    let first = w.lands("rust/guard/src/a.rs", "S1: guard", "2026-12-26T06:00:00Z");
    w.finished("standalone", "S1", "2026-12-26T05:59:00Z", 9);
    w.moves("2026-12-26T07:10:00Z", &base, &first);
    // a crate the shared cache served went no minutes
    let mut had = unit("karo_had", "a", "opt 0", 50.0, "none");
    had["served"] = json!(true);
    w.promotes(1, 4, &json!([text, had]));
    let look = w.look(T0);
    let p = &look["promotion"];
    assert_eq!((&p[COMPILE], &p[PASSED]), (&json!(4.0), &json!(70.0)));
    assert_eq!(
        (&p["changes"], &p["tasks_an_hour"]),
        (&json!(1), &json!(0.25))
    );
    assert_eq!(look["past"], json!({COMPILE: 0, PASSED: 0}));
    let page = w.page(T0);
    for has in [
        "1 changes reached develop in 1 moves, 1 with Rust in them, 0.2 finished tasks an hour",
        "4 min of compiling in 1 builds.",
        "- karo_text: 100 s in 1 builds; cargo's reasons: dep karo_os 1",
        "- 70 min: ",
        " S1: guard",
        "A change: 4.0 now; the looks before, the oldest first: none yet",
    ] {
        assert!(page.contains(has), "{has}\n{page}");
    }
    assert!(!page.contains("karo_had"), "{page}");
    assert!(line(&look).contains("compile-min-a-change 4.0 (past its limit)"));
    // this one compiled half as long again, for five changes; a filing, a document, and a change taken out with its revert went with them
    let at = "2026-12-26T09:00:00Z";
    for n in 2..=6 {
        w.lands(
            &format!("rust/guard/src/{n}.rs"),
            &format!("S{n}: more"),
            at,
        );
    }
    w.lands("specs/open/S9.md", "S9 filed", at);
    w.lands("docs/a.md", "S7: a page", at);
    let bad = w.lands("rust/guard/src/bad.rs", "S8: red", at);
    let back = w.lands("rust/guard/src/bad.rs", "the revert of S8", at);
    w.lane(at, "eject", &json!({"change": bad, "revert": back}));
    w.lane(at, "revert", &json!({"reverted": bad, "to": back}));
    w.lane(at, "run", &json!({"moved": false}));
    w.moves("2026-12-26T09:10:00Z", &first, &back);
    attempt(&w, "check-1", at, &[tested("guard", 1.0)]);
    let units = json!({"units": [text], "make": "check-tier", "t0": "2026-12-26T09:01:00.000Z", "t1": "2026-12-26T09:07:00.000Z"});
    w.line(("", "check"), "build", 0, &units);
    // two still wait, one landed after the look
    w.lands(
        "rust/guard/src/late.rs",
        "S10: late",
        "2026-12-26T11:30:00Z",
    );
    w.lands(
        "rust/guard/src/later.rs",
        "S11: later",
        "2026-12-26T12:30:00Z",
    );
    let look = w.look("2026-12-26T12:00:00Z");
    let p = &look["promotion"];
    assert_eq!((&p["changes"], &p["code"]), (&json!(6), &json!(5)));
    assert_eq!((&p[COMPILE], &p[PASSED]), (&json!(1.2), &json!(10.0)));
    assert_eq!(
        (&p["waiting"], &p["waiting_longest"]),
        (&json!(1), &json!(30.0))
    );
    assert_eq!((&look["past"], &look["lacks"]), (&json!({}), &json!([])));
    // a later page sets the finished tasks an hour of the looks before beside its own
    let last = w.tip();
    w.moves("2026-12-26T14:00:00Z", &back, &last);
    w.look("2026-12-26T16:00:00Z");
    let page = w.page("2026-12-26T16:00:00Z");
    let was = "the oldest first: 0.2, 0.0. 0 changes wait";
    assert!(page.contains(was), "{page}");
}

// Catches promotion's log gone, its moves renamed or its builds no longer told apart taken for hours in which nothing was promoted, and one
// move that git has lost ending every look after it.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_s_inputs_gone_are_said_and_a_lost_move_stops_no_look() {
    let w = World::new("pace-promotion-lacks");
    let lacks = |utc: &str| w.look(utc)["lacks"].to_string();
    assert_eq!(lacks("2026-12-26T04:00:00Z"), "[]");
    w.promotes(1, 1, &json!([]));
    assert!(lacks(T0).contains("promotion's moves"));
    w.moves("2026-12-26T09:00:00Z", "0000000", "1111111");
    let base = w.tip();
    let to = w.lands("rust/guard/src/a.rs", "S1: guard", "2026-12-26T08:50:00Z");
    w.moves("2026-12-26T09:10:00Z", &base, &to);
    let look = w.look("2026-12-26T12:00:00Z");
    assert_eq!(look["promotion"]["changes"], 1);
    assert!(look["lacks"].to_string().contains("promotion's moves"));
    let next = w.lands("rust/guard/src/b.rs", "S2: guard", "2026-12-26T12:50:00Z");
    w.moves("2026-12-26T13:00:00Z", &to, &next);
    assert!(lacks("2026-12-26T16:00:00Z").contains("promotion's builds"));
    std::fs::remove_file(w.place.common.join("karo-lane/lane.jsonl")).unwrap();
    let gone = w.look("2026-12-26T20:00:00Z");
    assert!(gone["promotion"].is_null() && gone["lacks"].to_string().contains("moves"));
}

// Catches a figure of the whole look filed as past its limit in no task.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_s_figure_without_an_answer_is_filed_in_words_that_hold() {
    let w = World::new("pace-promotion-filed");
    let look = json!({"utc": T0, "past": {PASSED: 0, MOVED: 2}});
    let mut before = look.clone();
    before["utc"] = json!("2026-12-26T04:00:00Z");
    for row in [before, look] {
        keep(&w.place.common, &row).unwrap();
        w.cli(&["answered", row["utc"].as_str().unwrap(), ""]);
    }
    let notes = watch_filing::waiting(&w.place.common);
    let has = |s: &str| notes.iter().any(|f| f.note.starts_with(s));
    assert!(has("wait-to-develop-no-problem-min past its limit at"));
    assert!(has("moved-s past its limit in 2 tasks at"));
}

// Catches a speed task that names a figure of promotion's judged by nothing for a week, and a look of one dear change weighed like one of fifty.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn promotion_s_figures_are_weighed_by_their_changes_and_named_a_change() {
    let look = json!({"tasks": [], "totals": {}, "promotion": {COMPILE: 2.0, "code": 3, PASSED: 10.0, "without_problem": 5}});
    let of = |figure| super::super::mends::of(&look, figure);
    assert_eq!(
        (of(COMPILE), of(PASSED)),
        (Some((6.0, 3.0)), Some((50.0, 5.0)))
    );
    assert_eq!(
        super::super::mends::of(&json!({"promotion": {"code": 0}}), COMPILE),
        None
    );
    let row = json!({"mends": {"S1": {"figure": PASSED, "before": 20.0, "after": 19.0}}});
    assert!(super::super::mends::said(&row, "S1").contains("20.0 a change up to its landing"));
}

// Catches records laid onto `develop` past promotion counted as waiting till the next move, or as its work, by a commit beside the line or by a
// `laid` line; their landing ending a stop of `develop`; the merge that brings them back counted as a change; and a change that the lane blamed
// and could not revert left out of both figures, though it waits on `staging`.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn paperwork_laid_past_promotion_neither_waits_nor_ends_a_stop() {
    use super::waited_tests::{at, change, merged, world};
    let (w, base) = world("pace-laid");
    // the world's own first move names no commit that it began at
    w.moves(&at("08:10"), &base, &base);
    let blamed = change(&w, 1, "10:00");
    let why = json!({"change": blamed, "why": "revert", "on_top": true});
    w.lane(&at("10:10"), "eject", &why);
    let file = "docs/process/looks.jsonl";
    let record = w.lands(file, "process-looks: taken", &at("10:05"));
    git(&w.place.tree, &["checkout", "-q", "-b", "side", &base]).unwrap();
    let laid = format!(
        "file-staged: staging's {} laid onto develop {}, records alone",
        &record[..10],
        &base[..10]
    );
    w.lands(file, &laid, &at("10:06"));
    let other = w.lands("docs/process/side.jsonl", "develop's own", &at("10:07"));
    git(&w.place.tree, &["checkout", "-q", "staging"]).unwrap();
    // the same text on both sides, so that the merge has no conflict
    git(&w.place.tree, &["checkout", "-q", "side", "--", file]).unwrap();
    w.lands(
        "docs/process/none.jsonl",
        "process-looks: two",
        &at("10:08"),
    );
    merged(
        &w,
        "side",
        "file-staged: develop's side taken into staging",
        "10:21",
    );
    let tip = w.tip();
    w.moves(&at("11:40"), &other, &tip);
    let late = w.lands("docs/process/b.jsonl", "process-looks: b", &at("12:00"));
    let line = json!({"from": tip, "to": late, "snapshot": late});
    w.lane(&at("12:10"), "laid", &line);
    let look = w.look(&at("13:00"));
    let p = &look["promotion"];
    // S1 waited 100 minutes, and the record of 10:08, which was not laid, 92
    assert_eq!((&p["changes"], &p["laid"]), (&json!(2), &json!(2)), "{p}");
    assert_eq!((&p[PASSED], &p["waiting"]), (&json!(96.0), &json!(0)));
    let stop = &p["stood"]["stretches"];
    assert_eq!(stop.as_array().unwrap().len(), 1, "{stop}");
    assert_eq!(
        (&stop[0]["min"], &stop[0]["waiting"]),
        (&json!(100.0), &json!(2))
    );
    assert!(w
        .page(&at("13:00"))
        .contains("an hour; beside them 2 of paperwork, laid there past promotion"));
    // read as it was before the line of 12:10
    let then = w.look(&at("12:05"));
    assert_eq!(then["promotion"]["waiting"], 1);
}

// Catches one limit held against changes that waited through a red promotion and those that did not, which no figure of either kind is: a kind with
// no change given a figure; a promotion that only a repair was made for taken for one without a problem; one that never reached `develop` lasting for
// good; one long wait speaking for its kind, as a mean lets it; and the looks before the two limits no longer told.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_wait_through_a_promotion_with_a_problem_has_a_figure_of_its_own() {
    use super::waited_tests::{at, change, world};
    let (w, base) = world("pace-two-waits");
    let old = json!({"utc": at("07:00"), "promotion": {BOTH: 34.5, "changes": 2}});
    keep(&w.place.common, &old).unwrap();
    let snapshot = |id: &str, when: &str| {
        let line = json!({"id": id, "changes": []});
        w.lane(&at(when), "snapshot", &line);
    };
    let run = |id: &str, when: &str, code: i64| {
        let line = json!({"id": id, "code": code, "checks": []});
        w.lane(&at(when), "run", &line);
    };
    let moved = |id: &str, when: &str, from: &str, to: &str| {
        let line = json!({"id": id, "from": from, "snapshot": to});
        w.lane(&at(when), "moved", &line);
    };
    // without a problem: 4, 5 and 60 minutes
    change(&w, 1, "09:00");
    change(&w, 2, "09:55");
    let three = change(&w, 3, "09:56");
    snapshot("check-1", "09:57");
    run("check-1", "09:59", 0);
    moved("check-1", "10:00", &base, &three);
    let look = w.look(&at("10:05"));
    let p = &look["promotion"];
    assert_eq!((&p[PASSED], &p[BOTH]), (&json!(5.0), &json!(23.0)), "{p}");
    assert_eq!((&p[PROBLEM], &p["with_problem"]), (&Value::Null, &json!(0)));
    assert_eq!(look["past"], json!({}));
    // a red promotion given up as the next began, which carried its change and one landed since; a change after it waits through no problem
    let four = change(&w, 4, "10:10");
    snapshot("check-2", "10:11");
    run("check-2", "10:20", 2);
    let five = change(&w, 5, "10:30");
    snapshot("check-3", "10:50");
    let six = change(&w, 6, "10:51");
    moved("check-3", "10:52", &three, &five);
    snapshot("check-4", "10:53");
    moved("check-4", "10:55", &five, &six);
    // none of its checks was red, yet a repair was made for it
    let seven = change(&w, 7, "11:00");
    snapshot("check-5", "11:01");
    let sent = json!({"id": "check-5", "move": "dispatch", "repair": "r1", "builder": "b1"});
    w.lane(&at("11:02"), "move", &sent);
    moved("check-5", "11:50", &six, &seven);
    let look = w.look(&at("12:00"));
    let p = &look["promotion"];
    assert_eq!(
        (&p[PASSED], &p["without_problem"]),
        (&json!(4.0), &json!(1)),
        "{p}"
    );
    assert_eq!((&p[PROBLEM], &p["with_problem"]), (&json!(42.0), &json!(3)));
    assert_eq!(look["past"], json!({PROBLEM: 0}));
    let named = p["longest_of"][PROBLEM].to_string();
    assert!(
        named.contains(&four[..10]) && !named.contains(&six[..10]),
        "{named}"
    );
    assert_eq!(p["longest"].as_array().unwrap().len(), 4);
    let page = w.page(&at("12:00"));
    for has in [
        "1 waited through no promotion with a problem, 3 through one",
        "- 50 min: ",
        "The middle change of its kind: 42.0 now; the looks before, the oldest first: none yet",
        "The mean wait of both kinds, held to no limit: 29.5 now; the looks before, the oldest first: 34.5, 23.0",
    ] {
        assert!(page.contains(has), "{has}\n{page}");
    }
}

// Catches the tasks filed to lower the one wait, 23 of them closed and not yet judged on 2027-01-02, all named to the look's reader as of a figure
// that is no more.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_filed_on_the_one_wait_is_judged_by_it_still() {
    let w = World::new("pace-old-wait");
    let task = "---\nid: S20\nfigure: wait-to-develop-min\n---\n";
    w.file("specs/closed/standalone-tasks/S20.md", task);
    w.commit("S20 closed");
    let look = |mean: f64| json!({"utc": T0, "promotion": {BOTH: mean, "changes": 2}});
    let mut shut = look(40.0);
    shut["closed"] = json!({"S20": BOTH});
    let mut before = vec![look(40.0), shut];
    before.extend((0..5).map(|_| look(10.0)));
    let mut row = look(10.0);
    super::super::mends::judge(&w.place.common, &mut row, &[], &before).unwrap();
    assert_eq!(row["judged"], json!({"S20": true}));
    assert!(row["mends"].is_null(), "{row}");
}
