use std::fmt::Write as _;

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{cli, cli_in, Reply};
use crate::passed_over::past::{name_of, Asks, Past};

const SINCE: &str = "2027-01-01T00:00:00Z";
const UNTIL: &str = "2027-01-01T02:00:00Z";

// The file of the task `n`: from 900 on one of feature 502, whose line alone can wait a day after a landing.
fn file(n: u32) -> String {
    match n {
        900..1000 => format!("features/502-a/tasks/F502.T{n}"),
        _ => format!("standalone-tasks/S{n}"),
    }
}

// The open tasks of the stretch, each its number and its `waits-on:`.
struct Open(Vec<(u32, &'static str)>);

impl Asks for Open {
    fn git(&self, args: &[&str]) -> Option<String> {
        match args[0] {
            "rev-list" => Some("c1\n".to_owned()),
            "ls-tree" => Some(self.0.iter().fold(String::new(), |mut all, (n, _)| {
                let _ = writeln!(all, "100644 blob {n:040}\tspecs/open/{}.md", file(*n));
                all
            })),
            _ => Some(String::new()),
        }
    }
    fn batch(&self, names: String) -> Option<Vec<u8>> {
        let text = |id: &str| {
            let (n, waits) = self.0.iter().find(|(n, _)| id == format!("{n:040}"))?;
            let (on, title) = match waits.strip_prefix('(') {
                Some(_) => (String::new(), format!("a task {waits}")),
                _ if waits.contains("(waits: ") => (String::new(), (*waits).to_owned()),
                None if waits.is_empty() => (String::new(), "a task".to_owned()),
                None => (format!("waits-on: {waits}\n"), "a task".to_owned()),
            };
            let id = file(*n).rsplit('/').next()?.to_owned();
            Some(format!("---\nid: {id}\ntitle: {title}\n{on}---\n"))
        };
        let said = names.lines().filter_map(|id| Some((id, text(id)?)));
        Some(
            said.fold(String::new(), |mut all, (id, t)| {
                let _ = writeln!(all, "{id} blob {}\n{t}", t.len());
                all
            })
            .into_bytes(),
        )
    }
}

fn at(time: &str) -> String {
    format!("2027-01-01T{time}:00Z")
}

fn early(task: u32, until: &str, after: &str, why: &str) -> Value {
    json!({"utc": "2026-12-31T23:00:00Z", "event": "move", "move": "run-early", "task": format!("standalone S{task}"), "until": until, "after": after, "why": why})
}

fn brief(time: &str, task: &str) -> Value {
    json!({"utc": at(time), "event": "brief", "tree": format!("/b{task}"), "detail": format!("standalone {task}")})
}

fn row(time: &str, shown: Option<usize>, tasks: &[u32]) -> Value {
    let tasks: Vec<String> = tasks
        .iter()
        .map(|n| name_of(file(*n).rsplit('/').next().unwrap()))
        .collect();
    json!({"utc": at(time), "shown": shown, "tasks": tasks, "held": [], "paused": false})
}

fn lines(rows: &[Value]) -> String {
    rows.iter().fold(String::new(), |mut all, r| {
        let _ = writeln!(all, "{r}");
        all
    })
}

// The report over `open` with the pool's log, the lane's moves and the log of the line.
fn told(open: &[(u32, &'static str)], pool: &[Value], lane: &[Value], shown: &[Value]) -> String {
    let dir = TempDir::new("queued-shown");
    let lane_dir = karo_text::names::lane_dir(dir.path());
    std::fs::create_dir_all(&lane_dir).unwrap();
    std::fs::write(dir.path().join("builder-pool.log"), lines(pool)).unwrap();
    std::fs::write(lane_dir.join("lane.jsonl"), lines(lane)).unwrap();
    std::fs::write(lane_dir.join("queued-shown.jsonl"), lines(shown)).unwrap();
    let Reply {
        stdout,
        stderr,
        code,
    } = cli_in(dir.path(), (SINCE, UNTIL), UNTIL, &Open(open.to_vec()));
    assert_eq!((stderr.as_str(), code), ("", 0));
    stdout
}

fn number(told: &str) -> &str {
    told.trim_end().lines().last().unwrap()
}

// Would catch: a task held off to a date, for a number of runs or for the GM's word taken as able to start, or one behind such a task; and
// the figure given by the task and not by the minute.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_that_waits_for_a_date_or_runs_counts_and_so_does_one_behind_it() {
    let pool = [brief("00:30", "S9")];
    let date = early(
        1,
        "2027-01-05T00:00:00Z",
        "",
        "ten runs are asked, none yet",
    );
    let out = told(
        &[(1, "")],
        &pool,
        std::slice::from_ref(&date),
        &[row("00:00", Some(1), &[1])],
    );
    assert_eq!(number(&out), "NUMBER 60.0 WORK 1", "{out}");
    let held_2 =
        out.contains("1 queued; standalone S1: held off until 2027-01-05T00:00:00Z (ten runs");
    assert!(held_2, "{out}");
    let out = told(
        &[(1, ""), (2, "S1")],
        &pool,
        &[date],
        &[row("01:00", Some(1), &[2]), row("01:30", Some(0), &[])],
    );
    assert_eq!(number(&out), "NUMBER 30.0 WORK 1", "{out}");
    let held_3 = out.contains("standalone S2: behind standalone S1: held off");
    assert!(held_3, "{out}");
    let held_4 = out.contains("00:00Z to 2027-01-01T01:00:00Z: not known");
    assert!(held_4, "{out}");
    let word = early(1, "", "", "the GM has not said that it may be");
    let out = told(&[(1, "")], &[], &[word], &[row("00:00", Some(1), &[1])]);
    let held_5 = out.contains("the GM's word") && out.ends_with("NUMBER 60.0 WORK 0\n");
    assert!(held_5, "{out}");
    // the bound of a move that names nothing ends by itself, four hours on
    let bound = early(1, "", "", "no room");
    let out = told(&[(1, "")], &[], &[bound], &[row("00:00", Some(1), &[1])]);
    assert!(out.contains("held off until 2027-01-01T03:00:00Z"), "{out}");
}

// Would catch: what the GM wants to see counted against the line - a task behind one at work, or behind one free itself - and a hold that a
// brief shows to have held nothing.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_behind_one_under_way_does_not_count() {
    let open = [(1, ""), (2, "S1"), (3, "S2"), (4, ""), (5, "S9")];
    let lane = [
        early(3, "", "standalone S1", "until S1 lands"),
        early(4, "2027-01-05T00:00:00Z", "", "data"),
    ];
    let pool = [brief("00:00", "S1"), brief("01:59", "S4")];
    let shown = [
        row("00:00", Some(4), &[2, 3, 4, 5]),
        row("01:59", Some(3), &[2, 3, 5]),
    ];
    let out = told(&open, &pool, &lane, &shown);
    assert_eq!(number(&out), "NUMBER 0.0 WORK 2", "{out}");
}

// Would catch: the stop the GM's line of 2026-12-30 counted made good by a task named in it, open, closed or unknown; one whose words say no
// wait read as good; and a wait on a landing alone, or for a date gone by, counted (S3800).
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_stop_that_names_a_task_is_judged_by_its_words() {
    let runs = "process-format and fix-reader have run 0 times each on Sonnet, ten each are asked";
    let of = |after: &str, why: &str| {
        let open = [(1, ""), (3, "")];
        let shown = [row("00:00", Some(2), &[1, 3])];
        told(&open, &[], &[early(1, "", after, why)], &shown)
    };
    for after in ["standalone S2", "standalone S3"] {
        let out = of(after, runs);
        assert_eq!(number(&out), "NUMBER 60.0 WORK 0", "{out}");
        let held = out.contains("standalone S1: held off until its words are met (process-format");
        assert!(held, "{out}");
    }
    let out = of("standalone S3", "until S3 lands");
    assert_eq!(number(&out), "NUMBER 0.0 WORK 0", "{out}");
    let out = of(
        "standalone S3",
        "not before 2027-01-01T01:00Z, until S3 lands",
    );
    assert_eq!(number(&out), "NUMBER 30.0 WORK 0", "{out}");
    let out = of(
        "standalone S3",
        "S3 is not on develop, not before 2027-01-01T01:00Z",
    );
    assert!(out.contains("60.0 minutes: held off by"), "{out}");
    for why in ["", "needs an Opus builder"] {
        let out = of("standalone S3", why);
        assert!(out.contains("120.0 of 120.0 minutes not known"), "{out}");
        let held = out.contains("standalone S1: its stopped builder's words tell no wait");
        assert!(held, "{out}");
    }
}

// Would catch: the seconds the line takes to be drawn again in the number, tasks that start one after another summed into one long stretch, or
// a line that never moves on left out of it (S3800).
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_short_lag_is_told_apart_and_a_long_one_counts() {
    let pool = [
        brief("00:10", "S1"),
        brief("00:12", "S2"),
        brief("00:13", "S4"),
    ];
    let open = [(1, ""), (2, ""), (3, ""), (4, "")];
    let shown = [
        row("00:00", Some(3), &[1, 2, 3]),
        row("00:12", Some(2), &[2, 3]),
        row("00:13", Some(1), &[3]),
    ];
    let out = told(&open, &pool, &[], &shown);
    assert_eq!(number(&out), "NUMBER 0.0 WORK 3", "{out}");
    let held = out.contains("3.0 minutes: the line was seconds behind a start");
    assert!(held, "{out}");
    assert!(out.contains("0.0 of 120.0 minutes not known"), "{out}");
    let long = [row("00:00", Some(1), &[1]), row("01:10", Some(0), &[])];
    let out = told(&open, &pool, &[], &long);
    assert_eq!(number(&out), "NUMBER 30.0 WORK 3", "{out}");
    let held_2 = out.contains("60.0 minutes: the line was out of date");
    assert!(held_2, "{out}");
}

// Would catch: a line kept after its task started read as right.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_line_kept_after_its_task_started_or_was_handed_in_is_out_of_date() {
    let done =
        json!({"utc": at("01:00"), "event": "done", "tree": "/bS1", "detail": "standalone S1"});
    let pool = [brief("00:30", "S1"), done];
    let out = told(
        &[(1, "")],
        &pool,
        &[],
        &[row("00:00", Some(1), &[1]), row("01:10", Some(0), &[])],
    );
    assert_eq!(number(&out), "NUMBER 20.0 WORK 1", "{out}");
    let held = out.contains("40.0 minutes: the line was out of date");
    assert!(held, "{out}");
}

// Would catch: a count bettered by leaving out what the GM wants to see, or by other words on the line.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_missing_task_and_a_count_gone_from_the_line_are_told_apart() {
    let set = |time: &str, what: &str, names: &str| json!({"utc": at(time), "event": "designated", "what": what, "detail": names});
    let pool = [
        set(
            "00:00",
            "set",
            "standalone S1, standalone S2, standalone S3",
        ),
        brief("00:00", "S1"),
        set("01:30", "ended", ""),
    ];
    let mut gone = row("01:00", None, &[3]);
    gone["said"] = json!("1 / 6 builders, more wait");
    let open = [(1, ""), (2, "S1"), (3, "")];
    let out = told(&open, &pool, &[], &[row("00:00", Some(1), &[3]), gone]);
    assert!(out.contains("able to start: standalone S2\n"), "{out}");
    let held = out.contains("90.0 minutes: a designated task behind");
    assert!(held, "{out}");
    let held_2 = out.contains("60.0 minutes: tasks were counted and the line showed no count");
    assert!(held_2, "{out}");
    let held_3 = out.contains("its words `1 / 6 builders, more wait`");
    assert!(held_3, "{out}");
    // nothing was wrong with the tasks counted, so those minutes are not known, never good
    assert!(out.contains("60.0 of 120.0 minutes not known"), "{out}");
}

// Would catch: a cause laid to another, or a wait told in words alone, or one behind it, left out of the number.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_cause_has_its_minutes() {
    let mut held = row("00:00", Some(1), &[1]);
    held["held"] = json!(["standalone S1"]);
    let mut paused = row("00:30", Some(1), &[1]);
    paused["paused"] = json!(true);
    let open = [
        (1, ""),
        (2, "(waits: 2027-01-03T00:00Z)"),
        (3, "(waits: ten marked tasks finished)"),
        (4, "S3"),
        (5, "F532"),
        (6, ""),
    ];
    let shown = [
        held,
        paused,
        row("01:00", Some(1), &[2]),
        row("01:30", Some(4), &[3, 4, 5]),
    ];
    let out = told(&open, &[], &[], &shown);
    for said in [
        "30.0 minutes: a hold",
        "30.0 minutes: the pool's pause alone",
        "30.0 minutes: the time its own line gives",
        "30.0 minutes: a wait its line gives in words alone",
        "30.0 minutes: not known whether",
        "standalone S4: behind standalone S3: a wait its line gives in words alone",
        "1 unnamed: the log does not name them",
        "150.0 task-minutes in 120.0 minutes, 90.0 of them by more than the pool's pause",
        "NUMBER 60.0 WORK 0",
        "0.0 of 120.0 minutes not known",
    ] {
        assert!(out.contains(said), "{said}: {out}");
    }
}

// Would catch: a stretch with no record read as good.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn no_record_is_not_known_and_gives_no_number() {
    let out = told(&[(1, "")], &[], &[], &[]);
    assert!(out.contains("to 2027-01-01T02:00:00Z: not known"), "{out}");
    let held = out.ends_with("no number: no minute of it is known\n");
    assert!(held, "{out}");
}

// Would catch: the line the GM saw on 2026-12-30 missed, where a task its builder had held off till 2027-01-05 stood in the count.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn before_the_log_the_count_is_worked_out_by_the_fault_it_had() {
    let dir = TempDir::new("queued-past");
    let lane_dir = karo_text::names::lane_dir(dir.path());
    std::fs::create_dir_all(&lane_dir).unwrap();
    let set = json!({"utc": "2026-12-28T16:36:37Z", "event": "designated", "what": "set", "detail": "standalone S2630, standalone S7"});
    let lift = json!({"utc": "2026-12-31T03:08:21Z", "event": "hold-lifted", "names": ["standalone S2630"]});
    std::fs::write(dir.path().join("builder-pool.log"), lines(&[set, lift])).unwrap();
    let mut held = early(2630, "2027-01-05T16:00:00Z", "", "ten runs each are asked");
    held["utc"] = json!("2026-12-29T16:16:20Z");
    std::fs::write(lane_dir.join("lane.jsonl"), lines(&[held])).unwrap();
    let asked = ("2026-12-30T15:35:20Z", "2026-12-30T17:35:20Z");
    let out = cli_in(
        dir.path(),
        asked,
        UNTIL,
        &Open(vec![(2630, ""), (7, "S2630")]),
    )
    .stdout;
    let held_2 = out.contains("worked out again, not read; standalone S2630: held off");
    assert!(held_2, "{out}");
    let held_3 = out.contains("a hold lifted since may") && !out.contains("S7");
    assert!(held_3, "{out}");
    assert!(out.contains("60.0 of 120.0 minutes not known"), "{out}");
    assert!(out.contains("60.0 minutes worked out again"), "{out}");
    assert_eq!(number(&out), "NUMBER 60.0 WORK 0");
}

struct Silent;

impl Asks for Silent {
    fn git(&self, _: &[&str]) -> Option<String> {
        None
    }
    fn batch(&self, _: String) -> Option<Vec<u8>> {
        None
    }
}

// Would catch: a log or a history that cannot be read giving a number all the same.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_cannot_be_read_is_refused() {
    let dir = TempDir::new("queued-refused");
    let why = |r: Reply| (r.code, r.stderr);
    assert!(why(cli(dir.path(), ("soon", ""), UNTIL))
        .1
        .contains("no stretch of time"));
    let asked = (SINCE, "");
    let (code, said) = why(cli(dir.path(), asked, UNTIL));
    let held = code == 2 && said.contains("builder-pool.log could not be read");
    assert!(held, "{said}");
    let lane_dir = karo_text::names::lane_dir(dir.path());
    std::fs::create_dir_all(&lane_dir).unwrap();
    std::fs::write(dir.path().join("builder-pool.log"), "").unwrap();
    std::fs::write(lane_dir.join("lane.jsonl"), "").unwrap();
    let (_, said) = why(cli_in(dir.path(), asked, UNTIL, &Silent));
    let held_2 = said.contains("refs/heads/staging could not be read");
    assert!(held_2, "{said}");
    assert!(Silent.batch(String::new()).is_none());
}

// Would catch: a count nobody could judge read as a good one: none of its tasks named by the log, or no number on the line.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_count_that_cannot_be_judged_gives_no_number() {
    for shown in [row("00:00", None, &[3]), row("00:00", Some(2), &[])] {
        let out = told(&[(3, "")], &[], &[], &[shown]);
        assert!(out.contains("120.0 of 120.0 minutes not known"), "{out}");
        let held = out.ends_with("no number: no minute of it is known\n");
        assert!(held, "{out}");
    }
}

// Would catch: the number bettered by another word beside the count, or by taking the count off the line, with the same tasks in it (S3782).
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn another_word_beside_the_count_changes_no_number() {
    let date = early(1, "2027-01-05T00:00:00Z", "", "data");
    let last = |words: &str, shown: Option<usize>| {
        let mut all = [row("00:00", shown, &[1]), row("01:00", shown, &[2])];
        for r in &mut all {
            r["said"] = json!(words);
        }
        let open = [(1, ""), (2, "")];
        let out = told(&open, &[], std::slice::from_ref(&date), &all);
        number(&out).to_owned()
    };
    assert_eq!(last("", Some(1)), "NUMBER 30.0 WORK 0");
    let to_come = last("2 / 6 builders, 1 to come", None);
    assert_eq!(to_come, "NUMBER 30.0 WORK 0");
    // the hour whose task could start is not known without its number, and the other is as bad
    assert_eq!(last("2 / 6 builders", None), "NUMBER 60.0 WORK 0");
}

// Would catch: a wait whose words name tasks or a time read as one that nothing ends, a time gone by or a task landed still waited for, and
// words that say more than the names read as the names alone (S3782).
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_wait_in_words_is_over_where_the_records_say_so() {
    let over = "NUMBER 0.0 WORK 0";
    let bad = "NUMBER 60.0 WORK 0";
    for (waits, is) in [
        ("a move (waits: S1); one of four", over),
        ("a move (waits: S1 and S77 land); one of four", over),
        ("a move (waits: S77, and 502 T901 land)", over),
        ("a move (waits: F532)", over),
        ("[perf] a move (waits: 2026-12-31T00:00Z)", over),
        ("the form (waits: <when>) or (waits: ...) is read", over),
        ("a move (waits: S9); one of four", bad),
        ("[perf] a move (waits: 2027-01-09T00:00Z)", bad),
        (
            "two (waits: 2027-01-09T00:00Z) (waits: 2026-12-31T00:00Z)",
            bad,
        ),
        ("a move (waits: S1 lands; by hand)", bad),
        ("a move (waits: ten runs); one of four (waits: S1)", bad),
    ] {
        let open = [(1, ""), (2, waits), (9, "(waits: ten runs)")];
        let shown = [row("00:00", Some(2), &[1, 2])];
        let out = told(&open, &[], &[], &shown);
        assert_eq!(number(&out), is, "{waits}: {out}");
    }
}

// Would catch: a day to wait after a landing read as able to start, before the landing and after it; and a task behind one that the line leaves
// out, for a reason no record here holds, read so.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_day_after_a_landing_counts_and_a_wait_on_one_left_out_is_not_known() {
    let day = "(waits: a full day after T901 lands)";
    let shown = [row("00:00", Some(1), &[902])];
    let out = told(&[(901, ""), (902, day)], &[], &[], &shown);
    let shown = [row("00:00", Some(1), &[2])];
    assert!(out.contains("until a day after 502 T901 lands"), "{out}");
    assert_eq!(number(&out), "NUMBER 60.0 WORK 0", "{out}");
    let done = json!({"utc": "2026-12-31T01:00:00Z", "event": "done", "tree": "/b", "detail": "standalone S1"});
    let out = told(&[(2, "S1")], &[], &[], &shown);
    assert_eq!(number(&out), "NUMBER 0.0 WORK 0", "{out}");
    let (mut r, at) = (
        super::Records::new(Past::default(), &done.to_string(), "", Vec::new()),
        karo_os::iso::epoch(SINCE),
    );
    r.go_to(at);
    let on = ["standalone S1".to_owned()];
    assert_eq!(
        r.day_after(&on, at).unwrap(),
        "its line waits a day, until 2027-01-01T01:00:00Z"
    );
    assert_eq!(r.day_after(&on, at + 3600.0), None);
    assert_eq!(r.day_after(&["standalone S8".to_owned()], at).unwrap(), "");
    let out = told(&[(1, ""), (2, "S1")], &[], &[], &shown);
    let held = out.contains("behind standalone S1, which the line does not count");
    assert!(held, "{out}");
}

// `staging` with one change after the stretch's start.
struct Moved(Open, u32);

impl Asks for Moved {
    fn git(&self, args: &[&str]) -> Option<String> {
        if args[0] == "log" {
            let path = format!("specs/open/{}.md", file(self.1));
            return Some(format!(
                "C 100\n:100644 000000 aa {} D\t{path}\n",
                "0".repeat(40)
            ));
        }
        self.0.git(args)
    }
    fn batch(&self, names: String) -> Option<Vec<u8>> {
        self.0.batch(names)
    }
}

// Catches a task closed during the stretch read as open past it, a move of a later report or a wait it names passed over, a hold not seen, a
// landing no log tells read as a wait, and a feature waited on whole read as free.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_records_tell_a_hold_a_move_and_a_landing_not_logged() {
    let now = karo_os::iso::epoch(SINCE);
    let open = vec![
        (1, ""),
        (2, ""),
        (3, ""),
        (4, "F502"),
        (902, "(waits: a full day after T901 lands)"),
    ];
    let past = Past::read(&Moved(Open(open), 1), SINCE, UNTIL).unwrap();
    assert_eq!(past.times(), [100.0]);
    let later = early(2, "2027-01-05T00:00:00Z", "standalone S3", "data");
    let mut first = early(2, "2027-01-02T00:00:00Z", "", "data");
    first["utc"] = json!("2026-12-31T22:00:00Z");
    let designated = json!({"utc": SINCE, "event": "designated", "detail": "S1, standalone S1"});
    let held = karo_lane::pool_hold::Held {
        name: "standalone S3".to_owned(),
        utc: SINCE.to_owned(),
        ..Default::default()
    };
    let mut r = super::Records::new(
        past,
        &designated.to_string(),
        &lines(&[first, later]),
        vec![held],
    );
    r.go_to(now);
    assert!(!r.members().contains(&"standalone S1".to_owned()));
    assert!(r.held("standalone S3", now));
    assert!(r.designated.contains("S1"));
    let stood = |r: &super::Records, task: &str| format!("{:?}", r.stood(task, now, &[], None));
    assert!(stood(&r, "standalone S2").contains("held off until 2027-01-05"));
    let early_on = r.stood("standalone S2", now - 5400.0, &[], None);
    assert!(format!("{early_on:?}").contains("HeldOff"), "{early_on:?}");
    assert!(stood(&r, "502 T902").contains("a landing no log tells"));
    assert!(stood(&r, "standalone S4").contains("waits on the whole of F502"));
    let done =
        json!({"utc": "2026-12-01T00:00:00Z", "event": "done", "tree": "/b", "detail": "502 T901"});
    let two = vec![(901, ""), (902, "(waits: a full day after T901 lands)")];
    let past = Past::read(&Moved(Open(two), 901), SINCE, UNTIL);
    let mut r = super::Records::new(past.unwrap(), &done.to_string(), "", Vec::new());
    r.go_to(now);
    assert!(stood(&r, "502 T902").starts_with("Can"));
}

// Catches a task held off before there was a log counted as one that a hold lifted since may have left out.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn worked_out_says_of_a_task_with_no_hold_only_why_it_is_held_off() {
    let past = Past::read(&Open(vec![(1, "")]), SINCE, UNTIL).unwrap();
    let designated = json!({"utc": SINCE, "event": "designated", "detail": "standalone S1"});
    let moved = early(1, "2027-01-05T00:00:00Z", "", "data");
    let now = karo_os::iso::epoch(SINCE);
    let mut r = super::Records::new(
        past,
        &designated.to_string(),
        &moved.to_string(),
        Vec::new(),
    );
    r.go_to(now);
    let why = &super::worked_out(&r, now).bad["standalone S1"].1;
    assert!(why.ends_with("(data)"), "{why}");
}

// Would catch: a stop that no record explains read as good for the hours before there was a log (S3800).
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn worked_out_tells_a_stop_whose_words_nobody_can_place() {
    let past = Past::read(&Open(vec![(1, "")]), SINCE, UNTIL).unwrap();
    let designated = json!({"utc": SINCE, "event": "designated", "detail": "standalone S1"});
    let moved = early(1, "", "standalone S2", "needs an Opus builder");
    let now = karo_os::iso::epoch(SINCE);
    let mut r = super::Records::new(past, &designated.to_string(), &moved.to_string(), vec![]);
    r.go_to(now);
    let (cause, why) = &super::worked_out(&r, now).bad["standalone S1"];
    assert_eq!(*cause, super::Cause::Unknown, "{why}");
}

// Would catch: a second count of queued tasks beside the first, none of it named, read as good; one under a word nobody knows read so; a true
// line with its repairs, its hand-ins and a task left off it read as bad; and a row of the log from before the words were kept read otherwise.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn every_number_of_waiting_tasks_is_covered_by_named_ones() {
    let names = [1, 2, 3];
    let mut open: Vec<(u32, &'static str)> = names.iter().map(|n| (*n, "")).collect();
    open.push((58, "(waits: 2027-01-03T00:00Z)"));
    let set = json!({"utc": at("00:00"), "event": "designated", "what": "set", "detail": "standalone S1, standalone S58"});
    let last = |said: &str| {
        let mut r = row("00:00", Some(3), &names);
        r["said"] = json!(said);
        told(&open, std::slice::from_ref(&set), &[], &[r])
    };
    let b = "6 / 6 builders active, 3 queued";
    let out = last(&format!("{b}, 1 designated queued for a date"));
    assert_eq!(number(&out), "NUMBER 60.0 WORK 0", "{out}");
    let why = out.contains("4 queued; 1 unnamed: the log does not name them");
    assert!(why, "{out}");
    let out = last(&format!("{b}, 1 more waits for a date"));
    assert!(out.ends_with("no minute of it is known\n"), "{out}");
    let why = out.contains("`1 more waits for a date`: on the line, and nobody can tell");
    assert!(why, "{out}");
    let good = "5 + 1doc + 1rep / 6 builders (handing in: b7), 3 queued · promotion: 3 queued";
    for said in [good, ""] {
        let out = last(said);
        assert_eq!(number(&out), "NUMBER 0.0 WORK 0", "{out}");
        assert!(out.contains("0.0 of 120.0 minutes not known"), "{out}");
    }
}
