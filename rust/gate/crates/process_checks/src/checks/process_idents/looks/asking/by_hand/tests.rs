use karo_lane_facts::watch_filing::waiting as left;

use super::super::super::take::{counted as count_line, take};
use super::super::super::tests::{landed_later, records, trigger, world, world_in};
use super::super::tests::Clone;
use super::*;
use crate::checks::tests::{git, held, put};

// A trigger of `task` whose three figures are left to a person, `works` marked as ongoing damage where `ongoing`.
fn by_hand(task: &str, ongoing: bool) -> Value {
    let mut t = trigger(task);
    for name in FIGURES {
        t["figures"][name] = json!({"by_hand": format!("the session: count {name}")});
    }
    t["figures"]["works"]["ongoing"] = json!(ongoing);
    t
}

// The clone with a look taken at `hours` at each change of `all`.
fn looked(tag: &str, all: &[Value], hours: f64) -> Clone {
    let mut c = Clone::held(tag);
    c.dir = world(tag, all);
    c.pass(hours, &take).unwrap();
    c
}

fn read_page(c: &Clone) -> String {
    let lane = karo_text::names::lane_dir(&c.common());
    std::fs::read_to_string(lane.join("looks-read.md")).unwrap()
}

fn answer(task: &str, figure: &str, stands: &str, value: &Value) -> String {
    json!({"task": task, "rule": "SOME_RULE.one", "figure": figure, "stands": stands, "value": value, "how": "grep -c x\nin the log"})
        .to_string()
}

fn stands(r: &Value) -> Vec<String> {
    FIGURES
        .iter()
        .map(|n| words(&r["figures"][n], "stands").to_owned())
        .collect()
}

// Would catch a figure left to a person that nobody is given, a miss that files nothing, one filed twice by a pass cut short, a use count
// never judged, a figure the agent passed over left as if it were good, and an agent not told where the figure's words are defined
// or that a time in them, the last 7 days say, never reaches back past the landing.
// Would catch too an agent not told that a case the old build made after the landing is none of the change's, or where to see when the build moved.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_figure_left_to_a_person_is_read_and_its_miss_is_filed() {
    let c = looked(
        "by-hand-read",
        &[by_hand("T1", true), by_hand("T2", false)],
        72.0,
    );
    let said = c.pass(72.1, &pass).unwrap();
    assert!(said.contains("2 change(s) whose figures an agent is to read"));
    let page = read_page(&c);
    for part in [
        "### T1, `SOME_RULE.one`, look 2",
        "- `works` (ongoing damage): the session: count works",
        "since 2026-12-01T00:00:00Z. Its card: `docs/process/SOME_RULE/CLAUDE.md`.",
        "never reaches back past it: count from the landing or from that time's start, whichever is later.",
        "This is the only time a figure that no command prints is read, but for one you answer `small`.",
        "2. `chance`: were there enough occasions",
        "A case that a build from before the change made is none of the change's",
        "`~/.cache/l7r-tools/running.log` has a line a move",
    ] {
        assert!(page.contains(part), "{part}\n{page}");
    }
    assert!(page.contains("- `used`"));
    assert!(!page.contains("say otherwise"));
    assert_eq!(c.pass(72.2, &pass).unwrap(), "");
    let said = [
        answer("T1", "works", "far", &json!(9)),
        answer("T1", "unbroken", "good", &json!(0)),
        answer("T2", "works", "far", &json!(4)),
    ]
    .join("\n");
    c.end(READ, 72.3, &format!("Here they are.\n{said}\n"));
    let ended = kept::read(&c.common(), READ);
    // cut short between its filings and its commit, the pass is done over whole
    let cut = |w: &World| {
        pass(&World {
            tree: w.tree,
            common: w.common,
            now: w.now,
            before: None,
            run: w.run,
            file: &|_| Err("no filing".to_owned()),
        })
    };
    assert_eq!(c.pass(72.3, &cut), Err("no filing".to_owned()));
    assert_eq!(kept::read(&c.common(), READ), ended);
    assert_eq!(left(&c.common()).len(), 2);
    assert!(c
        .pass(72.4, &pass)
        .unwrap()
        .contains("6 figure(s) settled by an agent"));
    let kept_rows = records(&c.dir);
    assert_eq!(stands(&kept_rows[0]), ["damage", "good", "unread"]);
    assert_eq!(stands(&kept_rows[1]), ["missed", "unread", "unread"]);
    assert_eq!(kept_rows[0]["figures"]["works"]["value"], 9);
    assert_eq!(kept_rows[0]["rule"], "one");
    let filed = left(&c.common());
    let first: Vec<(bool, bool)> = filed
        .iter()
        .map(|f| (f.first, f.note.contains("was read as")))
        .collect();
    assert_eq!(filed.len(), 2);
    assert!(first.contains(&(true, true)) && first.contains(&(false, true)));
    assert!(filed.iter().all(|f| !f.note.contains('\n')));
    // the end not written, the pass is done over and does nothing twice
    let tip = git(&c.dir, &["rev-parse", "staging"]);
    kept::write(&c.common(), READ, &ended).unwrap();
    c.pass(72.5, &pass).unwrap();
    assert_eq!(git(&c.dir, &["rev-parse", "staging"]), tip);
    assert_eq!(left(&c.common()).len(), 2);
    // the figure passed over is not counted as read, and its change stands unread
    assert_eq!(
        c.pass(72.6, &counted),
        "UNREAD 2 READ 3 NOTHING 0 CHECKED 0 LETGO 0 SMALL 0"
    );
    assert_eq!(
        c.pass(300.0, &counted),
        "UNREAD 0 READ 3 NOTHING 0 CHECKED 0 LETGO 0 SMALL 0"
    );
    assert!(count_line(c.dir.path())
        .stdout
        .contains(" READ 3 NOTHING 0"));
}

// Would catch a figure put off to a look that never comes, one that nobody could read filed as a task, a figure that had nothing to count filed
// as a miss (of S1309's freeze, 0 refusals while no check of a page ran were read as damage), and one asked about before its look's time.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_figure_nobody_could_read_ends_and_files_nothing() {
    let c = looked("by-hand-ends", &[by_hand("T1", true)], 3.0);
    assert_eq!(c.pass(3.1, &pass).unwrap(), "");
    c.pass(72.0, &take).unwrap();
    assert_eq!(
        c.pass(121.0, &counted),
        "UNREAD 1 READ 0 NOTHING 0 CHECKED 0 LETGO 0 SMALL 0"
    );
    c.pass(72.1, &pass).unwrap();
    let said = [
        answer("T1", "works", "early", &Value::Null),
        json!({"task": "T1", "rule": "SOME_RULE.one", "figure": "unbroken", "stands": "good"})
            .to_string(),
        answer("T1", "used", "nothing", &json!(0)),
    ];
    c.end(READ, 72.2, &said.join("\n"));
    assert!(!c.pass(72.3, &pass).unwrap().contains("change(s)"));
    let all = records(&c.dir);
    assert_eq!(stands(&all[0]), ["unread", "unread", "nothing"]);
    assert!(left(&c.common()).is_empty());
    assert_eq!(c.pass(600.0, &take).unwrap().lines().count(), 1);
    assert_eq!(records(&c.dir).len(), 1);
}

// A look at 72 hours at T1, whose command for `works` gives `n` and is `ongoing`, and T2, whose `works` is within its line; `used` gives 1, under 2.
fn commanded(tag: &str, n: &str) -> Clone {
    let mut c = Clone::plain(tag);
    let mut fine = trigger("T2");
    fine["figures"]["unbroken"] = json!({"target": "fine", "figure": "F ([0-9]+)", "above": 3});
    fine["figures"]["works"] = fine["figures"]["unbroken"].clone();
    fine["figures"]["used"] = fine["figures"]["unbroken"].clone();
    let mut one = trigger("T1");
    one["figures"]["used"]["by"] = json!(2);
    one["figures"]["unbroken"] = fine["figures"]["unbroken"].clone();
    c.dir = world(tag, &[one, fine]);
    let run = |target: &str| {
        Some(match target {
            "fine" => "F 1".to_owned(),
            "uses" => "N 1".to_owned(),
            _ => n.to_owned(),
        })
    };
    let by = |w: &World| {
        take(&World {
            tree: w.tree,
            common: w.common,
            now: w.now,
            before: None,
            run: &run,
            file: w.file,
        })
    };
    c.pass(72.0, &by).unwrap();
    c
}

// Would catch an agent started on a figure within its line, a miss filed with no check or one that the check let go, damage not put first, and
// a miss lost where the agent says nothing of it.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_command_s_miss_is_checked_before_it_is_filed() {
    let c = commanded("by-command", "N 9");
    assert!(left(&c.common()).is_empty());
    assert!(c.pass(72.1, &pass).unwrap().contains("1 change(s)"));
    let page = read_page(&c);
    assert!(!page.contains("### T2") && !page.contains("- `unbroken`"));
    let want = "- `works` (ongoing damage): CHECK IT: `make count SINCE=2026-12-01T00:00:00Z` gave 9.0 by `N ([0-9.]+)`, a miss being above 3.0; before the change it was 5";
    assert!(page.contains(want), "{page}");
    let mut stays: Value = serde_json::from_str(&answer("T1", "works", "far", &json!(8))).unwrap();
    stays["checks"] = json!({"count": "right"});
    let said = [stays.to_string(), answer("T1", "used", "chance", &json!(1))];
    c.end(READ, 72.2, &said.join("\n"));
    c.pass(72.3, &pass).unwrap();
    let row = records(&c.dir)[0].clone();
    assert_eq!(stands(&row), ["damage", "good", "chance"]);
    let works = &row["figures"]["works"];
    assert_eq!(
        (&works["value"], &works["counted"]),
        (&json!(9.0), &json!(8))
    );
    assert_eq!(
        (&works["checks"]["count"], &works["was"]),
        (&json!("right"), &json!("damage"))
    );
    let filed = left(&c.common());
    assert_eq!((filed.len(), filed[0].first), (1, true));
    assert!(filed[0].note.contains("is 9.0, above 3.0 its line (`make count SINCE=2026-12-01T00:00:00Z`; grep -c x in the log)"), "{}", filed[0].note);
    let damage = karo_text::names::lane_dir(&c.common()).join("looks-damage.jsonl");
    assert_eq!(std::fs::read_to_string(damage).unwrap().lines().count(), 1);
    assert_eq!(
        c.pass(72.4, &counted),
        "UNREAD 0 READ 2 NOTHING 0 CHECKED 2 LETGO 1 SMALL 0"
    );

    let c = commanded("by-command-passed-over", "none");
    c.pass(72.1, &pass).unwrap();
    assert!(read_page(&c).contains("gave no number that `N ([0-9.]+)` matches"));
    c.end(READ, 72.2, &answer("T1", "works", "missed", &json!(7)));
    c.pass(72.3, &pass).unwrap();
    assert_eq!(
        records(&c.dir)[0]["figures"]["used"]["checked"],
        "no answer"
    );
    let notes: Vec<String> = left(&c.common()).into_iter().map(|f| f.note).collect();
    assert_eq!(notes.len(), 2);
    assert!(notes
        .iter()
        .any(|n| n.contains("matches, and was counted as 7")));
    assert!(notes.iter().any(|n| n.contains("no agent checked it")));
}

// Would catch a miss lost where a later look within its line was taken before the agent came, or while it worked; and damage left to wait
// behind older looks.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_miss_is_checked_though_a_later_look_was_taken() {
    let mut c = Clone::held("by-command-overtaken");
    let words_only = by_hand("T0", false);
    c.dir = world_in(held("by-command-overtaken"), &[trigger("T1")]);
    let row = |mut t: Value, look: u64, utc: &str, works: &Value| {
        t["look"] = json!(look);
        t["start"] = json!("2026-12-01T00:00:00Z");
        t["utc"] = json!(utc);
        for name in FIGURES {
            t["figures"][name]["stands"] = json!("unjudged");
        }
        for (key, v) in works.as_object().unwrap() {
            t["figures"]["works"][key] = v.clone();
        }
        t.to_string()
    };
    let miss = json!({"stands": "damage", "checked": false, "value": 9});
    let all = [
        row(words_only, 2, "2026-12-01T02:00:00Z", &json!({})),
        row(trigger("T1"), 1, "2026-12-01T03:00:00Z", &miss),
        row(
            trigger("T1"),
            2,
            "2026-12-02T03:00:00Z",
            &json!({"stands": "good"}),
        ),
    ];
    put(
        &c.dir,
        "docs/process/SOME_RULE/measurements/looks.jsonl",
        &format!("{}\n", all.join("\n")),
    );
    git(&c.dir, &["add", "-A"]);
    git(&c.dir, &["commit", "-qm", "its records"]);
    git(&c.dir, &["update-ref", "refs/heads/staging", "HEAD"]);
    c.pass(72.1, &pass).unwrap();
    let about = kept::read(&c.common(), READ)["about"].clone();
    assert_eq!(
        (&about[0]["task"], &about[0]["look"]),
        (&json!("T1"), &json!(1))
    );
    assert_eq!(
        (about.as_array().unwrap().len(), &about[1]["task"]),
        (2, &json!("T0"))
    );
}

// Would catch a command's miss, or a command that gives no number, held for good by agents that never answer.
fn a_command_s_miss_is_filed_after_the_last_silent_agent() {
    let c = commanded("by-command-silent", "none");
    for n in 0..3 {
        let at = 72.1 + f64::from(n);
        c.pass(at, &pass).unwrap();
        c.end(READ, at + 0.1, "I could not.\n");
    }
    c.pass(75.0, &pass).unwrap();
    let marks: Vec<String> = left(&c.common()).into_iter().map(|f| f.mark).collect();
    assert_eq!(marks.len(), 3);
    for name in ["works", "used"] {
        assert!(marks.contains(&format!("look T1 SOME_RULE.one {name}")));
    }
    let notes: Vec<String> = left(&c.common()).into_iter().map(|f| f.note).collect();
    assert!(notes
        .iter()
        .any(|n| n.contains("and nobody could count it")));
    assert_eq!(records(&c.dir)[0]["figures"]["works"]["stands"], "unread");
    assert_eq!(c.pass(97.0, &pass).unwrap(), "");
}

// Would catch a silent agent asked again without end, and silence nobody hears of.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn agents_that_answer_nothing_are_filed_and_end_for_the_day() {
    let c = looked("by-hand-silent", &[by_hand("T1", false)], 72.0);
    for n in 0..3 {
        let at = 72.1 + f64::from(n);
        assert!(c.pass(at, &pass).unwrap().contains("1 change(s)"));
        assert!(left(&c.common()).is_empty());
        c.end(READ, at + 0.1, "I could not.\n");
    }
    let said = c.pass(75.0, &pass).unwrap();
    assert!(said.contains("were not read") && !said.contains("change(s)"));
    assert!(left(&c.common())[0].key.starts_with("figures unread"));
    assert_eq!(c.pass(76.0, &pass).unwrap(), "");
    assert!(c.pass(97.0, &pass).unwrap().contains("1 change(s)"));
    assert_eq!(kept::read(&c.common(), READ)["failures"], 3);
    a_command_s_miss_is_filed_after_the_last_silent_agent();
}

// Would catch an agent that judges a time without the load it was taken under, a miss of the load's filed as the change's, and one excused
// where the load had not moved.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn a_time_left_to_a_person_is_read_with_its_load() {
    let mut t = by_hand("T1", false);
    t["figures"]["works"]["clock"] = json!(true);
    let mut c = Clone::held("by-hand-load");
    c.dir = world("by-hand-load", &[t]);
    let at = c.common().join("karo-events/samples");
    std::fs::create_dir_all(&at).unwrap();
    let line = |(utc, cpu): (&str, u32)| {
        format!("{{\"utc\":\"{utc}\",\"own\":{{\"cpu_some\":[0,{cpu},0]}}}}\n")
    };
    let samples = [("2026-11-30T12:00:00Z", 6), ("2026-12-01T12:00:00Z", 36)];
    let samples: String = samples.into_iter().map(line).collect();
    std::fs::write(at.join("mem-samples.jsonl"), samples).unwrap();
    let read = |hours: f64| {
        c.pass(hours, &take).unwrap();
        c.pass(hours + 0.1, &pass).unwrap();
        let page = read_page(&c);
        let said = ["works", "unbroken"].map(|n| answer("T1", n, "cannottell", &json!(9)));
        c.end(READ, hours + 0.2, &said.join("\n"));
        c.pass(hours + 0.3, &pass).unwrap();
        (page, stands(records(&c.dir).last().unwrap()))
    };
    let (page, judged) = read(72.0);
    let load = "- `works`: the session: count works\n  - Its load: The machine before: work waited for a processor 6.0% of the time";
    assert!(page.contains(load), "{page}");
    assert_eq!(page.matches("Its load").count(), 1);
    assert_eq!(judged, ["cannottell", "unread", "unread"]);
    assert!(left(&c.common()).is_empty());
    let mut f = records(&c.dir)[0]["figures"]["works"].clone();
    assert!(excusable(&f));
    // the cap alone is a reason too, and the reader is told so
    let apart = json!({"load": {"times": 1.0, "cap_times": 0.7}});
    assert!(excusable(&apart) && !excusable(&json!({"load": {"times": 1.0, "cap_times": null}})));
    assert!(page.contains("a time beside which TWO POWER CAPS stands"));
    f["ongoing"] = json!(true);
    assert!(!excusable(&f));
}

// Would catch an agent not told what landed on the same rule since the look's change (S2233's look 2 counted 17 cases that S2543 had mended),
// one told of a change to another rule or of the change itself, a later change whose looks are over left out, and a title a page long.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
fn a_figure_left_to_a_person_is_read_with_the_later_changes_to_its_rule() {
    let mut c = Clone::held("by-hand-later");
    c.dir = world_in(held("by-hand-later"), &[by_hand("T1", false)]);
    let mut other = by_hand("T3", false);
    other["rule"] = json!("two");
    let wordy = format!("id: T2\ntitle: {}\n", "a".repeat(TITLE + 9));
    let row = json!({"task": "T4", "rule": "one", "look": 3, "start": "2026-12-01T05:00:00Z", "utc": "2026-12-03T05:00:00Z", "figures": {}});
    let mut own = by_hand("T1", false);
    own["look"] = json!(2);
    own["start"] = json!("2026-12-01T00:00:00Z");
    own["utc"] = json!("2026-12-04T00:00:00Z");
    own["figures"]["works"]["stands"] = json!("unjudged");
    put(&c.dir, "specs/open/T2.md", &wordy);
    put(
        &c.dir,
        "docs/process/SOME_RULE/measurements/looks.jsonl",
        &format!("{own}\n{row}\n"),
    );
    git(&c.dir, &["add", "-A"]);
    git(&c.dir, &["commit", "-qm", "its records"]);
    git(&c.dir, &["update-ref", "refs/heads/staging", "HEAD"]);
    landed_later(
        &c.dir,
        &[by_hand("T2", false), other],
        "2026-12-02T00:00:00Z",
    );
    c.pass(72.1, &pass).unwrap();
    let page = read_page(&c);
    let want = format!("Later changes to its rule:\n\n- T4, on `develop` since 2026-12-01T05:00:00Z: \n- T2, on `develop` since 2026-12-02T00:00:00Z: {}... (specs/open/T2.md)\n\nIts figures:\n\n- `works`", "a".repeat(TITLE));
    assert!(page.contains(&want), "{page}");
    assert!(page.contains("count from the time the last such change reached `develop`"));
}

// Would catch a page that could not be written told to an agent all the same, and a command's error left off the page.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at.
#[test]
// SLOW: a clone with its looks taken
fn a_page_not_written_is_said_and_an_error_stands_on_the_page() {
    let row = json!({"value": null, "figure": "N", "error": "boom", "target": "t"});
    assert!(asked(&row).contains("; its standard error is \"boom\""));
    let c = looked("by-hand-unwritten", &[by_hand("T1", true)], 72.0);
    let page = karo_text::names::lane_dir(&c.common()).join("looks-read.md");
    std::fs::create_dir_all(&page).unwrap();
    let said = c.pass(72.1, &pass).unwrap_err();
    assert!(said.contains("looks-read.md"), "{said}");
}
