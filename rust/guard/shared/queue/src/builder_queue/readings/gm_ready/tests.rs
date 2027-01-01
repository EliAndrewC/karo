// The ready-for-the-GM list's tests, over a throwaway `specs/` alone: the list reads no git and no log for a landing clause.

use serde_json::json;

use super::{ready_for_gm, Ready};
use karo_base::state::field;

// A TASK HELD FOR THE GM WHOSE WAITS HAVE LANDED IS READY FOR HIM. The list names it once its landing clause is met, the open
// question holding it alone; not while its wait is open, not a named task with no clause, not one no question names, not after
// `make gm-answered`, and nothing of a closed feature.
// Asserts GM_REVIEW_AFTER_LANDING.ready_task_named.
#[test]
fn a_gm_held_task_whose_waits_landed_is_ready_for_him() {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new("queue-gm-ready");
    let f = d.join("specs/open/features/385-x");
    std::fs::create_dir_all(&f).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/386-none")).unwrap();
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let tasks = |t42: &str| {
        format!("- [{t42}] T42 lists\n- [ ] T43 [kind: docs/tooling] (waits: T42 lands) HELD FOR THE GM: his review\n- [ ] T44 (waits: T43 lands) after his sign-off\n- [ ] T45 no wait\n- [ ] T46 (waits: T42 lands) no question names it\n")
    };
    let question = json!({"kind": "question", "status": "kept", "question": "the lists are ready for the GM's review (385 T43); T44 and T45 wait on his sign-off", "source": "x"});
    let decision = json!({"kind": "decision", "status": "kept", "question": "T43 T46"});
    let log = format!("{decision}\n{question}\n");
    std::fs::write(f.join("gm-review.jsonl"), &log).unwrap();
    karo_os::testkit::tasks::put(&f, tasks(" "));
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
    karo_os::testkit::tasks::put(&f, tasks("x"));
    let want = Ready {
        feature: "385".to_owned(),
        id: "T43".to_owned(),
        question: "385#1".to_owned(),
        words: field(&question, "question").to_owned(),
    };
    assert_eq!(ready_for_gm(&d).unwrap(), vec![want]);
    let spec = f.join("spec.md");
    std::fs::write(&spec, "# F\n\n**Status**: Done (2026-12-21)\n").unwrap();
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
    std::fs::remove_file(&spec).unwrap();
    assert_eq!(ready_for_gm(&d).unwrap().len(), 1);
    let common = d.join(".git");
    karo_records::gm_questions::close(&common, "385#1", "answered", &[], "t").unwrap();
    assert_eq!(ready_for_gm(&d).unwrap(), Vec::new());
}

// A HELD TASK WHOSE WAIT IS A FULL DAY AFTER A LANDING IS HIS WHEN THAT DAY IS OVER, not at the landing: while the day runs, his
// question is not the one thing left holding it. Catches the question answering before the day is asked.
// Asserts GM_REVIEW_AFTER_LANDING.ready_task_named.
#[test]
fn a_gm_held_task_waiting_a_day_after_a_landing_is_his_when_the_day_ends() {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new("queue-gm-ready-day");
    let f = d.join("specs/open/features/385-x");
    std::fs::create_dir_all(&f).unwrap();
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let question =
        json!({"kind": "question", "status": "kept", "question": "385 T43 is his", "source": "x"});
    std::fs::write(f.join("gm-review.jsonl"), format!("{question}\n")).unwrap();
    karo_os::testkit::tasks::put(
        &f,
        "- [x] T42 lists\n- [ ] T43 (waits: a full day after T42 lands) his review\n",
    );
    karo_text::env::set("KARO_EVENTS_DIR", d.join("events"));
    let log = karo_text::layout::log_path(&d, "385-x");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let land = json!({"src": "land", "step": "end", "landed": true, "tasks": ["T42"], "t1": "2026-11-21T10:00:00Z"});
    std::fs::write(&log, format!("{land}\n")).unwrap();
    let ready_at = |now: &str| {
        karo_text::env::set("KARO_WAITS_NOW", now);
        let ready = ready_for_gm(&d).unwrap();
        ready.into_iter().map(|r| r.id).collect::<Vec<_>>()
    };
    let within = ready_at("2026-11-22T09:59:00Z");
    let over = ready_at("2026-11-22T10:01:00Z");
    karo_text::env::unset("KARO_WAITS_NOW");
    karo_text::env::unset("KARO_EVENTS_DIR");
    assert_eq!(within, Vec::<String>::new());
    assert_eq!(over, ["T43"]);
}

// Would catch a task that the tree still has open, though `staging` ticked it, told as ready for the GM, and one the tree lacks left out.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_tree_that_stands_behind_names_the_ready_tasks_of_staging() {
    karo_os::log::quiet();
    let clone = karo_os::testkit::clone_at("queue-gm-ready-behind");
    let f = clone.join("specs/open/features/385-x");
    std::fs::create_dir_all(&f).unwrap();
    let question =
        json!({"kind": "question", "status": "kept", "question": "385 T43 is his", "source": "x"});
    std::fs::write(f.join("gm-review.jsonl"), format!("{question}\n")).unwrap();
    let git = |args: &[&str]| crate::builder_queue::facts::git_ok(&clone, args).unwrap();
    let filed = |t42: &str| {
        let boxes = format!("- [{t42}] T42 lists\n- [ ] T43 (waits: T42 lands) his review\n");
        karo_os::testkit::tasks::put(&f, boxes);
        git(&["add", "-A"]);
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        git(&[&who[..], &["commit", "-q", "-m", "tasks"]].concat());
        git(&["update-ref", *karo_text::names::STAGING, "HEAD"]);
        git(&[
            "update-ref",
            *crate::builder_queue::branches::DEVELOP,
            "HEAD",
        ]);
    };
    let ready = || {
        let ready = ready_for_gm(&clone).unwrap().into_iter();
        ready.map(|r| r.id).collect::<Vec<_>>()
    };
    filed(" ");
    assert_eq!(ready(), Vec::<String>::new());
    filed("x");
    git(&["checkout", "-q", "--detach", "HEAD~1"]);
    assert_eq!(ready(), ["T43"]);
}
