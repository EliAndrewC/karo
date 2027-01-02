// The due rule, and the open items due at a moment.

use serde_json::json;

use super::{
    due, due_idle, due_open, gm_utc_offset_hours, held_open, locked, news, open_ids, stamp, AtWork,
    FILE,
};
use karo_os::tempdir::TempDir;

#[test]
fn a_date_is_the_gm_s_and_a_time_is_utc() {
    assert_eq!(gm_utc_offset_hours(), -5);
    let day = json!({"when": "1970-01-02"});
    assert!(!due(&day, 86_400 + 4 * 3600) && due(&day, 86_400 + 5 * 3600));
    let timed = json!({"when": "1970-01-02T00:30"});
    assert!(due(&timed, 86_400 + 1800) && !due(&timed, 86_400 + 1799));
    assert!(!due(&json!({"when": "after T12 lands"}), 9_999_999_999));
    assert_eq!(stamp(86_400 + 61), "1970-01-02T00:01:01Z");
}

// The knob `KARO_OWED_UTC_OFFSET_HOURS` moves the GM's clock; a value that is no number leaves the convention's -5.
#[test]
fn the_offset_knob_overrides_and_a_bad_value_keeps_the_convention() {
    karo_text::env::set("KARO_OWED_UTC_OFFSET_HOURS", "0");
    assert_eq!(gm_utc_offset_hours(), 0);
    assert!(due(&json!({"when": "1970-01-02"}), 86_400));
    karo_text::env::set("KARO_OWED_UTC_OFFSET_HOURS", "east");
    assert_eq!(gm_utc_offset_hours(), -5);
}

#[test]
fn the_open_due_items_by_their_line_numbers() {
    let t = TempDir::new("owed-due-open");
    let rows = [
        json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string(),
        "not json".to_owned(),
        json!({"note": "b", "when": "1970-01-01T00:10", "state": "done"}).to_string(),
        json!({"note": "c", "when": "1970-01-01T00:30", "state": "open"}).to_string(),
        json!({"note": "d", "when": "when the lane lands", "state": "open"}).to_string(),
    ];
    std::fs::write(t.path().join(FILE), rows.join("\n") + "\n").unwrap();
    assert_eq!(
        due_open(t.path(), 600),
        vec![(1, "#1 a (when: 1970-01-01T00:10)".to_owned())]
    );
    let ids: Vec<usize> = due_open(t.path(), 1800)
        .into_iter()
        .map(|(i, _)| i)
        .collect();
    assert_eq!(ids, vec![1, 4]);
    assert!(due_open(&t.path().join("none"), 1800).is_empty());
    // every open item, due or waiting on an event
    assert_eq!(super::open_ids(t.path()), vec![1, 4, 5]);
    assert!(super::open_ids(&t.path().join("none")).is_empty());
}

// The watchdog's reading - an item due by its date, its line alone, or by a condition that holds, its evidence said.
#[test]
fn the_held_items_by_date_or_by_a_condition_that_holds() {
    let t = TempDir::new("owed-held-open");
    let rows = [
        json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string(),
        json!({"note": "b", "when": "batch:lane-584", "state": "open"}).to_string(),
        json!({"note": "c", "when": "batch:lane-585", "state": "open"}).to_string(),
        json!({"note": "d", "when": "batch:lane-584", "state": "done"}).to_string(),
    ];
    std::fs::write(t.path().join(FILE), rows.join("\n") + "\n").unwrap();
    let lane = karo_text::names::lane_dir(t.path());
    std::fs::create_dir_all(&lane).unwrap();
    let landed = json!({"event": "landed", "batch": "lane-584", "utc": "2026-12-18T13:49:48Z", "landed": ["x"], "ejected": []});
    std::fs::write(lane.join(karo_text::names::LANE_LOG), format!("{landed}\n")).unwrap();
    let b = "#2 b (when: batch:lane-584) - batch lane-584 landed at 2026-12-18T13:49:48Z (1 landed, 0 ejected)";
    let want = vec![
        (1, "#1 a (when: 1970-01-01T00:10)".to_owned()),
        (2, b.to_owned()),
    ];
    assert_eq!(super::held_open(t.path(), 600, with(&Vec::new)), want);
    // the lane-wait's own step asks the dates alone
    assert_eq!(due_open(t.path(), 600), want[..1]);
}

// Would catch a reminder said while the job or the helper that does it runs (#576 and #580, 2026-12-26), and one left unsaid for another's
// number, for a task's name in work that closes nothing, or for a note that opens with no task.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn work_takes_on_the_item_it_names() {
    let note = "503 T54: once it stands run part 2";
    let job = "O=$(make -s owed | grep \"503 T54\")\nmake -s owed-done ID=$O";
    let at = |script: &str, brief: &str| AtWork {
        scripts: vec![script.to_owned()],
        briefs: vec![brief.to_owned()],
    };
    for (text, id, note, script, brief) in [
        (job, 576, note, true, false),
        (
            "(#580) The GM returns",
            580,
            "10:45 PM ET, the figures",
            true,
            true,
        ),
        ("make owed-done ID=580", 580, "the figures", true, true),
        ("(#5801) and ID=5801", 580, "the figures", false, false),
        ("build 503 T54", 576, note, false, false),
        ("503 T541 then owed-done", 576, note, false, false),
        ("S9a, owed-done", 576, "S9a: look", true, false),
        ("S9a, owed-done", 576, "S9: look", false, false),
        (
            "owed-done ID=9, the figures",
            580,
            "the figures: all",
            false,
            false,
        ),
        ("owed-done", 580, "T: all", false, false),
    ] {
        assert_eq!(at(text, "").takes(id, note), script, "{text}");
        assert_eq!(at("", text).takes(id, note), brief, "{text}");
    }
}

// Would catch an agent's item said while it runs, by either reader, one the wait has at its start read as new once the agent ends, and the
// briefs read where nothing is due.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn an_agent_s_item_waits_for_it() {
    let t = TempDir::new("owed-due-helper");
    let row =
        |note: &str| json!({"note": note, "when": "1970-01-01T00:10", "state": "open"}).to_string();
    std::fs::write(t.path().join(FILE), [row("a"), row("b")].join("\n") + "\n").unwrap();
    let briefs = || vec!["(#1) gather".to_owned()];
    let left = vec![(2, "#2 b (when: 1970-01-01T00:10)".to_owned())];
    assert_eq!(super::held_open(t.path(), 700, with(&briefs)), left);
    assert_eq!(super::due_idle(t.path(), 700, with(&briefs)), left);
    assert_eq!(due_open(t.path(), 700).len(), 2);
    assert!(super::due_idle(t.path(), 1, with(&|| unreachable!())).is_empty());
}

// Would catch an item said to the session while a helper of its desk works on it or it waits there for one, as #587 was on 2026-12-26: three
// helpers and an agent of the session's judged it at once.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn an_item_on_the_desk_is_not_said_to_the_session() {
    let t = TempDir::new("owed-due-desk");
    let row = json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string();
    std::fs::write(t.path().join(FILE), row + "\n").unwrap();
    let desk = karo_text::names::lane_dir(t.path()).join(super::DESK);
    std::fs::create_dir_all(&desk).unwrap();
    let said = || super::held_open(t.path(), 700, with(&Vec::new)).len();
    for (file, text, left) in [
        ("1.run", r#"{"pid": 7, "asks": "owed: #1 a is due"}"#, 0),
        ("1.ask", "owed: #1 a is due", 0),
        ("1.judge", "owed: #1 a is due", 0),
        ("1.ask", "owed: #10 b is due", 1),
        ("1.told", "owed: #1 a is due", 1),
    ] {
        std::fs::write(desk.join(file), text).unwrap();
        assert_eq!(said(), left, "{file}: {text}");
        std::fs::remove_file(desk.join(file)).unwrap();
    }
    // one that no watchdog has read for hours holds nothing back
    std::fs::write(desk.join("1.ask"), "owed: #1 a").unwrap();
    let old = std::time::SystemTime::now() - crate::quiet_job::KEEPS * 2;
    let file = std::fs::File::options()
        .write(true)
        .open(desk.join("1.ask"));
    file.unwrap().set_modified(old).unwrap();
    assert_eq!(said(), 1);
}

// Would catch news for the GM written twice by a runner cut short, or waking the session, or handed to a helper, who can only hand it back.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn news_for_the_gm_stands_on_the_list_once_and_wakes_nobody_again() {
    let d = TempDir::new("owed-news");
    for (at, news) in [(100, "it is live"), (160, "it is live"), (160, "keep it?")] {
        news::keep(&d, at, news, true).unwrap();
    }
    assert_eq!(open_ids(&d), [1, 2]);
    let text = std::fs::read_to_string(d.join(FILE)).unwrap();
    let first: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    let want = json!({"utc": "1970-01-01T00:01:40Z", "at": 100, "note": "news for the GM: it is live", "when": "1970-01-01T00:01:40Z", "state": "open", "reminded": 0, "gm": "it is live"});
    assert!(first == want && due(&first, 100));
    assert!(due_open(&d, 9_999).is_empty());
    assert!(due_idle(&d, 9_999, with(&Vec::new)).is_empty());
    assert!(held_open(&d, 9_999, with(&Vec::new)).is_empty());
    let nowhere = d.join("none");
    assert!(news::keep(&nowhere, 1, "x", true)
        .unwrap_err()
        .contains(FILE));
}

// Would catch news that stops no work due at once; a matter told twice at the GM's next message, as at 2026-12-28T13:15Z; a second text that
// starts the wait again; two matters taken for one; and a question lost to a text that does not ask it.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn one_matter_has_one_text_which_waits_its_hours_from_the_first() {
    let d = TempDir::new("owed-news-matter");
    std::fs::write(d.join(FILE), "not json").unwrap();
    let keep = |at: u64, text: &str, urgent: bool| news::keep(&d, at, text, urgent).unwrap();
    let rows = || -> Vec<(usize, String, String)> {
        let of = |r: &serde_json::Value, k: &str| r[k].as_str().unwrap().to_owned();
        let all = news::untold(&d);
        all.iter()
            .map(|(n, r)| (*n, of(r, "gm"), of(r, "when")))
            .collect()
    };
    let first = "Builders finished twice the tasks overnight, but most tasks did not get quicker.";
    let second = "Builders finished far more tasks overnight, but most tasks were not quicker.";
    keep(0, first, false);
    assert_eq!(rows(), [(2, first.to_owned(), stamp(news::TELL_S))]);
    assert!(!due(&news::untold(&d)[0].1, news::TELL_S - 60));
    keep(600, second, false);
    assert_eq!(rows(), [(2, second.to_owned(), stamp(news::TELL_S))]);
    let other = "The memory limit of the containers went back down. Shall it stay down?";
    keep(700, other, false);
    keep(
        800,
        "The memory limit of the containers went back down today.",
        false,
    );
    assert_eq!(rows().len(), 3);
    assert_eq!(rows()[1].1, other);
    // what turns out to stop work is due from then
    keep(900, second, true);
    assert_eq!(rows()[0].2, stamp(900));
    assert!(std::fs::read_to_string(d.join(FILE))
        .unwrap()
        .starts_with("not json\n"));
}

// Would catch one event laid twice from two helpers' words, as owed items 1041 and 1042 were; news of a matter just told laid with no word
// of the telling, or its very words laid again; and an old telling or another matter's marking a text.
// Asserts COORDINATOR_KEPT_AWAKE.desk_answers_first.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn one_event_in_two_helpers_words_is_one_item_and_a_telling_marks_what_follows() {
    let d = TempDir::new("owed-news-event");
    let first = "A test wrote fake commits into the local copy of the develop branch at about 5:14 PM ET, breaking a script our checks run through; GitHub is not affected, and the repair now in work has been given the fix.";
    let second = "An unfinished test written by one of the builders wrote into the real project at 5:14 PM ET. It damaged the local `develop` branch and cut your 8-builder trial to 4 for about six minutes. The 8 is restored; repairing `develop` has been passed to the coordinating session as urgent. When last checked at 5:17 PM, the shared online copy of `develop` was clean.";
    news::keep(&d, 0, first, false).unwrap();
    news::keep(&d, 50, second, false).unwrap();
    assert_eq!(news::untold(&d).len(), 1);
    // told: the same words write nothing, other words of the matter say that it was told
    let mut row = news::untold(&d).remove(0).1;
    row["state"] = json!("done");
    row["done"] = json!(stamp(100));
    std::fs::write(d.join(FILE), format!("{row}\n")).unwrap();
    news::keep(&d, 200, second, false).unwrap();
    assert!(news::untold(&d).is_empty());
    news::keep(&d, 200, first, false).unwrap();
    let note = news::untold(&d)[0].1["note"].as_str().unwrap().to_owned();
    let held = note.ends_with(&format!(
        "told of this matter at {} (#1): tell only what is new in it]",
        stamp(100)
    ));
    assert!(held, "{note}");
    // of two tellings within the hour, the latest is the one named
    let mut later = row.clone();
    later["done"] = json!(stamp(150));
    std::fs::write(d.join(FILE), format!("{row}\n{later}\n")).unwrap();
    news::keep(&d, 200, first, false).unwrap();
    let note = news::untold(&d)[0].1["note"].as_str().unwrap().to_owned();
    assert!(note.contains(&format!("at {} (#2)", stamp(150))), "{note}");
    // another matter, and an hour on
    news::keep(
        &d,
        300,
        "The memory limit of the containers went back down at 5:14.",
        false,
    )
    .unwrap();
    news::keep(
        &d,
        100 + 3601,
        "The memory limit of the containers stays down today.",
        false,
    )
    .unwrap();
    std::fs::write(d.join(FILE), format!("{row}\n")).unwrap();
    news::keep(&d, 100 + 3601, first, false).unwrap();
    assert!(!news::untold(&d)[0].1["note"]
        .as_str()
        .unwrap()
        .contains("told of"));
}

// Would catch late news not counted once it was told, or news counted that came before the time asked for or was told in time.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn news_is_late_past_six_hours_told_or_not() {
    let d = TempDir::new("owed-news-late");
    let h = 3600;
    let row = |at: u64, done: &str| json!({"at": at, "gm": "x", "done": done}).to_string();
    let chore = json!({"at": 10, "gm": "", "done": ""}).to_string();
    let rows = [
        row(10, &stamp(7 * h)),
        row(10, &stamp(5 * h)),
        row(10, ""),
        chore,
    ];
    std::fs::write(d.join(FILE), rows.join("\n")).unwrap();
    assert_eq!(news::late(&d, 0.0, 25_200.0), 2);
    assert_eq!(news::late(&d, 0.0, 20_000.0), 1);
    assert_eq!(news::late(&d, 11.0, 25_200.0), 0);
}

// Would catch a line dropped by a writer that rewrites the list from an older reading of it.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn writers_at_once_lose_no_line() {
    let d = TempDir::new("owed-locked");
    let at = d.join(FILE);
    std::thread::scope(|s| {
        s.spawn(|| (0..50).for_each(|n| news::keep(&d, n, &format!("news {n}"), false).unwrap()));
        s.spawn(|| {
            for _ in 0..50 {
                locked(&d, || {
                    let text = std::fs::read_to_string(&at).unwrap_or_default();
                    std::thread::yield_now();
                    std::fs::write(&at, text).unwrap();
                });
            }
        });
    });
    assert_eq!(open_ids(&d).len(), 50);
}

// Would catch an item kept with `MAIN_OK` that wakes the session, or goes to its helper, without the reason it waits on main.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn an_item_that_waits_on_main_is_listed_with_its_reason_wherever_it_wakes() {
    let t = TempDir::new("owed-due-main");
    let row = json!({"note": "a", "when": "1970-01-01T00:10", "state": "open", "main_ok": "the push is awaited"});
    std::fs::write(t.path().join(FILE), format!("{row}\n")).unwrap();
    let want = "#1 a (when: 1970-01-01T00:10; waits on main: the push is awaited)";
    let want = vec![(1, want.to_owned())];
    assert_eq!(due_open(t.path(), 600), want);
    assert_eq!(due_idle(t.path(), 600, with(&Vec::new)), want);
    assert_eq!(held_open(t.path(), 600, with(&Vec::new)), want);
}

// Would catch an item held at every turn's end, one held before the hash was kept held once more, or a new word or time passed over.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn an_item_is_held_once_till_its_words_or_time_change() {
    use super::{held_already, mark_held};
    let mut row = json!({"note": "a", "when": "1970-01-01", "reminded": 0});
    assert!(!held_already(&row));
    mark_held(&mut row, 9);
    assert!(held_already(&row) && row["reminded"] == 9);
    for (key, was, new) in [("note", "a", "b"), ("when", "1970-01-01", "1970-01-02")] {
        row[key] = json!(new);
        assert!(!held_already(&row), "{key}");
        row[key] = json!(was);
        assert!(held_already(&row), "{key}");
    }
    assert!(held_already(
        &json!({"note": "a", "when": "x", "reminded": 5})
    ));
}

// The wake's reading with `briefs` and no shells.
fn with(briefs: &dyn Fn() -> Vec<String>) -> super::Running<'_> {
    super::Running {
        briefs,
        shells: &Vec::new,
    }
}

// Would catch a wake, by either reader, over an item that a script of the session's own shells is closing.
// Asserts COORDINATOR_KEPT_AWAKE.reminder_taken_on.
#[test]
fn an_item_a_shell_of_the_sessions_closes_is_not_said() {
    let t = TempDir::new("owed-due-shell");
    let row = json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string();
    std::fs::write(t.path().join(FILE), row + "\n").unwrap();
    for (script, left) in [("make owed-done ID=1", 0), ("make owed-done ID=12", 1)] {
        let shells = || vec![script.to_owned()];
        let running = || super::Running {
            briefs: &Vec::new,
            shells: &shells,
        };
        assert_eq!(super::due_idle(t.path(), 700, running()).len(), left);
        assert_eq!(super::held_open(t.path(), 700, running()).len(), left);
    }
}

// Catches a clock's fraction carried into the list's seconds.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn the_list_keeps_whole_seconds() {
    assert_eq!(super::news::secs(12.9), 12);
}
