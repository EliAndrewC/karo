// One judge a figure: the look's own reader or a checklist of the daily run.

use super::*;
use crate::pace::limits::{Limit, READER};

// The limits of the world with `figures` given to the daily checklist `judge`.
fn give(w: &World, judge: &str, figures: &[&str]) {
    let of = |name: &str| {
        if figures.contains(&name) {
            judge
        } else {
            READER
        }
    };
    let all: Vec<Value> = LIMITS
        .iter()
        .map(|(n, l)| json!({"name": n, "judge": of(n), "says": "What it is", "needs": "none", "limit": l, "reason": "a test's"}))
        .collect();
    w.file(".settings/pace.json", &json!(all).to_string());
    w.commit("the judges");
}

// Would catch a figure with no judge or an unknown one, one that two agents' pages both name, and one given to a checklist that does not ask it.
// Asserts PROCESS_REVIEWED_DAILY.one_judge_a_figure.
#[test]
fn each_figure_has_one_judge() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let text = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    let pages = [
        (READER, text(".claude/agents/pace-look.md")),
        (
            "review-tasks",
            text("docs/process/question-lists/review-tasks.md"),
        ),
        (
            "review-promotion",
            text("docs/process/question-lists/review-promotion.md"),
        ),
    ];
    let limits: Vec<Limit> = limits::read(Settings::Tree(&root)).unwrap();
    for l in &limits {
        assert!(
            pages.iter().any(|(judge, _)| *judge == l.judge),
            "{}",
            l.name
        );
        for (judge, page) in &pages {
            let named = page.contains(&format!("`{}`", l.name));
            // the look's reader is told its figures by the page of the look
            let may = *judge == l.judge && (named || *judge == READER);
            assert!(may || !named && *judge != l.judge, "{} in {judge}", l.name);
        }
    }
}

// Would catch a figure of the daily run's still named to the look's reader, one that the daily run is not told, and
// its looks set beside themselves.
// Asserts PROCESS_REVIEWED_DAILY.one_judge_a_figure.
#[test]
fn a_figure_of_the_daily_run_is_told_to_it_alone() {
    let w = World::new("pace-judge");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 90);
    give(&w, "review-tasks", &[TURNS, WAIT]);
    let named = json!({"utc": "2026-12-26T07:00:00Z", "tasks": [{"figures": {TURNS: 30.0}}], "totals": {TURNS: 30.0}});
    let old = json!({"utc": "2026-12-26T03:00:00Z", "tasks": [{"figures": {TURNS: 25.0}}], "totals": {TURNS: 25.0}});
    for row in [&old, &named] {
        keep(&w.place.common, row).unwrap();
    }
    let (said, code) = w.cli(&["look", "2026-12-26T04:00:00Z", T0, "review-tasks"]);
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains(&format!(
            "- {TURNS}: 90.0; a change needs none, its limit is 40; PAST IT in 1 tasks\n"
        )),
        "{said}"
    );
    assert!(
        said.contains(&format!(
            "- {WAIT}: none; a change needs none, its limit is 300\n"
        )),
        "{said}"
    );
    assert!(said.contains(&format!("## {TURNS}\n")), "{said}");
    assert!(
        said.contains("90.0 now; the looks before, the oldest first: 25.0\n"),
        "{said}"
    );
    for other in [REDS, turns::NAME] {
        assert!(!said.contains(other), "{other} in {said}");
    }
    // one of the whole look is past its limit in no task, and one that no look had is none
    give(&w, "review-promotion", &[COMPILE_PASSED, turns::NAME]);
    w.says("NUMBER 7.0 WORK 3");
    let (said, _) = w.cli(&["look", "2026-12-26T04:00:00Z", T0, "review-promotion"]);
    assert!(
        said.contains("- turns-an-hour: 7.0; a change needs none, its limit is 2; PAST IT\n"),
        "{said}"
    );
    assert!(
        said.contains(&format!("- {COMPILE_PASSED}: none; ")),
        "{said}"
    );
    let (said, code) = w.cli(&["look", "2026-12-26T04:00:00Z", T0, "nobody"]);
    assert!(
        code == 1 && said.contains("no figure has the judge \"nobody\""),
        "{said}"
    );
    give(&w, "review-tasks", &[TURNS]);
    let look = w.look(T0);
    assert_eq!(
        (&look["past"][TURNS], &look["tasks"][0]["past"]),
        (&Value::Null, &json!([TURNS]))
    );
}

// Would catch a checklist's look that asks `make` for the session's turns and refusals, or reads the tasks for promotion's own, as it did when each
// checklist's call made the whole look; and the look's own reader given less than all.
// Asserts PROCESS_REVIEWED_DAILY.one_judge_a_figure.
#[test]
fn a_checklist_s_look_reads_only_what_its_figures_need() {
    let w = World::new("pace-parts");
    w.finished("standalone", "S1", "2026-12-26T07:50:00Z", 90);
    w.says("NUMBER 7.0 WORK 3");
    let settings = Settings::Tree(&w.place.tree);
    let hours = (time("2026-12-26T04:00:00Z"), time(T0));
    let row = |judge: &str| {
        let limits = limits::read(settings).unwrap();
        look(&w.place, (settings, &limits, &[]), hours, judge)
            .unwrap()
            .0
    };
    give(&w, "review-tasks", &[TURNS]);
    let tasks = row("review-tasks");
    assert_eq!(tasks["tasks"].as_array().unwrap().len(), 1);
    for part in ["turns", "refusals", "repeats", "promotion", "tests"] {
        assert_eq!(tasks[part], Value::Null, "{part}");
    }
    assert_eq!(tasks["lacks"], json!([]));
    let whole = row(READER);
    assert_eq!(whole["tasks"].as_array().unwrap().len(), 1);
    assert_eq!(whole["turns"]["rate"], 7.0);
    give(&w, "review-promotion", &[COMPILE_PASSED, PASSED]);
    let promoted = row("review-promotion");
    assert_eq!(promoted["tasks"], json!([]));
    assert!(promoted["promotion"].is_object(), "{promoted}");
    assert_eq!(
        (&promoted["turns"], &promoted["lacks"]),
        (&Value::Null, &json!([]))
    );
}

// Would catch a closed task that lowered nothing told to nobody, its figure being the daily run's.
// Asserts PROCESS_REVIEWED_DAILY.one_judge_a_figure, TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_closed_task_of_the_daily_run_s_figure_is_still_asked_of() {
    let w = World::new("pace-judge-mends");
    give(&w, "review-tasks", &[TURNS]);
    w.file(
        "specs/closed/standalone-tasks/S20.md",
        "---\nid: S20\nfigure: turns\n---\n",
    );
    let mut last = Value::Null;
    for n in 0..8_u32 {
        if n == 1 {
            w.commit("S20 closed");
        }
        let at = |h: u32| format!("2026-12-{:02}T{:02}:00:00Z", 1 + h / 24, h % 24);
        w.finished("standalone", &format!("S{}", 100 + n), &at(n * 4 + 1), 20);
        last = w.look(&at(n * 4 + 4));
    }
    assert!(last["mends"]["S20"].is_object(), "{last}");
    assert_eq!(last["past"], json!({"S20": 0}));
}
