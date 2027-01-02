// A closed speed task judged a day after, and a figure of a look left without an answer.

use super::*;

// A world whose tasks S20 to S27 are closed or withdrawn, and the looks of three hours a day after another, each with a task of `turns` turns.
fn closed_tasks(w: &World) {
    let closed = "specs/closed/standalone-tasks";
    let own = |id: &str, more: &str| format!("---\nid: {id}\n{more}\n---\n\ntext\n");
    for (id, more) in [
        (
            "S20",
            "figure: turns\nverify: DONE. its second half Withdrawn by T2",
        ),
        ("S21", "figure: turns-an-hour"),
        ("S22", "figure: 'none: no figure counts it'"),
        (
            "S23",
            "figure: turns\nverify: DONE. Withdrawn 2026-12-20: not needed",
        ),
        ("S27", "figure: turns\nwithdrawn: 2026-12-31: a duplicate"),
        ("S24", "figure: wait-s"),
        ("S26", "figure: gone-s"),
    ] {
        w.file(&format!("{closed}/{id}.md"), &own(id, more));
    }
    let long = format!("{}figure: turns\n", "a line\n".repeat(50));
    w.file(&format!("{closed}/S25.md"), &own("S25", &long));
    w.file("specs/closed/features/1-a/spec.md", "figure: turns\n");
    // a feature's own, closed while the feature is open, and one still open
    let feature = "specs/open/features/529-x/tasks";
    w.file(
        &format!("{feature}/closed/F529.T02.md"),
        &own("F529.T02", "figure: turns"),
    );
    w.file(
        &format!("{feature}/F529.T03.md"),
        &own("F529.T03", "figure: turns"),
    );
    w.commit("closed");
}

// Catches a speed task that lowered nothing passed over where its figure is within its limit, one that did lower it named, one judged before its looks
// are up or a second time, and one withdrawn in either form of its header, open or with no figure judged at all.
// One finished whose note says the word is judged.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_closed_speed_task_is_judged_once_a_day_after() {
    let w = World::new("pace-mends");
    let mut hour = 0;
    let mut look = |turns: Option<u32>, rate: &str| {
        w.says(&format!("NUMBER {rate} WORK 3"));
        let at = |h: u32| format!("2026-12-{:02}T{:02}:00:00Z", 1 + h / 24, h % 24);
        if let Some(turns) = turns {
            w.finished(
                "standalone",
                &format!("S{}", 100 + hour),
                &at(hour + 1),
                turns,
            );
        }
        hour += 4;
        w.look(&at(hour))
    };
    // with nothing closed there is nothing to judge
    assert!(look(Some(20), "1.0")["closed"].is_null());
    closed_tasks(&w);
    let first = look(Some(20), "1.0");
    let seen = json!({"S20": "turns", "S21": "turns-an-hour", "S24": "wait-s", "S26": "gone-s", "F529.T02": "turns"});
    assert_eq!(first["closed"], seen);
    // one whose figure there is no more is named at once, and a reader started on a look with nothing past a limit
    assert_eq!(first["past"], json!({"S26": 0}));
    let page = w.page(first["utc"].as_str().unwrap());
    assert!(page.contains("## S26\n\nS26 was to lower gone-s and is closed, and no look can say"));
    // the turns of a task stay, those an hour fall, and a look that finished nothing judges none by a task's figure
    for _ in 0..5 {
        let row = look(Some(20), "0.5");
        assert!(row["closed"].is_null() && row["past"] == json!({}));
    }
    // the hour's has its six looks with that one, and fell, which is no news
    let quiet = look(None, "0.5");
    assert!(quiet["mends"].is_null() && quiet["judged"] == json!({"S21": true}));
    let named = look(Some(19), "0.5");
    let mend = |is: f64| json!({"figure": "turns", "before": 20.0, "after": is});
    let is = 119.0 / 6.0;
    assert_eq!(
        named["mends"],
        json!({"S20": mend(is), "F529.T02": mend(is)})
    );
    assert_eq!(named["past"], json!({"S20": 0, "F529.T02": 0}));
    let page = w.page(named["utc"].as_str().unwrap());
    let part = "## S20\n\nS20 was to lower turns and is closed, and the figure has not fallen: 20.0 a task up to its landing, 19.8 over the 6 looks after.";
    let both = page.contains(part) && page.contains("## F529.T02");
    assert!(both, "{page}");
    assert!(line(&named).contains("  S20 was to lower turns"));
    assert!(look(Some(20), "0.5")["mends"].is_null());
    // nothing ever waited, so one that was to lower the wait is named after a week and not before
    let mut later = (0..).map(|_| look(None, "0.5")).take(40);
    let named = later.find(|r| !r["mends"].is_null()).unwrap();
    assert_eq!(named["mends"]["S24"]["after"], Value::Null);
}

// Catches a speed task that did lower its figure named as one that did not, since the look it landed in, whose tasks had it in place, was counted
// among those before it: S2220's was, with 85 tasks at 35.9 turns against 54.3 (S2475).
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn the_look_a_speed_task_landed_in_is_held_to_neither_side() {
    let w = World::new("pace-mends-landing");
    w.says("NUMBER 1.0 WORK 3");
    let look = |n: u32, turns: u32| {
        let at = |h: u32| format!("2026-12-{:02}T{:02}:00:00Z", 1 + h / 24, h % 24);
        w.finished(
            "standalone",
            &format!("S{}", 100 + n),
            &at(n * 4 + 1),
            turns,
        );
        w.look(&at(n * 4 + 4))
    };
    look(0, 20);
    closed_tasks(&w);
    assert_eq!(look(1, 2)["closed"]["S20"], "turns");
    for n in 2..7 {
        assert!(look(n, 15)["judged"]["S20"].is_null());
    }
    let row = look(7, 15);
    assert_eq!(row["judged"]["S20"], true, "{row}");
    assert!(row["mends"]["S20"].is_null());
}

// Catches a task judged by the hour shown as one judged by the task, and one whose figure no look before it had taken for a mend that worked.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_figure_that_no_look_had_before_is_named_and_an_hour_s_is_said_so() {
    let row =
        |is: Value| json!({"mends": {"S1": {"figure": turns::NAME, "before": is, "after": 2.0}}});
    let said = |v: Value| super::super::mends::said(&row(v), "S1");
    assert!(said(json!(3.0)).contains("3.0 an hour up to its landing"));
    assert!(said(Value::Null).contains("none an hour up to its landing"));
    assert_eq!(super::super::mends::said(&row(Value::Null), "S2"), "");
}

// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_task_with_no_answer_is_filed_and_one_answered_is_kept() {
    let w = World::new("pace-mends-answers");
    let mend = json!({"figure": "turns", "before": 20.0, "after": 21.0});
    let row = json!({"utc": T0, "past": {"S20": 0, "F529.T02": 0}, "mends": {"S20": mend, "F529.T02": mend}});
    keep(&w.place.common, &row).unwrap();
    let log = w.t.path().join("reader.log");
    std::fs::write(&log, "F529.T02: TASK S30 filed anew\n").unwrap();
    let (said, code) = w.cli(&["answered", T0, log.to_str().unwrap()]);
    let kept = said.contains("F529.T02: TASK S30 filed anew");
    assert!(code == 0 && kept, "{said}");
    let filed = watch_filing::waiting(&w.place.common);
    assert_eq!(filed.len(), 1);
    assert!(filed[0].title.starts_with("no look shows S20 lower"));
    assert_eq!(
        filed[0].mark,
        "the look at finished tasks, S20 and what it was to lower"
    );
}

// Catches a task filed for each figure of one look whose reader was cut off, which the next look's reader answers (S2122), and a figure that two
// looks running had no answer to never filed.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_figure_is_filed_once_two_looks_running_had_no_answer_to_it() {
    let w = World::new("pace-unanswered");
    let log = w.t.path().join("reader.log");
    let filed = |hour: u32, past: &Value, reader: &str| {
        let utc = format!("2026-12-27T{hour:02}:00:00Z");
        keep(&w.place.common, &json!({"utc": utc, "past": past})).unwrap();
        std::fs::write(&log, reader).unwrap();
        let (said, code) = w.cli(&["answered", &utc, log.to_str().unwrap()]);
        assert_eq!(code, 0, "{said}");
        watch_filing::waiting(&w.place.common).len()
    };
    let both = json!({TURNS: 6, MOVED: 2});
    let cut = "You've hit your weekly limit\n";
    assert_eq!(filed(1, &both, cut), 0);
    // the next reader answers one of them, and the other has now gone two looks without
    assert_eq!(filed(5, &both, "turns: CHANCE one task of forty\n"), 1);
    let first = &watch_filing::waiting(&w.place.common)[0];
    assert!(first.mark.ends_with(MOVED));
    // the answered one begins anew, and a look between that has it within its limit does too
    assert_eq!(filed(9, &json!({TURNS: 1}), cut), 1);
    assert_eq!(filed(13, &json!({}), cut), 1);
    assert_eq!(filed(17, &json!({TURNS: 1}), cut), 1);
    assert_eq!(filed(21, &json!({TURNS: 1}), cut), 2);
}

// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_look_with_no_develop_to_read_says_so() {
    let w = World::new("pace-mends-git");
    let mut row = json!({});
    let none = w.t.path().join("none");
    let why = super::super::mends::judge(&none, &mut row, &[], &[]).unwrap_err();
    assert!(why.starts_with("git grep: "), "{why}");
}

// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_chance_says_why() {
    let w = World::new("pace-chance");
    night(&w);
    w.look(T0);
    let log = w.t.path().join("reader.log");
    let said: String = [MOVED, KNOWN, OPTIMIZED]
        .map(|f| format!("{f}: CHANCE one task of forty\n"))
        .concat();
    std::fs::write(&log, said).unwrap();
    w.cli(&["answered", T0, log.to_str().unwrap()]);
    assert!(watch_filing::waiting(&w.place.common).is_empty());
}
