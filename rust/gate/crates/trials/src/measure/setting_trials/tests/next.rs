// Which way a count of places goes next, by what builders waited, and the hours stood still that no side of a trial holds.

use std::fmt::Write as _;

use karo_os::iso::epoch;
use serde_json::{json, Value};

use super::super::next::{memory, value, waits, Memory, Waits};
use super::super::sheet::{Lines, Sheet};
use super::super::stood::{within, worked};
use super::settled::still;
use super::{figures, lines, log, sheet, World, DUE, LIST, SET};
use crate::measure::how_sure::known::Period;
use crate::measure::how_sure::stamp;
use crate::measure::how_sure::sums::Word;
use crate::measure::how_sure::Loss;

const LINES: Lines = Lines {
    middle: 1.0,
    share: 25.0,
    memory: 5.0,
    step: 3.0,
};
const STOOD: &str = "Look after: 4 hours (GUESS).\nLeft out: the hours stood still.\n";

// The sheet with the four rows of the next value, and the hours stood still left out.
fn asking() -> String {
    let row = |name: &str, n: &str| {
        format!("| {name} | names the next value | `make place-waits BEFORE=<before> AFTER=<after>` | {n} (GUESS) |\n")
    };
    let rows = row("the middle builder's minutes of waiting", "1")
        + &row("builders of a hundred that waited", "25")
        + &row("memory stall", "5%")
        + &row("places more or fewer at a time", "3");
    sheet("None.\n")
        .replace("| waits | explains", &format!("{rows}| waits | explains"))
        .replace("Look after: 4 hours (GUESS).\n", STOOD)
}

fn period(from: &str, to: &str) -> Period {
    (epoch(from), epoch(to))
}

fn write(w: &World, path: &str, text: &str) {
    let path = w.place.common.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A line of the event logs: `seconds` of `step` from `from`, by the builder of `tree` and `task`.
fn phase(tree: &str, task: &str, step: &str, from: &str, seconds: f64) -> Value {
    json!({"ev": "Phase", "step": step, "t0": from, "t1": stamp(epoch(from) + seconds), "clone": format!("/c/{tree}"), "task": task})
}

// The sampler's lines each minute of `over`, with `held` trees and the kills counted so far.
fn samples(over: Period, held: &str, kills: u64) -> String {
    let mut out = String::new();
    let mut at = over.0;
    while at < over.1 {
        let _ = writeln!(out, "{{\"utc\":\"{}\",\"oom_kill\":{kills},\"held\":[{held}],\"own\":{{\"cpu_some\":[0,9,0],\"io_full\":[0,1,0],\"mem_full\":[0,2.0,0]}}}}", stamp(at));
        at += 60.0;
    }
    out
}

// Catches a wait left out of its builder's sum, counted on the wrong side, or taken from a tool's tree, a light one or a measurement.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn each_builders_waits_are_summed_on_the_side_they_began_in() {
    let w = still("next-waits");
    let mut scratch = phase("b7", "S9", "slot-wait", "2026-12-20T13:00:00Z", 900.0);
    scratch["scratch"] = json!(true);
    let mut unnamed = phase("b8", "", "check", "2026-12-20T13:00:00Z", 5.0);
    unnamed["sid"] = json!("a-session");
    let all = [
        phase("b1", "S1", "slot-wait", "2026-12-20T11:59:00Z", 120.0),
        phase("b1", "S1", "slot-wait", "2026-12-20T13:00:00Z", 60.0),
        phase("b1", "S1", "slot-wait", "2026-12-20T13:10:00Z", 60.0),
        // the next builder of the same tree, that waited for nothing
        phase("b1", "S2", "build", "2026-12-20T14:00:00Z", 300.0),
        phase("b2", "S3", "slot-wait", "2026-12-20T14:00:00Z", 30.0),
        phase("check", "S4", "slot-wait", "2026-12-20T14:00:00Z", 900.0),
        phase("light1", "S5", "slot-wait", "2026-12-20T14:00:00Z", 900.0),
        phase("b3", "S6", "doc-build", "2026-12-20T14:00:00Z", 900.0),
        phase("b4", "S7", "slot-wait", "no time", 900.0),
        scratch,
        unnamed,
    ];
    let text: String = all.iter().fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    });
    write(
        &w,
        "karo-events/a.jsonl",
        &format!("{text}\"Phase\" \"build\" broken\n"),
    );
    let sides = [
        &[period("2026-12-20T08:00:00Z", SET)][..],
        &[period(SET, DUE)][..],
    ];
    let of = |builders, middle, over| Waits {
        builders,
        middle,
        over,
    };
    assert_eq!(
        waits(&w.place.common, sides),
        [of(1, 2.0, 1), of(4, 0.25, 1)]
    );
}

// Catches a count sent up though memory does not hold, down by a wait, or down while builders wait; and a side of a few taken for all.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
// ONE STEP: one table of cases, each judged the same way in one loop
#[expect(
    clippy::too_many_lines,
    reason = "one table of cases, asked in one loop"
)]
fn a_wait_sends_the_count_up_where_memory_holds_and_a_loss_with_no_wait_down() {
    let quiet = (Word::CannotTell, Loss::No);
    let same = figures(Word::CannotTell, quiet, quiet);
    let slower = figures(Word::CannotTell, quiet, (Word::CannotTell, Loss::Possible));
    let fewer = figures(Word::Worse, quiet, quiet);
    let of = |builders, middle, over| Waits {
        builders,
        middle,
        over,
    };
    let (none, middle, share) = (of(12, 0.2, 2), of(12, 1.1, 0), of(12, 0.0, 3));
    let calm = Some(Memory {
        stall: 0.5,
        kills: 0,
    });
    let stalled = Some(Memory {
        stall: 5.0,
        kills: 0,
    });
    let killed = Some(Memory {
        stall: 0.5,
        kills: 2,
    });
    for (moved, after, memory, figs, word, to, why) in [
        (
            (9.0, 12.0),
            middle,
            calm,
            &same,
            "UP",
            15.0,
            "memory holds. Now of 12 builders the middle one waited 1.1 minutes",
        ),
        (
            (9.0, 12.0),
            share,
            calm,
            &same,
            "UP",
            15.0,
            "3 (25 of a hundred) over a minute",
        ),
        (
            (9.0, 12.0),
            share,
            calm,
            &slower,
            "UP",
            15.0,
            "holds, though possibly longer minutes a compiled task, 1.0 to 1.0",
        ),
        (
            (9.0, 12.0),
            share,
            stalled,
            &same,
            "STAYS",
            12.0,
            "all work waited for it 5.0% of the time",
        ),
        (
            (9.0, 12.0),
            share,
            killed,
            &same,
            "STAYS",
            12.0,
            "with 2 kills",
        ),
        (
            (9.0, 12.0),
            share,
            None,
            &same,
            "STAYS",
            12.0,
            "is not on record",
        ),
        (
            (9.0, 12.0),
            none,
            calm,
            &same,
            "STAYS",
            12.0,
            "nothing got worse",
        ),
        (
            (9.0, 12.0),
            none,
            killed,
            &same,
            "STAYS",
            12.0,
            "nothing got worse",
        ),
        (
            (9.0, 12.0),
            none,
            calm,
            &fewer,
            "DOWN",
            9.0,
            "fewer tasks landed an hour, 1.0 to 1.0",
        ),
        (
            (12.0, 9.0),
            none,
            calm,
            &slower,
            "DOWN",
            6.0,
            "possibly longer minutes",
        ),
        (
            (4.0, 2.0),
            none,
            calm,
            &slower,
            "DOWN",
            1.0,
            "possibly longer minutes",
        ),
        (
            (9.0, 12.0),
            of(3, 5.0, 3),
            calm,
            &slower,
            "CANNOT SAY",
            12.0,
            "under 4 builders",
        ),
    ] {
        let next = value(&LINES, moved, [none, after], memory, figs);
        assert_eq!((&next["word"], &next["to"]), (&json!(word), &json!(to)));
        let said = next["said"].as_str().unwrap();
        assert!(said.contains(why), "{said}");
    }
}

// Catches a kill passed over, one counted where a container was made anew, and a memory nobody read taken for one at rest.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn memory_is_read_from_the_samplers_lines() {
    let w = still("next-memory");
    let side = [period(SET, DUE)];
    assert_eq!(memory(&w.place.common, &side), None);
    let at = |from: &str, to: &str, kills| samples(period(from, to), "\"S1\"", kills);
    let text = at(SET, "2026-12-20T13:00:00Z", 4)
        + &at("2026-12-20T13:00:00Z", "2026-12-20T14:00:00Z", 6)
        + &at("2026-12-20T14:00:00Z", DUE, 0);
    write(&w, "karo-events/samples/mem-samples.jsonl", &text);
    let want = Memory {
        stall: 2.0,
        kills: 2,
    };
    assert_eq!(memory(&w.place.common, &side), Some(want));
}

// Catches a stretch at work left out, one that stood still kept in, two that overlap counted twice, and a sampler that was off taken for idle builders.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn the_hours_that_stood_still_are_read_from_the_logs_and_by_hand() {
    let w = still("next-stood");
    let common = &w.place.common;
    let over = period(SET, DUE);
    assert!(within(common, &[], over).is_empty());
    let line = |event: &str, utc: &str| format!("{{\"utc\":\"{utc}\",\"event\":\"{event}\"}}\n");
    // a restart; a stop said twice; a stop never ended
    let lane = line("stop", "2026-12-20T12:10:00Z")
        + &line("start", "2026-12-20T12:10:01Z")
        + &line("start", "2026-12-20T12:11:00Z")
        + &line("knob", "2026-12-20T12:12:00Z")
        + "{\"event\":\"stop\"}\n"
        + &line("stop", "2026-12-20T13:00:00Z")
        + &line("stop", "2026-12-20T13:05:00Z")
        + &line("start", "2026-12-20T13:20:00Z")
        + &line("stop", "2026-12-20T15:50:00Z");
    write(&w, "karo-lane/lane.jsonl", &lane);
    // held but from 13:15 to 13:30 and 14:00 to 14:30, in which one task is handed in at 14:05; no sample at all from 14:40 to 15:00
    let at = |from: &str, to: &str, held| {
        samples(
            period(
                &format!("2026-12-20T{from}:00Z"),
                &format!("2026-12-20T{to}:00Z"),
            ),
            held,
            0,
        )
    };
    let text = at("12:00", "13:15", "\"S1\"")
        + &at("13:15", "13:30", "")
        + &at("13:30", "14:00", "\"S1\"")
        + &at("14:00", "14:30", "")
        + &at("14:30", "14:40", "\"S1\"")
        + &at("15:00", "16:00", "\"S1\"");
    write(&w, "karo-events/samples/mem-samples.jsonl", &text);
    write(
        &w,
        "builder-pool.log",
        "{\"utc\":\"2026-12-20T14:05:00Z\",\"event\":\"done\",\"tree\":\"/c/b1\"}\n",
    );
    let by_hand =
        json!({"event": "stood", "from": "2026-12-20T11:00:00Z", "to": "2026-12-20T12:05:00Z"});
    let outside =
        json!({"event": "stood", "from": "2026-12-20T17:00:00Z", "to": "2026-12-20T18:00:00Z"});
    let stood = within(common, &[by_hand, outside], over);
    let said: Vec<String> = stood
        .iter()
        .map(|p| super::super::look::hours(*p))
        .collect();
    assert_eq!(
        said,
        [
            "2026-12-20T12:00:00Z..2026-12-20T12:05:00Z",
            "2026-12-20T13:00:00Z..2026-12-20T13:30:00Z",
            "2026-12-20T14:05:00Z..2026-12-20T14:30:00Z",
            "2026-12-20T15:50:00Z..2026-12-20T16:00:00Z"
        ]
    );
    let left = worked(over, &stood);
    let minutes: Vec<f64> = left.iter().map(|p| (p.1 - p.0) / 60.0).collect();
    assert_eq!(minutes, [55.0, 35.0, 80.0]);
}

// A clone whose sheet of `places` names a next value, and its trial from 9 to 12 set at [`SET`].
fn trial(tag: &str) -> World {
    let w = World::new(tag);
    w.put(".settings/sheets/places.md", &asking());
    let list = w.read(LIST).replace("\"4\"", "\"9\"");
    w.put(LIST, &list);
    w.squeezed();
    w.set("places", "12", SET, "");
    waited(&w);
    w
}

// Six builders on each side of [`SET`], two of which waited after it, and memory at rest.
fn waited(w: &World) {
    let mut text = String::new();
    for n in 1..=6 {
        for from in ["2026-12-20T11:00:00Z", "2026-12-20T13:00:00Z"] {
            let long = if n < 3 && from > SET { 200.0 } else { 0.0 };
            let _ = writeln!(
                text,
                "{}",
                phase(&format!("b{n}"), "S1", "slot-wait", from, long)
            );
        }
    }
    write(w, "karo-events/a.jsonl", &text);
    let day = period("2026-12-20T07:00:00Z", "2026-12-20T18:00:00Z");
    write(
        w,
        "karo-events/samples/mem-samples.jsonl",
        &samples(day, "\"S1\"", 0),
    );
}

// Catches a look that names no way to go, says it to nobody, or is taken over hours that stood still.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn the_look_names_the_next_value_and_is_put_off_by_the_hours_stood_still() {
    let w = trial("next-look");
    let none = w.ask(
        SET,
        &[
            "stood",
            "--stood",
            "2026-12-20T10:00:00Z..2026-12-20T11:00:00Z",
        ],
    );
    assert_eq!(none.stderr, "trials: STOOD= needs WHY=, what stood still\n");
    let span = "2026-12-20T14:00:00Z..2026-12-20T15:00:00Z";
    let by_hand = ["stood", "--stood", span, "--why", "the clone was moved"];
    let said = w.ask("2026-12-20T15:10:00Z", &by_hand);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(
        w.ask(DUE, &["look"]).stdout,
        "places 9 to 12: put off to 2026-12-20T17:00:00Z\n"
    );
    assert!(w.kept().is_empty());
    let listed = w.ask(DUE, &["list"]).stdout;
    assert!(
        listed
            .contains("places 9 to 12, set 2026-12-20T12:00:00Z, looked at 2026-12-20T17:00:00Z\n"),
        "{listed}"
    );
    let said = w.ask("2026-12-20T17:00:00Z", &["look"]);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let line = &w.kept()[0];
    assert_eq!(line["stood"], json!([span]));
    assert_eq!(line["after"], "2026-12-20T12:30:00Z..2026-12-20T17:00:00Z");
    // 16 hand-ins in the 3.5 hours at work: the last is at 16:01, and the six from 14:00 to 15:00 are left out
    assert_eq!(line["figures"]["all"]["after"], 4.6);
    assert_eq!(
        (&line["next"]["word"], &line["next"]["to"]),
        (&json!("UP"), &json!(15.0))
    );
    let tell = line["tell"].as_str().unwrap();
    assert!(
        tell.starts_with("NEXT VALUE: UP to 15, for builders wait for a place and memory holds")
            && tell.contains("the trial of places 9 to 12"),
        "{tell}"
    );
    let listed = w.ask("2026-12-20T17:00:00Z", &["list"]).stdout;
    assert!(listed.contains("NEXT NAMED 1 NEXT MISSING 0: looks at a sheet that names a next value; 1 of them said up or down."), "{listed}");
    assert!(listed.contains(". NEXT VALUE: UP to 15"));
}

// Catches a look put off whose log cannot be written lost without a word.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_look_that_cannot_be_put_off_says_so() {
    // a clone with no repository: the trial's set is a row of the log
    let mut w = still("next-unwritable");
    w.place.common = w.place.tree.join(".git");
    w.put(".settings/sheets/places.md", &asking());
    let set = json!({"event": "set", "trial": format!("places@{SET}"), "setting": "places", "utc": SET, "from": "9", "to": "12", "look_at": DUE});
    karo_gate_core::ci::fixtures::put(
        &w.place.common,
        "karo-lane/trials.jsonl",
        &format!("{set}\n"),
    );
    let span = "2026-12-20T13:00:00Z..2026-12-23T00:00:00Z";
    let by_hand = ["stood", "--stood", span, "--why", "nobody was there"];
    assert_eq!(w.ask("2026-12-23T00:00:00Z", &by_hand).code, 0);
    let file = log(&w.place.common);
    let mut may = std::fs::metadata(&file).unwrap().permissions();
    may.set_readonly(true);
    std::fs::set_permissions(&file, may.clone()).unwrap();
    assert!(w
        .ask(DUE, &["look"])
        .stderr
        .starts_with("trials: places 9 to 12: "));
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "a file of the test's own"
    )]
    may.set_readonly(false);
    std::fs::set_permissions(&file, may).unwrap();
}

// Catches a look put off for ever.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_look_is_put_off_a_day_at_most() {
    let w = trial("next-day");
    let span = "2026-12-20T13:00:00Z..2026-12-23T00:00:00Z";
    let by_hand = ["stood", "--stood", span, "--why", "nobody was there"];
    assert_eq!(w.ask("2026-12-23T00:00:00Z", &by_hand).code, 0);
    let file = log(&w.place.common);
    // by three hours each time, those that stood still beyond the ones it was put off by: the first look, and the last before a day is over
    for look in [0, 7] {
        let now = epoch(DUE) + 10_800.0 * f64::from(look);
        let to = stamp(now + 10_800.0);
        assert_eq!(
            w.ask(&stamp(now), &["look"]).stdout,
            format!("places 9 to 12: put off to {to}\n")
        );
    }
    w.ask("2026-12-21T16:00:00Z", &["look"]);
    let line = &w.kept()[0];
    // half an hour is left of the later side, enough for a word
    assert_eq!(
        line["stood"],
        json!(["2026-12-20T13:00:00Z..2026-12-21T16:00:00Z"])
    );
    assert_eq!(
        lines(&file)
            .iter()
            .filter(|r| r["event"] == "later")
            .count(),
        2
    );
}

// Catches the command that answers for any hours saying another thing than the look, or passing over what it lacks.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn the_next_value_is_asked_of_any_hours() {
    let mut w = still("next-asked");
    w.place.common = w.place.tree.join(".git");
    waited(&w);
    let done = |h: u32| json!({"utc": stamp(epoch(SET) + 3600.0 * f64::from(h) - 7200.0), "event": "done", "tree": "b1"});
    write(
        &w,
        "builder-pool.log",
        &format!("{}\n{}\n", done(0), done(4)),
    );
    let list = w.read(LIST).replace("\"places\"", "\"compiler-places\"");
    let ask = |before: &str| {
        w.ask(
            DUE,
            &[
                "waits",
                "--before",
                before,
                "--after",
                "2026-12-20T12:30:00Z..2026-12-20T16:00:00Z",
            ],
        )
    };
    let before = "2026-12-20T08:00:00Z..2026-12-20T12:00:00Z";
    w.put(LIST, &list.replace("\"sheet\"", "\"general\""));
    w.put(".settings/sheets/general.md", &sheet("None.\n"));
    assert_eq!(
        ask(before).stderr,
        "trials: the sheet general names no next value\n"
    );
    w.put(LIST, &list);
    w.put(".settings/sheets/compiler-places.md", &asking());
    let said = ask(before);
    assert_eq!(said.stderr, "");
    // the setting stands at its default, and no set of it says from where
    assert!(
        said.stdout
            .starts_with("NEXT VALUE: UP to 7, for builders wait"),
        "{}",
        said.stdout
    );
    assert!(said.stdout.ends_with("\nNo hours stood still.\n"));
    let by_hand = [
        "stood",
        "--stood",
        "2026-12-20T09:00:00Z..2026-12-20T10:00:00Z",
        "--why",
        "a move",
    ];
    w.ask(DUE, &by_hand);
    assert!(ask(before).stdout.ends_with("\nLeft out, for the runner or the builders stood still: 2026-12-20T09:00:00Z..2026-12-20T10:00:00Z.\n"));
    assert_eq!(ask("then").code, 1);
}

// Catches a sheet with some of the four rows, whose look would name a value by lines nobody wrote.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
#[test]
fn a_sheet_gives_all_four_lines_of_the_next_value_or_none() {
    let read = Sheet::read(&asking()).unwrap();
    assert_eq!((read.next, read.leaves_out), (Some(LINES), true));
    let read = Sheet::read(&sheet("None.\n")).unwrap();
    assert_eq!((read.next, read.leaves_out), (None, false));
    for (from, to) in [("memory stall", "memory"), ("| 25 (", "| some (")] {
        let said = Sheet::read(&asking().replace(from, to)).unwrap_err();
        assert!(
            said.contains("that names the next value, with a number"),
            "{said}"
        );
    }
    let page = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../.settings/sheets/compiler-places.md"
    );
    let read = Sheet::read(&std::fs::read_to_string(page).unwrap()).unwrap();
    assert!(read.next.is_some() && read.leaves_out);
}

// Catches a next value reckoned from a setting that holds no number, and one of a setting set before that is not told.
// Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
// SLOW: a set writes its files, its commit and its trial, and the figures are read back from them
#[test]
fn the_next_value_is_asked_of_a_setting_that_was_set_and_refused_of_no_number() {
    // the git of this thread is answered from values from here on
    let _held = karo_gate_core::ci::fixtures::no_repo("next-asked-held");
    let w = World::new("next-asked");
    w.put(".settings/sheets/builders.md", &asking());
    w.set("builders", "8", SET, "");
    let spans = (period("2026-12-20T08:00:00Z", SET), period(SET, DUE));
    let ask = || super::super::look::asked(&w.place, "builders", spans);
    write(&w, "builder-pool.log", "");
    assert!(ask().unwrap().contains("NEXT VALUE"));
    w.put(super::RECORD, "");
    let row =
        json!({"takes": ["few", "many"], "default": "many", "sets": "how many", "place": "sheet"});
    w.put(LIST, &json!({"builders": row}).to_string());
    assert_eq!(ask().unwrap_err(), "builders is no number");
}
