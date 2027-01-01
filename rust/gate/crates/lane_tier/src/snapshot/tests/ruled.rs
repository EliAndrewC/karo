// A builders' step that `make builder-steps` found uncovered and did not hold (`snapshot/ruled.rs`), filed as one task a step.

use karo_lane_facts::watch_filing::waiting;
use karo_text::task_parts::titled;

use super::again::{batch, filer, on_staging};
use super::*;

const TASK: &str = "specs/open/standalone-tasks/S1.md";

// What promotion's check says of `step`, a record for each of `what`.
fn said(step: &str, what: &[&str]) -> String {
    let line = |w: &&str| {
        let record = serde_json::json!({"step": step, "what": w});
        format!("check-builder-steps: TO FILE {record}\n")
    };
    what.iter().map(line).collect()
}

// Would catch `develop` held by a list's unread row, as 90 changes were on 2026-12-28 (check-4461), a finding said and filed by nobody, a second
// finding of one step lost, a second task for a step whose task is open, and one filed again from a batch cut before its mend.
// Asserts RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed.
#[test]
fn a_step_its_list_does_not_cover_is_one_task_and_its_batch_is_promoted() {
    let w = World::new("ruled");
    let filer = filer(&w);
    let page = said(
        "read: a.md",
        &["\"a.md\" is 1400 bytes", "\"a.md\" tells of make b"],
    );
    batch(&w, 100.0, "rust/c/a.rs", &page);
    assert!(holds(&w, DEVELOP, "rust/c/a.rs"));
    let both = page.clone() + &said("brief", &["\"brief\" has no row"]);
    batch(&w, 200.0, "rust/c/b.rs", &both);
    assert_eq!((filer.count(), waiting(&w.common)), (1, Vec::new()));
    let title = filer.told(0, "TASK_TITLE").unwrap();
    assert_eq!(
        title,
        "cut back the builders' step \"read a.md\" or restate its row"
    );
    // Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
    let types = filer.told(0, "TASK_TYPE").unwrap();
    assert_eq!(types, "Lane, Token-efficiency");
    let task = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(
        task.contains("\nwatch: builders-step read: a.md\n"),
        "{task}"
    );
    let note = "in check-1: \"a.md\" is 1400 bytes; \"a.md\" tells of make b";
    assert!(task.contains(note), "{task}");
    // the other step, and the first said again by a batch that held its task, closed since
    batch(&w, 300.0, "rust/c/c.rs", &page);
    assert_eq!(filer.count(), 2);
    on_staging(&w.root, TASK, None);
    batch(&w, 400.0, "rust/c/d.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
}

// Would catch a step whose need has ended filed as one to be cut back or judged again, so that it is made cheaper and stays.
// Asserts BUILDER_STEP_WEIGHED.until_said.
#[test]
fn a_step_whose_need_has_ended_is_filed_as_a_removal() {
    let w = World::new("ruled-ended");
    let filer = filer(&w);
    let record = serde_json::json!({"step": "builder-checks: x", "what": "it stands until S7", "ended": "S7"});
    let line = format!("check-builder-steps: TO FILE {record}\n");
    batch(&w, 100.0, "rust/c/a.rs", &line);
    batch(&w, 200.0, "rust/c/b.rs", "");
    let title = filer.told(0, "TASK_TITLE").unwrap();
    assert_eq!(
        title,
        "take out the builders' step \"builder-checks x\" or restate its need"
    );
    let about = filer.told(0, "TASK_DESCRIPTION").unwrap();
    assert!(about.contains("S7, until which it stood, is no open task"));
    let rule = filer.told(0, "TASK_RULE").unwrap();
    assert_eq!(rule, "serves BUILDER_STEP_WEIGHED.until_said");
}

// Would catch a finding lost where the runner was stopped after the promotion and before the filing, or filed twice after it, and a batch of
// more than one hand-in promoted with a part of its files.
// Asserts RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed.
#[test]
fn a_finding_is_filed_once_though_the_runner_stopped_and_every_change_is_promoted() {
    let w = World::new("ruled-stopped");
    let filer = filer(&w);
    let files = ["rust/c/a.rs", "rust/d/b.rs", "notes/c.txt"];
    for f in files.into_iter().skip(1) {
        w.hand_in(f);
    }
    batch(
        &w,
        100.0,
        files[0],
        &said("brief", &["\"brief\" has no row"]),
    );
    let here = files.iter().filter(|f| holds(&w, DEVELOP, f)).count();
    assert_eq!((here, w.tip(DEVELOP)), (3, w.tip(STAGING)));
    // stopped here: a new runner cuts the next batch, whose own run ends before it files, and then another
    *filer.refuses.borrow_mut() = Some(karo_os::testkit::says(2, ""));
    batch(&w, 200.0, "rust/c/d.rs", "");
    assert_eq!((filer.count(), waiting(&w.common).len()), (1, 1));
    *filer.refuses.borrow_mut() = None;
    batch(&w, 5_000.0, "rust/c/e.rs", "");
    batch(&w, 9_000.0, "rust/c/f.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
}

// Would catch a builders' step filed with no word on what taking it out saves, though its row counts it, and the whole of a row given for a
// step that is only cut back.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_step_taken_out_gives_its_row_s_minutes_and_one_cut_back_says_no_size_is_known() {
    let w = World::new("ruled-saves");
    let filer = filer(&w);
    let row = |step: &str, minutes: f64, verdict: &str| serde_json::json!({"step": step, "minutes_day": minutes, "judged": {"verdict": verdict}});
    let rows = [
        row("a refused", 22.4, "refuse"),
        row("b ended", 3.0, "adopt"),
        row("c cut", 9.0, "adopt"),
    ];
    let list = serde_json::json!({"steps": rows}).to_string();
    let path = karo_gate_checks::checks::builder_steps::readers::PATH;
    batch(&w, 50.0, "rust/c/z.rs", "");
    on_staging(&w.root, path, Some(&list));
    let ended = serde_json::json!({"step": "b ended", "what": "x", "ended": "S7"});
    let page = said("a refused", &["x"])
        + &format!("check-builder-steps: TO FILE {ended}\n")
        + &said("c cut", &["x"])
        + &said("d gone", &["x"]);
    batch(&w, 100.0, "rust/c/a.rs", &page);
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.count(), 4);
    let mut all: Vec<_> = (0..4)
        .map(|n| {
            let told = |key| filer.told(n, key);
            (told("TASK_TITLE"), told("TASK_BENEFIT"), told("BENEFIT_OK"))
        })
        .collect();
    // by title: the three "cut back" before the one "take out"
    all.sort();
    let unknown = Some("the finding gives no size");
    let want = [
        (Some("22.4 min/day, the row of a refused"), None),
        (None, unknown),
        (None, unknown),
        (Some("3 min/day, the row of b ended"), None),
    ];
    let got: Vec<_> = all
        .iter()
        .map(|(_, saves, ok)| (saves.as_deref(), ok.as_deref()))
        .collect();
    assert_eq!(got, want);
}

// Would catch a step's task filed under a title that task-add refuses or that reaches it cut, for the longest name a row had on 2026-12-30.
// Asserts TASK_IS_ITS_OWN_FILE.form_refused.
#[test]
fn a_long_step_s_titles_are_in_form_as_written() {
    let w = World::new("ruled-long");
    let filer = filer(&w);
    let step = "read: the plan stub's line on what the work leaves as it is";
    let ended = serde_json::json!({"step": format!("{step} 2"), "what": "x", "ended": "S7"});
    let page = said(step, &["x"]) + &format!("check-builder-steps: TO FILE {ended}\n");
    batch(&w, 100.0, "rust/c/a.rs", &page);
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.count(), 2);
    for n in 0..2 {
        let title = filer.told(n, "TASK_TITLE").unwrap();
        assert!(title.contains("\"read the plan stub's"), "{title}");
        assert_eq!(titled(&title), title);
    }
}

// Would catch the same of a finding: its filing made while the log's rows are held, so that no check beside it has the runner's memory back.
// Asserts RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed.
#[test]
fn a_finding_is_filed_with_no_rows_of_the_log_held() {
    let w = World::new("ruled-holds-none");
    batch(&w, 100.0, "rust/c/a.rs", &said("brief", &["no row"]));
    let gone = RefCell::new(Vec::new());
    let filing = |name: &str, _: &str, _: &[Value]| {
        // nothing was added since the finding was read, so its rows are these
        let rows = Arc::downgrade(&crate::log::read(&w.common));
        gone.borrow_mut().push(let_go(&w.common, &rows));
        karo_lane_facts::watch_filing::Filing {
            key: name.to_owned(),
            ..Default::default()
        }
    };
    let files = crate::snapshot::beside::Files {
        common: &w.common,
        now: 101.0,
    };
    let kind = crate::snapshot::ruled::Kind {
        said: "check-builder-steps: TO FILE ",
        field: "step",
    };
    crate::snapshot::ruled::kept(&files, 1, &kind, &filing).unwrap();
    assert_eq!(*gone.borrow(), [true]);
}
