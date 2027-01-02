// The rule on a task said to go first, on a scratch clone whose feature 494 holds four boxes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::read;
use super::{answer, asked, claimed, gained, lacking, put_by, puts, rule, waits};
use crate::guards::escalation_hooks::builds::matched;
use crate::guards::escalation_hooks::{judge, owed};
use karo_hooks::protocol::{Answer, Event};
use karo_lane::pool_hold::{self, run};
use karo_lane::quiet_job;
use karo_os::session::Session;
use karo_text::builder_pool::{self, Tree};
use karo_text::names::POOL_LOG;

const SAID: &str = "**Slow hooks (494 T01):** the first try failed. It's still first in line.";

fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-first-{tag}"));
    let at = d.canonicalize().unwrap();
    std::fs::create_dir_all(at.join(".git")).unwrap();
    karo_os::testkit::tasks::put(
        &at.join("specs/open/features/494-x"),
        "- [ ] T01 one\n- [x] T02 two\n- [ ] T03 [blocking] three\n- [ ] T04 four\n",
    );
    karo_text::env::set(
        karo_os::session::PROC_ENV,
        at.join("proc").display().to_string(),
    );
    d.hold(at)
}

// What the rule says of the final message `last`, the GM having written `gm` in the turn and `tasks` running.
fn stop(d: &Path, gm: &str, last: &str, tasks: &Value) -> String {
    let e = event(d, gm, last, tasks);
    rule(&[], &read(&[]), &e, &Session::from_input(&e.input), d).unwrap_or_default()
}

fn event(d: &Path, gm: &str, last: &str, tasks: &Value) -> Event {
    let path = d.join("tr.jsonl");
    let row = json!({"type": "user", "origin": {"kind": "human"}, "timestamp": "2027-01-01T10:00:00Z", "message": {"content": gm}});
    std::fs::write(&path, format!("{row}\n")).unwrap();
    Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "transcript_path": path, "last_assistant_message": last, "background_tasks": tasks}),
    }
}

// Catches a session's word that a task is first standing while no list holds it, as of 502 T44 on 2026-12-22, and a filed task that the GM
// asked for by its id left off the list with nothing said; the rule left out of what a Stop asks.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: a whole Stop over a clone, whose task lines are read by git
#[test]
fn a_stop_is_held_over_a_task_no_list_holds() {
    let d = world("said");
    let e = event(&d, "Please do 494 T04 now.", SAID, &json!([]));
    let got = judge(&e, &Session::from_input(&e.input), &d);
    assert!(matches!(got[..], [Answer::Refuse(_)]), "{got:?}");
    let got = format!("{got:?}");
    for words in [
        "SAID TO GO FIRST",
        "494 T01: It's still first in line.",
        "make prioritize T=T01 F=494",
        "494 T04: the GM: Please do 494 T04 now.",
        "make prioritize T=T04 F=494",
    ] {
        assert!(got.contains(words), "{words}: {got}");
    }
}

// Catches a hold over a listed task, and an escape that does not pass the tasks it was given for, or passes others.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: four Stops over a clone, whose task lines are read by git
#[test]
fn a_listed_task_or_the_escape_passes() {
    let d = world("escape");
    let quiet = |last: &str| stop(&d, "how is it?", last, &json!([]));
    assert!(!quiet(SAID).is_empty());
    let args = ["stop-pass", &d.to_string_lossy(), "first", "he put it off"];
    assert_eq!(owed::cli(&args.map(str::to_owned)).unwrap().code, 0);
    assert_eq!(quiet(SAID), "");
    assert!(!quiet("494 T04 goes first.").is_empty());
    run::write_priority(&d.join(".git"), &["494 T04".to_owned()], "u").unwrap();
    assert_eq!(quiet("494 T04 goes first."), "");
    assert_eq!(quiet("All is well."), "");
}

// Catches a hold while the session's own run is putting the task on the list, and a pass by a run that lists another task or none.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_run_passes_the_tasks_it_names() {
    let d = world("puts");
    let common = d.join(".git");
    let by = |command: &str, id: &str| {
        let tasks = json!([{"id": "b1", "type": "shell", "command": command}]);
        put_by(&puts(&event(&d, "q", SAID, &tasks), &common), id)
    };
    let one = "make prioritize T=T01 F=494";
    assert_eq!(["T01", "", "T0"].map(|id| by(one, id)), [true, true, false]);
    assert!(!by("make quick T=T01", "T01"));
    for (filing, passes) in [("TITLE=x", false), ("TITLE=x PRIORITY=first", true)] {
        let run = format!("make task-add {filing}");
        assert_eq!((by(&run, "T01"), by(&run, "")), (false, passes), "{run}");
    }
    let script = d.join("put.sh");
    let text = "for t in T01 T04; do make -s prioritize T=$t F=494; done\n";
    std::fs::write(&script, text).unwrap();
    let script = script.to_string_lossy();
    assert!(by(&format!("bash {script}"), "T04"));
    assert!(!by("make quick", "T01"));
    let job = ["karo-gate", quiet_job::FLAG, "j", &script].join("\0");
    std::fs::create_dir_all(d.join("proc/7")).unwrap();
    std::fs::write(d.join("proc/7/cmdline"), job).unwrap();
    quiet_job::write(&common, "j", "list T01", 7).unwrap();
    assert!(by("make quick", "T01"));
}

// Catches a claim by words alone passed on a name listed before the turn, put on a run list or taken off, and one held though its name was
// put on in the turn.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn a_name_put_on_in_the_turn_is_told_from_an_older_one() {
    let d = world("gained");
    let common = d.join(".git");
    let listed = ["494 T01".to_owned()];
    let after = |rows: &[(&str, &str, Value)]| {
        let row = |(utc, list, was): &(&str, &str, Value)| json!({"utc": format!("2027-01-01T{utc}Z"), "event": "priority", "list": list, "was": was});
        let mut log: String = rows.iter().map(|r| format!("{}\n", row(r))).collect();
        log.push_str("{\"utc\":\"2027-01-01T10:09:00Z\",\"event\":\"take\"}\n");
        std::fs::write(common.join(POOL_LOG), log).unwrap();
        gained(&common, &listed, "2027-01-01T10:00:00")
    };
    let without = ("10:01:00", "standing", json!([]));
    assert!(after(&[without.clone()]));
    assert!(after(&[
        without,
        ("10:02:00", "standing", json!(["494 T01"]))
    ]));
    assert!(!after(&[("09:59:00", "standing", json!([]))]));
    assert!(!after(&[("10:01:00", "run", json!([]))]));
    assert!(!after(&[(
        "10:01:00",
        "standing",
        json!(["494 T01", "494 T04"])
    )]));
}

// Catches a claim by words alone passed in silence, and a task the GM put off told to be put on the list, which lifts its hold.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: a whole Stop over a clone
#[test]
fn what_each_lacking_task_is_answered_with() {
    let d = world("answer");
    let said = stop(
        &d,
        "q",
        "The memory fix is still first in line.",
        &json!([]),
    );
    for words in [
        "\n  The memory fix is still first in line.",
        "find the task those words mean",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
    let common = d.join(".git");
    pool_hold::set(&common, &["494 T01".to_owned()], "the GM put it off", "u").unwrap();
    let off = pool_hold::read(&common);
    let held = answer(&off, "494 T01");
    assert!(held.contains("on hold (the GM put it off): say so"));
    assert_eq!(answer(&off, "494 T04"), "  make prioritize T=T04 F=494");
}

// Catches a hold over a task that needs no place: closed, unknown, blocking, or in a builder's tree.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: a clone's task lines are read by git
#[test]
fn a_task_that_needs_no_place_waits_for_none() {
    let d = world("needs-none");
    let common = d.join(".git");
    let of = |id: &str| waits(&common, &d, &format!("494 {id}"));
    let all = ["T01", "T02", "T03", "T04", "T09"];
    assert_eq!(all.map(of), [true, false, false, true, false]);
    let held = Tree {
        tree: d.join("b1"),
        feature: "494-x".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    builder_pool::write(&common, &[held]).unwrap();
    assert!(!of("T01"));
}

// Catches a task named twice said twice, and a listed or waiting-for-nothing one said at all.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
#[test]
fn each_lacking_task_is_named_once() {
    let named = claimed("S1, S2 and S3 go first. S1 goes first.");
    let listed = ["standalone S2".to_owned()];
    let got = lacking(named, &listed, &|n| n != "standalone S3");
    let names: Vec<String> = got.into_iter().map(|(n, _)| n).collect();
    assert_eq!(names, ["standalone S1"]);
}

// Catches a claim read from words that deny it, quote it or file it, and one missed in the forms the session used, by words alone too.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: it builds most patterns of the rule
#[test]
fn what_is_read_as_a_claim() {
    let names = |t: &str| -> Vec<String> { claimed(t).into_iter().map(|(n, _)| n).collect() };
    assert_eq!(
        names("The two fixes, S1527 and 535's T08, are now first in line."),
        ["standalone S1527", "535 T08"]
    );
    assert_eq!(
        names("The task is S3423, not S3422. I\u{2019}m moving it to the front of the queue."),
        ["standalone S3423"]
    );
    for text in [
        "S12 is done.\nIt's first in line.",
        "- **Memory fix:** still being filed, and still first in line.",
        "Once that passes, it gets the next free builder.",
        "The memory work is first in line.",
        "S12 is done. The memory fix goes first.",
        "The compiler change is now at the front of the queue.",
        "It's still first in line, but it hasn't been filed yet.",
        "I'm moving the slow hooks to the front of the queue.",
    ] {
        assert_eq!(names(text), [""], "{text}");
    }
    assert_eq!(
        names("S12 isn't landed yet, but it's first in line."),
        ["standalone S12"]
    );
    for text in [
        "S2451 isn't first in line yet.",
        "If S2451 lands, S9 goes first.",
        "> S12 goes first.",
        "`S12 goes first`",
        "S12 is done. I'm filing its fix, and it's at the front of the queue.",
        "S12 is done. The disk goes first.",
        "S12 is done.",
        "At that rate the features go first.",
        "The fifth task is the first real run.",
    ] {
        assert_eq!(names(text), [""; 0], "{text}");
    }
}

// Catches a question about a task, or a word that puts it off, read as the GM's asking for it; and his asking lost to such a word said of
// something else.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: it builds most patterns of the rule
#[test]
fn what_is_read_as_the_gm_s_asking() {
    let names = |t: &str| -> Vec<String> { asked(t).into_iter().map(|(n, _)| n).collect() };
    assert_eq!(
        names("-> please do S2117\nYou can do S2198 now instead of waiting, right?"),
        ["standalone S2117", "standalone S2198"]
    );
    for text in [
        "prioritize 535 T08",
        "535 T08 must come first.",
        "535 T08 is top priority",
        "Put 535 T08 at the front of the queue.",
        "535's T08 crucially must happen and should be prioritized.",
        "We can't keep waiting on this, 535 T08 must come first.",
        "535 T08 must come first, stop putting other things ahead of it.",
        "535 T08 needs to be done first, not S13.",
        "We can't hold 535 T08 back any longer, it must come first.",
        "535 T08 is urgent.",
        "535 T08 takes priority.",
        "535 T08 has priority.",
        "Bump 535 T08 up.",
        "535 T08 before anything else.",
        "535 T08 can't wait.",
        "Because of that, 535 T08, must come first.",
    ] {
        assert_eq!(names(text), ["535 T08"], "{text}");
    }
    assert_eq!(
        names("S12, S13 and S14 must come first, and please do S15, S16."),
        ["S12", "S13", "S14", "S15", "S16"].map(|id| format!("standalone {id}"))
    );
    for text in [
        "Why did you start S12?",
        "Don't start S12.",
        "Do S12 after the move.",
        "Put S12 on hold now.",
        "Move S12 to the bottom, it's no priority now.",
        "S12 is not urgent.",
        "S12 can wait, the disk must come first.",
        "S3462 is specifically a doc task",
    ] {
        assert_eq!(names(text), [""; 0], "{text}");
    }
}

// Each branch of each pattern still matches through its word check.
// Asserts BUILDER_SCHEDULING_POLICY.priority_asked.
// SLOW: it builds each pattern of the rule
#[test]
fn each_branch_passes_its_word_check() {
    matched(&super::ID, &["502 T44", "F502.T44", "S12"]);
    matched(
        &super::CLAIM,
        &[
            "First in line",
            "at the top of your list",
            "to the head of the line",
            "going first",
            "gets the next free builder",
        ],
    );
    matched(
        &super::PUT,
        &[
            "I've put it at the front of the queue",
            "they're now first in the queue",
            "still first in line",
            "goes to the next free code builder",
        ],
    );
    matched(&super::FILED, &["Filing it"]);
    matched(&super::ASK, &["prioritise S12", "start the task 502 T44"]);
    matched(
        &super::URGE,
        &[
            "S12 must come first",
            "S12 goes first",
            "top priority for S12",
            "S12 ASAP",
            "S12 right away",
            "next: S12 next",
            "has priority",
            "urgently",
            "bump it up",
            "above all",
            "cannot wait",
        ],
    );
    matched(
        &super::THING,
        &[
            "The fix has been moved to the front of the queue",
            "the hook slowdown gets the next free place",
            "this job will go first",
        ],
    );
}
