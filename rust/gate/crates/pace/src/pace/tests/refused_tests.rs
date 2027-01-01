// The refused steps that still run, by the steps' list of `develop`, and what a look that is not the runner's leaves alone.

use super::*;
use crate::pace::mends;

const LIST: &str = "rust/gate/crates/checks/builder-steps.json";

// A list gone unread would leave every refused step running with nobody told.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn a_list_that_cannot_be_read_is_said_and_stops_no_look() {
    let w = World::new("pace-list");
    for text in ["no list", "{}"] {
        w.file(LIST, text);
        w.commit("a list of none");
        let look = w.look(T0);
        let lacks = look["lacks"].as_array().unwrap();
        assert!(lacks.contains(&json!(refused::LISTED)));
        std::fs::remove_file(w.place.common.join("karo-lane/pace.jsonl")).unwrap();
    }
}

// A call of a builder's cut the look of 2026-12-28 short, and set it against its tree's old settings: what develop's answer was asked of the
// reader again.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_look_not_the_runner_s_keeps_nothing_and_a_kept_one_reads_develop() {
    let w = World::new("pace-kept");
    let step = |name: &str| {
        let judged = json!({"verdict": "refuse", "on": "2026-12-01"});
        json!({"steps": [{"step": name, "minutes_day": 3, "judged": judged}]}).to_string()
    };
    w.file(LIST, &step("of develop"));
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 90);
    w.commit("the list");
    w.file(LIST, &step("of the tree"));
    w.file(".settings/pace.json", "[]");
    let last = json!({"utc": "2026-12-26T04:00:00Z"});
    keep(&w.place.common, &last).unwrap();
    let lane = w.place.common.join("karo-lane");
    let files = || std::fs::read_dir(&lane).unwrap().count();
    let had = files();
    for hours in [&["look"][..], &["look", "2026-12-26T04:00:00Z", T0]] {
        let (said, code) = w.cli(hours);
        // since the last look, by the tree's own limits, of which it has none
        assert!(code == 0 && said.starts_with("2026-12-26T04:00:00Z to "));
        assert!(!said.contains("(past its limit"), "{said}");
    }
    assert_eq!((rows(&w.place.common), files()), (vec![last], had));
    // hours gone by are never kept
    assert_eq!(w.cli(&["keep", "2026-12-26T04:00:00Z", T0]).1, 2);
    let look = w.look(T0);
    assert_eq!(look["refused"]["each"][0]["step"], "of develop");
    // limits of develop's, which the tree has none of
    assert_eq!(look["past"], json!({TURNS: 1, refused::NAME: 0}));
    assert_eq!(rows(&w.place.common).len(), 2);
}

// Would catch a refused step still run that no look names, one counted in the day after its verdict or once it is out, and a closed task taken for
// one that goes on.
// Asserts BUILDER_STEP_WEIGHED.refused_taken_out_next
#[test]
fn a_refused_step_still_run_is_counted_and_a_day_on_it_is_past_the_limit() {
    let w = World::new("pace-refused");
    let row = |step: &str, min: f64, on: &str, more: &Value| {
        let mut r =
            json!({"step": step, "minutes_day": min, "judged": {"verdict": "refuse", "on": on}});
        for (k, x) in more.as_object().unwrap() {
            r[k] = x.clone();
        }
        r
    };
    let rows = json!({"steps": [
        row("sweep", 5.0, "2026-12-25", &json!({"task": "S7"})),
        row("format", 19.0, "2026-12-24", &json!({"task": "S8"})),
        row("old", 1.0, "2026-12-24", &json!({})),
        row("gone", 90.0, "2026-12-01", &json!({"state": "out"})),
        {"step": "kept", "minutes_day": 70, "judged": {"verdict": "adopt", "on": "2026-12-01"}}]});
    w.file(LIST, &rows.to_string());
    w.file("specs/closed/standalone-tasks/S8.md", "done\n");
    w.commit("the verdicts");
    let look = w.look("2026-12-26T09:00:00Z");
    assert_eq!(look["past"], json!({refused::NAME: 0}));
    let said = line(&look);
    assert!(said.contains("steps-refused-a-day-on 2.0 (past its limit)"));
    assert!(said.contains("steps-refused 3 (25 min a day, the first since 2026-12-24)"));
    let page = w.page("2026-12-26T09:00:00Z");
    assert!(page.contains("- format: 19.0 min, refused 2026-12-24; S8, which is closed - OVER A DAY\n- sweep: 5.0 min, refused 2026-12-25; S7\n- old: 1.0 min, refused 2026-12-24; no task named - OVER A DAY\n"), "{page}");
    assert!(page.contains("A look: 2.0 now"), "{page}");
    // none refused, and no list at all
    w.file(LIST, "{\"steps\": []}");
    w.commit("all taken out");
    let look = w.look("2026-12-26T13:00:00Z");
    assert_eq!(look["past"], json!({}));
    assert!(line(&look).contains("steps-refused 0 (0 min a day)"));
    assert_eq!(refused::read(None, 0.0), Value::Null);
    let row = json!({"mends": {"S1": {"figure": refused::NAME, "before": 1.0, "after": 1.0}}});
    assert!(mends::said(&row, "S1").contains("a look"));
}
