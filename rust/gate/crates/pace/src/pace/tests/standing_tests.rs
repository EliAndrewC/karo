// The one task of a figure of the session's own: filed for its largest cause, waited on while it is open or lands, and the next cause asked for after it.

use super::*;
use watch_filing::{of_look, waiting, Filing};

const TASKS: [&str; 2] = [
    "specs/open/standalone-tasks",
    "specs/closed/standalone-tasks",
];

// What `make` says of `turns` turns an hour, `held` Stops refused beside `gm` messages, and the refusals by rule.
fn hours(w: &World, turns: f64, (held, gm): (u32, u32), rules: &str) {
    w.says(&format!(
        "{rules}HELD {held} OF_GM {gm}\nNUMBER {turns:.1} WORK 5\n"
    ));
}

// The reader's words on the look at `utc`, taken.
fn answered(w: &World, utc: &str, said: &str) -> String {
    let log = w.t.path().join("reader.log");
    std::fs::write(&log, said).unwrap();
    let (said, code) = w.cli(&["answered", utc, log.to_str().unwrap()]);
    assert_eq!(code, 0, "{said}");
    said
}

fn left(w: &World) -> Vec<Filing> {
    let all = waiting(&w.place.common);
    let _ = std::fs::remove_dir_all(w.place.common.join("karo-lane/to-file"));
    all
}

// The task `id` of `figure`, open or closed, on the branch checked out.
fn task(w: &World, id: &str, figure: &str, closed: bool) {
    let old = w.place.tree.join(format!("{}/{id}.md", TASKS[0]));
    let _ = std::fs::remove_file(old);
    // quoted, as a mark YAML would refuse bare is written
    let text = format!("---\nid: {id}\nwatch: '{}'\n---\n", of_look(figure));
    w.file(&format!("{}/{id}.md", TASKS[usize::from(closed)]), &text);
    git(&w.place.tree, &["add", "-A", "."]).unwrap();
    w.commit(id);
}

fn day(h: u32) -> String {
    format!("2026-12-27T{h:02}:00:00Z")
}

// Catches a second task while the first waits, stands open or lands, the reader asked then, a figure that is not said to be back or not, a next task
// that does not name the last, and a task closed long ago read as just landed.
// Asserts TARGET_TIME_RATCHETED.past_figure_worked.
#[test]
fn a_figure_past_its_limit_has_one_task_until_its_mend_is_on_develop() {
    let w = World::new("pace-standing");
    let name = turns::NAME;
    hours(&w, 3.2, (0, 0), "");
    // one closed before any cause was filed is no landing of these hours
    task(&w, "S2", name, true);
    assert_eq!(w.look(&day(1))["past"], json!({name: 0}));
    assert!(w
        .page(&day(1))
        .contains("Name its largest cause by `CAUSE`, and file nothing"));
    // an answer in the old form files nothing and is asked for again
    assert!(answered(&w, &day(1), &format!("{name}: NOTE S1864 again\n")).contains("asked again"));
    let said =
        format!("{name}: CAUSE the watchdog offers tasks held back: pick.rs reads the hold\n");
    answered(&w, &day(1), &said);
    let told = |r: &Value| (r["past"].clone(), r["held"][name]["state"].clone());
    let none = || json!({});
    assert_eq!(told(&w.look(&day(2))), (none(), json!("waits to be filed")));
    let own = left(&w).pop().unwrap();
    assert_eq!(
        (own.title.as_str(), own.first, own.listed),
        ("the watchdog offers tasks held back", true, true)
    );
    assert!(
        own.note.contains("turns-an-hour is 3.2 at")
            && own.note.ends_with("pick.rs reads the hold")
    );
    // open on `staging`, which `develop` lacks yet
    git(&w.place.tree, &["checkout", "-q", "-b", "staging"]).unwrap();
    task(&w, "S9", name, false);
    task(&w, "S70", name, false);
    assert_eq!(told(&w.look(&day(3))), (none(), json!("is open")));
    let note = left(&w).pop().unwrap();
    assert_eq!(
        (note.into.as_str(), note.listed, note.first),
        ("S70", false, false)
    );
    assert!(note.note.ends_with(": turns-an-hour 3.2, past 2"));
    task(&w, "S70", name, true);
    assert_eq!(
        told(&w.look(&day(4))),
        (none(), json!("is not yet on develop"))
    );
    let tip = w.tip();
    git(&w.place.tree, &["update-ref", "refs/heads/develop", &tip]).unwrap();
    // the hours in which it landed judge nothing
    let landed = w.look(&day(5));
    assert_eq!(
        (told(&landed).0, &landed["landed"][name]),
        (none(), &json!("S70"))
    );
    assert!(left(&w).is_empty());
    let after = w.look(&day(6));
    assert_eq!(
        (told(&after).0, &after["after"][name]["back"]),
        (json!({name: 0}), &json!(false))
    );
    assert!(line(&after).contains("turns-an-hour is still past its limit after S70"));
    assert!(w
        .page(&day(6))
        .contains("S70, the last task for it, is on develop"));
    answered(&w, &day(6), &said);
    assert!(left(&w)
        .pop()
        .unwrap()
        .note
        .contains("S70 was the last task for the figure."));
    task(&w, "S71", name, true);
    let tip = w.tip();
    git(&w.place.tree, &["update-ref", "refs/heads/develop", &tip]).unwrap();
    hours(&w, 1.0, (0, 0), "");
    w.look(&day(7));
    assert!(line(&w.look(&day(8))).contains("turns-an-hour is back within its limit after S71"));
    assert!(w.look(&day(9))["after"].is_null());
}

// Catches a figure read off a few messages, refusals lost between two looks, a rule judged on fewer than ten, and a rule that refuses in vain left for the
// reader to see.
// Asserts TARGET_TIME_RATCHETED.past_figure_worked.
#[test]
fn the_stops_refused_are_held_to_the_gm_s_messages_and_name_a_rule_in_vain() {
    let w = World::new("pace-refusals");
    let name = refusals::NAME;
    hours(&w, 0.0, (3, 9), "RULE 3 DID 0: FILINGS NOT FILED\n");
    let few = w.look(&day(1));
    assert_eq!(
        (&few["past"], &few["refusals"]["rate"]),
        (&json!({}), &Value::Null)
    );
    hours(
        &w,
        0.0,
        (9, 20),
        "RULE 7 DID 1: FILINGS NOT FILED\nRULE 2 DID 2: OWED\n",
    );
    let look = w.look(&day(2));
    // counted from where the first look began, whose messages were too few
    assert_eq!(look["refusals"]["since"], few["since"]);
    assert_eq!(
        (&look["past"], &look["refusals"]["vain"]),
        (&json!({name: 0}), &Value::Null)
    );
    assert!(w
        .page(&day(2))
        .contains("- FILINGS NOT FILED: 7, 1 of them"));
    hours(
        &w,
        0.0,
        (8, 20),
        "RULE 4 DID 1: FILINGS NOT FILED\nRULE 4 DID 4: OWED\n",
    );
    let look = w.look(&day(3));
    assert_eq!(look["refusals"]["since"], day(2));
    assert_eq!(
        look["refusals"]["vain"],
        json!(["FILINGS NOT FILED", 11, 2])
    );
    assert!(w.page(&day(3)).contains("THE CAUSE IS NAMED: the Stop hook's rule FILINGS NOT FILED refused 11 messages, and after 2"));
    assert!(line(&look).contains("refusals-ten 4.0 (past its limit)"));
    answered(
        &w,
        &day(3),
        &format!("{name}: CAUSE another: the usage cap\n"),
    );
    let own = left(&w).pop().unwrap();
    assert_eq!(
        own.title,
        "the Stop hook's rule FILINGS NOT FILED refuses messages and mostly nothing changes"
    );
    assert!(own.note.contains("after 2 of them") && own.note.ends_with("another: the usage cap"));
    // once its task has landed the rule is judged anew
    task(&w, "S5", name, true);
    w.look(&day(4));
    hours(&w, 0.0, (2, 20), "RULE 2 DID 0: FILINGS NOT FILED\n");
    let look = w.look(&day(5));
    assert_eq!(
        (&look["refusals"]["since"], &look["refusals"]["vain"]),
        (&json!(day(4)), &Value::Null)
    );
    assert_eq!(look["after"][name]["back"], json!(true));
}

// Catches one rule's repeats in a day unseen, a second task for them beside the refusals', and repeats from before their mend held against it.
// Asserts TARGET_TIME_RATCHETED.past_figure_worked.
#[test]
fn a_rule_that_repeats_in_a_day_is_the_cause_on_one_task_with_the_refusals() {
    let w = World::new("pace-repeats");
    let (name, ten) = (refusals::REPEATS, refusals::NAME);
    hours(
        &w,
        0.0,
        (12, 60),
        "RULE 12 DID 12: OWED\nRULE 1 DID 0: OFFER\n",
    );
    let look = w.look(&day(1));
    assert_eq!(look["repeats"]["since"], "2026-12-26T01:00:00Z");
    assert_eq!(look["past"], json!({name: 0, ten: 0}));
    let page = w.page(&day(1));
    let cause = "the Stop hook's rule OWED spoke 12 times in a day";
    assert!(
        page.contains("- OWED: 12, 12 of them")
            && page.contains(&format!("THE CAUSE IS NAMED: {cause}."))
    );
    assert!(page.contains("A day: 12.0 now"));
    let said = format!("{name}: CAUSE a: it is told late\n{ten}: CAUSE b: the same\n");
    answered(&w, &day(1), &said);
    let own = left(&w);
    assert!(own
        .iter()
        .all(|f| f.title == cause && f.mark == of_look(ten)));
    assert_eq!(own.len(), 2);
    task(&w, "S5", ten, true);
    assert_eq!(w.look(&day(2))["landed"][name], "S5");
    assert_eq!(w.look(&day(3))["repeats"]["since"], day(2));
    w.says("NUMBER 0.0 WORK 3");
    assert!(w.look(&day(4))["repeats"].is_null());
}
