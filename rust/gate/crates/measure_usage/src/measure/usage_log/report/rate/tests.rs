// The week's points risen an hour, over logs written here.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::tests::{put, NOW};
use super::super::super::FILE;
use super::*;

// The week that resets a day after NOW, and one that began an hour before it.
const DAY: u64 = 86_400;
const RUNNING: u64 = NOW + DAY;
const BEGUN: u64 = NOW - 3600 + 7 * DAY;

// A reading `ago` seconds before NOW, of `name`'s week that resets at `resets`.
fn at(ago: u64, name: &str, resets: u64, percent: u64) -> Value {
    json!({"utc": utc(NOW - ago), "read": utc(NOW - ago), "percent": percent, "resets": utc(resets), "account": {"name": name}})
}

fn task(ago: u64, id: &str) -> Value {
    json!({"utc": utc(NOW - ago), "feature": "standalone", "tasks": [id]})
}

fn with(mut row: Value, key: &str, v: Value) -> Value {
    row[key] = v;
    row
}

// The report of the last `hours` of the log `each`, and why it has no number.
fn over(hours: u64, each: &[Value]) -> (String, Option<String>) {
    let rows: Vec<Row> = each
        .iter()
        .map(|r| r.as_object().unwrap().clone())
        .collect();
    render(
        (&rows, &OnKeys::default()),
        (secs(NOW - hours * 3600), secs(NOW)),
    )
}

fn number(hours: u64, each: &[Value]) -> String {
    let (out, why) = over(hours, each);
    assert_eq!(why, None);
    out.lines().next_back().unwrap().to_owned()
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn every_accounts_rise_is_added_and_a_reset_neither_hides_nor_makes_one() {
    let eli = |ago, percent| at(ago, "Eli", RUNNING, percent);
    let julie = |ago, percent| at(ago, "Julie", RUNNING + 60, percent);
    let new = |ago, percent| at(ago, "Eli", BEGUN, percent);
    let old = |ago, percent| at(ago, "Eli", NOW - 3600, percent);
    let cases: &[(&str, &[Value], &str)] = &[
        (
            "two accounts, turn about",
            &[
                eli(15_000, 10),
                julie(14_900, 50),
                eli(9000, 14),
                julie(5000, 53),
                eli(60, 15),
            ],
            "NUMBER 2.00 WORK 0",
        ),
        (
            "a week that ended in the stretch and one that began in it, at 0",
            &[old(15_000, 90), old(4000, 96), new(3000, 2), new(60, 6)],
            "NUMBER 3.00 WORK 0",
        ),
        (
            "an account's week named for another's login by its fewest lines",
            &[at(15_000, "Julie", RUNNING, 10), eli(9000, 12), eli(60, 14)],
            "NUMBER 1.00 WORK 0",
        ),
        (
            "two sessions' figures, the old one far below, turn about past half an hour",
            &[
                eli(15_000, 40),
                eli(12_000, 30),
                eli(8000, 37),
                eli(7990, 40),
                eli(7980, 30),
                eli(7000, 41),
                eli(6990, 30),
                eli(60, 44),
            ],
            "NUMBER 1.00 WORK 0",
        ),
        (
            "a week set back before its end: 98 to 100, then 0 to 6",
            &[eli(15_000, 98), eli(9000, 100), eli(8000, 0), eli(60, 6)],
            "NUMBER 2.00 WORK 0",
        ),
        (
            "a line written out of its turn counts when it was read",
            &[
                eli(15_000, 10),
                eli(60, 20),
                with(eli(14_500, 18), "utc", json!(utc(NOW - 30))),
            ],
            "NUMBER 0.50 WORK 0",
        ),
        (
            "nothing read past the end, of a line written before it",
            &[
                eli(15_000, 10),
                eli(60, 14),
                with(eli(0, 90), "read", json!(utc(NOW + 1))),
            ],
            "NUMBER 1.00 WORK 0",
        ),
        (
            "a filled line's percentage and one not known are no readings",
            &[
                eli(15_000, 10),
                with(eli(600, 90), "filled", json!(true)),
                with(eli(500, 0), "percent", json!("unknown")),
                with(eli(400, 80), "read", json!("unknown")),
                eli(60, 14),
            ],
            "NUMBER 1.00 WORK 0",
        ),
    ];
    for (what, log, wanted) in cases {
        assert_eq!(number(4, log), *wanted, "{what}");
    }
}

// Catches a stretch called cheap for good where an account not read in it is later found to have risen; an account in use given the next
// stretch's rise; and the points of other hours counted here.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_rise_found_after_the_stretch_is_laid_on_the_hours_its_account_was_not_read_in() {
    let eli = |ago, percent| at(ago, "Eli", RUNNING, percent);
    let after = |secs: u64, name: &str, resets, percent| {
        let row = at(0, name, resets, percent);
        with(row, "read", json!(utc(NOW + secs)))
    };
    let base = vec![eli(15_000, 10), eli(60, 14)];
    let and = |more: &[Value]| [&base[..], more].concat();
    // Julie's, last read 8 h before the end of the 4 h and then 8 h after it, 16 points higher: 4 of them are the stretch's
    let (h, hers) = (3600, RUNNING + 60);
    let found = and(&[
        at(8 * h, "Julie", hers, 50),
        after(8 * h, "Julie", hers, 66),
    ]);
    assert_eq!(number(4, &found), "NUMBER 2.00 WORK 0");
    let (out, _) = over(4, &found);
    let held = out.contains("Julie: not read at the end of the stretch, and 16 points higher");
    assert!(held, "{out}");
    assert!(out.contains("4.00 of them are the stretch's"), "{out}");
    assert!(!out.contains("Julie: not read in the stretch"), "{out}");
    let rows: Vec<Row> = found
        .iter()
        .map(|r| r.as_object().unwrap().clone())
        .collect();
    let span = (secs(NOW - 4 * h), secs(NOW));
    assert_eq!(risen(&rows, span), Ok(8.0));
    let changed = |_: &str, tasks: &[Key]| -> Commits { Ok(vec![None; tasks.len()]) };
    let (out, _) = busiest(
        (&rows, &OnKeys::default()),
        &changed,
        span,
        (1, secs(NOW + 9 * h)),
    );
    assert!(out.contains("| spread |"), "{out}");
    // not read since, or no higher: nothing is added; nor for the account in use; a week never read before rose from 0 at its beginning
    let alone = and(&[at(8 * h, "Julie", hers, 50)]);
    assert!(over(4, &alone).0.contains("Julie: not read in the stretch"));
    assert_eq!(number(4, &alone), "NUMBER 1.00 WORK 0");
    let same = and(&[at(8 * h, "Julie", hers, 50), after(h, "Julie", hers, 50)]);
    assert_eq!(number(4, &same), "NUMBER 1.00 WORK 0");
    assert_eq!(
        number(4, &and(&[after(5 * h, "Eli", RUNNING, 30)])),
        "NUMBER 1.00 WORK 0"
    );
    let begun = NOW - 2 * h + 7 * DAY;
    assert_eq!(
        number(4, &and(&[after(2 * h, "Julie", begun, 8)])),
        "NUMBER 2.00 WORK 0"
    );
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_finished_task_counts_once_however_often_its_line_was_written() {
    let log = [
        at(15_000, "Eli", RUNNING, 10),
        at(60, "Eli", RUNNING, 10),
        task(14_401, "S0"),
        task(500, "S0"),
        task(9000, "S1"),
        with(task(9000, "S1"), "filled", json!(true)),
        task(8000, "S1"),
        with(task(7000, "S2"), "after", json!(utc(NOW - 16_000))),
        task(100, "S3"),
        // a bundle of S3 again and two others, one of another feature, which has its own line later
        with(task(90, ""), "tasks", json!(["S3", "S4", "490:T9"])),
        with(task(80, "T9"), "feature", json!("490")),
    ];
    assert_eq!(number(4, &log), "NUMBER 0.00 WORK 4");
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_stretch_with_no_reading_or_none_near_its_end_has_no_number() {
    let early = at(15_000, "Eli", RUNNING, 10);
    let cases: &[(&[Value], &str)] = &[
        (&[], "holds no reading"),
        (&[early.clone()], "holds no reading"),
        (
            &[early, at(3601, "Eli", RUNNING, 20)],
            "is over an hour before the end",
        ),
    ];
    for (log, wanted) in cases {
        let (out, why) = over(4, log);
        assert!(why.unwrap().contains(wanted) && !out.contains("NUMBER"));
    }
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_report_says_what_each_hour_and_week_did_and_how_sure_the_rate_is() {
    let source = |fresh: u64| json!({"claude-opus-5-5": {"turns": 1, "fresh": fresh}});
    let hour = json!({
        "utc": utc(NOW - 3600), "hour": utc(NOW - 7200),
        "sources": {"builders": source(3_000_000), "coordinator": source(1_000_000), "other": {"claude-opus-5-7": {"turns": 1, "fresh": 1_000_000}}},
    });
    let log = [
        at(15_000, "Eli", RUNNING, 10),
        at(5000, "Eli", RUNNING, 13),
        at(4000, "Kim", RUNNING + 60, 70),
        at(3700, "Kim", RUNNING + 60, 71),
        // read as the hour ends
        at(3600, "Eli", RUNNING, 14),
        at(60, "Eli", RUNNING, 15),
        task(5000, "S1"),
        hour,
    ];
    let (out, why) = over(2, &log);
    assert_eq!(why, None);
    let (first, second) = (utc(NOW - 7200), utc(NOW - 3600));
    for wanted in [
        "The whole account's, other projects' use with it".to_owned(),
        format!("| {first} | 5 | 0.00 | 1 | {} | {} |", millions(3e6), millions(2e6)),
        format!("| {second} | 1 | 0.00 | 0 | - | - |\nNo price is known for claude-opus-5-7: weighed as claude-opus-5-6.\n"),
        format!("Eli: 10% to 15% of the week that resets {}, 5 points risen. Last read at {}.\n  Last read before the stretch at {}: some", utc(RUNNING), utc(NOW - 60), utc(NOW - 15_000)),
        format!("1 points risen. Last read at {}.\n  Nothing was read of it before the stretch", utc(NOW - 3700)),
        "\n3.00 points an hour over 2.0 hours, up to 1.00 off either way".to_owned(),
        "A week spread evenly is 0.60.\nWARNING: under 3 hours".to_owned(),
        "At the rate read Eli's week would stand at 87% when it resets, in 24.0 hours.\nNUMBER 3.00 WORK 1\n".to_owned(),
    ] {
        assert!(out.contains(&wanted), "{wanted}\n{out}");
    }
    // three hours or more bring no warning, a week set back is said, and one that has ended has nowhere to stand
    let ended = |ago, percent| at(ago, "Eli", NOW - 30, percent);
    let log = [ended(15_000, 50), ended(9000, 0), ended(60, 4)];
    let (out, _) = over(4, &log);
    assert!(out.contains("50% to 4%") && out.contains("It was set back in the stretch"));
    assert!(!out.contains("WARNING") && !out.contains("At the rate read"));
}

// Catches an account nobody read in the stretch left out, or told as one that rose 0 points; one first read after it is not known then.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn an_account_with_no_reading_in_the_stretch_is_told_as_not_read() {
    let log = [
        at(90_000, "Julie", RUNNING + 60, 71),
        at(80_000, "Julie", RUNNING + 60, 72),
        at(15_000, "Eli", RUNNING, 10),
        at(60, "Eli", RUNNING, 14),
        with(at(0, "Kim", BEGUN, 5), "read", json!(utc(NOW + 1))),
    ];
    let (out, why) = over(4, &log);
    assert_eq!(why, None);
    let told = "Julie: not read in the stretch, so what it rose is unknown. Last read at";
    let told = format!("{told} {}, at 72%.\n", utc(NOW - 80_000));
    assert!(out.contains(&told), "{out}");
    assert!(!out.contains("Eli: not read") && !out.contains("Kim"));
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_command_reads_the_repositorys_log_and_says_what_it_lacks() {
    let dir = TempDir::new("week-usage");
    let root = dir.join("repo");
    put(&root.join(".git/HEAD"), "ref: refs/heads/main\n");
    std::fs::create_dir_all(dir.join("none")).unwrap();
    // one task done, and one withdrawn, whose line holds the last reading
    let read = with(at(60, "Eli", RUNNING, 12), "feature", json!("standalone"));
    let log = [at(9000, "Eli", RUNNING, 10), task(70, "S1")];
    let log = log.into_iter().chain([with(read, "tasks", json!(["S2"]))]);
    let log: Vec<String> = log.map(|r| r.to_string()).collect();
    put(&root.join(".git").join(FILE), &log.join("\n"));
    let end = |event: &str, id: &str, ago: u64| json!({"utc": utc(NOW - ago), "event": event, "detail": format!("standalone {id}")});
    let pool = [end("done", "S1", 71), end("withdrawn", "S2", 61)];
    let pool = pool.map(|r| r.to_string()).join("\n");
    put(&root.join(".git").join(karo_text::names::POOL_LOG), &pool);
    let ask = |at: &str, args: &[&str]| {
        let root = dir.join(at).display().to_string();
        let args = ["--root", &root].into_iter().chain(args.iter().copied());
        cli(
            &args.map(str::to_owned).collect::<Vec<_>>(),
            NOW,
            &dir,
            &no_lines,
        )
    };
    let (hour, two, late) = (utc(NOW - 3600), utc(NOW - 7200), utc(NOW + 1));
    let got = ask("repo", &["--since", &two]);
    assert!(got.code == 0 && got.stdout.ends_with("NUMBER 1.00 WORK 1\n"));
    let cases: &[(&str, &[&str], i32, &str)] = &[
        (
            "repo",
            &["--since", &two, "--until", &hour],
            1,
            "no reading",
        ),
        ("repo", &[], 1, "SINCE=<utc> is wanted"),
        ("repo", &["--since", "soon"], 1, "Invalid isoformat"),
        (
            "repo",
            &["--since", &two, "--until", "soon"],
            1,
            "Invalid isoformat",
        ),
        (
            "repo",
            &["--since", &hour, "--until", &two],
            1,
            "is not before",
        ),
        (
            "repo",
            &["--since", &hour, "--until", &late],
            1,
            "still to come",
        ),
        ("none", &["--since", &two], 1, "is in no repository"),
        ("repo", &["--nope"], 2, "--nope"),
    ];
    for (at, args, code, why) in cases {
        let got = ask(at, args);
        assert!(got.code == *code && got.stderr.starts_with("week-usage: "));
        assert!(got.stderr.contains(why), "{}", got.stderr);
    }
}

// Every task's commits found, of no line.
#[allow(
    clippy::unnecessary_wraps,
    reason = "the signature is the one the caller takes"
)]
fn no_lines(_: &Path, _: &str, tasks: &[Key]) -> Commits {
    Ok(vec![Some(Vec::new()); tasks.len()])
}

// The report of the six busiest of the last `hours` of the log `each`, every task of 329 lines.
fn six(hours: u64, each: &[Value]) -> (String, Option<String>) {
    let rows: Vec<Row> = each
        .iter()
        .map(|r| r.as_object().unwrap().clone())
        .collect();
    let changed = |_: &str, tasks: &[Key]| {
        let own = |(_, ids): &Key| Some(vec![(ids[0].clone(), 329)]);
        Ok(tasks.iter().map(own).collect())
    };
    let span = (secs(NOW - hours * 3600), secs(NOW));
    busiest(
        (&rows, &OnKeys::default()),
        &changed,
        span,
        (6, secs(NOW + 900)),
    )
}

fn last((out, why): (String, Option<String>)) -> String {
    assert_eq!(why, None, "{out}");
    out.lines().next_back().unwrap().to_owned()
}

// The readings of a day, every 20 minutes, in which each of `points` rises in its hour, half past, the oldest first.
fn day(points: &[u64]) -> Vec<Value> {
    let mut out = vec![at(points.len() as u64 * 3600 + 60, "Eli", RUNNING, 10)];
    let mut level = 10;
    for (i, n) in points.iter().enumerate() {
        let start = (points.len() - i) as u64 * 3600;
        for minute in [10, 25, 30, 40, 55] {
            // up to three points in an hour, one at a reading
            let risen = match minute {
                10 => 0,
                25 => 1,
                30 => 2,
                _ => 3,
            };
            out.push(at(
                start - minute * 60,
                "Eli",
                RUNNING,
                level + risen.min(*n),
            ));
        }
        level += n;
    }
    out
}

// Catches a mean that idle hours lower, and a busy hour left out of the six.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn six_busy_hours_and_eighteen_idle_read_as_the_busy_six() {
    let mut points = [0; 24];
    points[2..8].fill(3);
    let mut log = day(&points);
    log.extend([task(9000, "S1"), task(8000, "S2")]);
    assert_eq!(last(six(24, &log)), "NUMBER 3.00 WORK 0.1");
    assert_eq!(number(24, &log), "NUMBER 0.75 WORK 2");
    points[2] = 0;
    points[23] = 1;
    let (out, _) = six(24, &day(&points));
    assert!(out.ends_with("NUMBER 2.67 WORK 0.0\n"), "{out}");
    let row = |ago: u64, rest: &str| format!("| {} | {rest} |", utc(NOW - ago * 3600));
    for wanted in [
        row(1, "1.00 |  | 0.00 | yes"),
        row(2, "0.00 |  | 0.00 | "),
        row(21, "3.00 |  | 0.00 | yes"),
    ] {
        assert!(out.contains(&wanted), "{wanted}\n{out}");
    }
}

// Catches the points risen since the reading before laid to the one hour they were read in: after a gap, and at a figure that stood still
// while it was read, as 86 did for five hours before it read 98.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_rise_after_a_gap_or_a_figure_that_stood_still_is_not_laid_to_one_hour() {
    let eli = |ago, percent| at(ago, "Eli", RUNNING, percent);
    let hours = 3600;
    // 12 points in the last hour but two, the reading before it six hours older
    let gap = [eli(9 * hours, 10), eli(3 * hours, 22), eli(60, 22)];
    let (out, why) = six(9, &gap);
    assert_eq!(why, None);
    assert!(out.ends_with("NUMBER 2.00 WORK 0.0\n"), "{out}");
    let most = out.matches("| 2.00 | spread | 0.00 | yes |").count();
    assert_eq!(most, 6, "{out}");
    let held = format!("| {} | unknown |  | 0.00 |  |", utc(NOW - 3 * hours));
    assert!(out.contains(&held), "{out}");
    // the same, the old figure read every quarter of an hour
    let mut stood: Vec<Value> = (13..=36).map(|n| eli(n * 900, 10)).collect();
    stood.extend([eli(3 * hours, 22), eli(60, 22)]);
    assert!(last(six(9, &stood)).starts_with("NUMBER 2.00"));
    // one session's old figure between is no move of the week's
    let mut old = stood.clone();
    old.push(eli(13 * 900 + 60, 4));
    assert!(last(six(9, &old)).starts_with("NUMBER 2.00"));
    // what rose before the stretch is not in it, and two readings of one moment lose no point
    let (out, why) = six(6, &gap);
    assert_eq!(out.matches("| 2.00 | spread |").count(), 3, "{out}");
    assert!(why.unwrap().starts_with("4 hours of the stretch"));
    let one = Rise {
        since: 50.0,
        at: 50.0,
        points: 1.0,
    };
    assert_eq!(
        [(0.0, 50.0), (50.0, 90.0)].map(|s| one.within(s).total_cmp(&1.0).is_eq()),
        [true, false]
    );
}

// Catches an hour with no reading taken for one of no points, and a mean over fewer hours than asked for.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn under_six_known_hours_there_is_no_number() {
    let none = |(out, why): (String, Option<String>), said: &str| {
        assert!(why.as_ref().is_some_and(|w| w.contains(said)), "{why:?}");
        assert!(!out.contains("NUMBER"), "{out}");
    };
    none(
        six(5, &day(&[1; 5])),
        "5 hours of the stretch have a reading, under the 6",
    );
    // ten hours, read in five of them alone
    let read = [10, 8, 6, 4, 1].map(|ago| at(ago * 3600 - 60, "Eli", RUNNING, 10));
    none(six(10, &read), "5 hours of the stretch have a reading");
    none(six(10, &[]), "holds no reading of the week");
    let rows: Vec<Row> = day(&[1; 9])
        .iter()
        .map(|r| r.as_object().unwrap().clone())
        .collect();
    let fails = |_: &str, _: &[Key]| Err("git: gone".to_owned());
    let span = (secs(NOW - 9 * 3600), secs(NOW));
    none(
        busiest(
            (&rows, &OnKeys::default()),
            &fails,
            span,
            (6, secs(NOW + 900)),
        ),
        "git: gone",
    );
    // no whole hour to take the work of
    let short = (secs(NOW - 1800), secs(NOW));
    none(
        busiest(
            (&rows, &OnKeys::default()),
            &fails,
            short,
            (1, secs(NOW + 900)),
        ),
        "no whole finished hour",
    );
}

// Catches the line on whole points saying other than what the report gives for such a day.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_day_that_rises_evenly_reads_as_the_report_says() {
    let (out, _) = six(24, &day(&[1; 24]));
    assert!(out.ends_with("NUMBER 1.00 WORK 0.0\n"), "{out}");
    let said = "0.75 gives 1.00, 1 gives 1.00, 1.25 gives 2.00, 1.5 gives 2.00, 2 gives 2.00.";
    assert!(out.contains(said), "{out}");
    let quarter: Vec<u64> = (1..=24).map(|h| h * 5 / 4 - (h - 1) * 5 / 4).collect();
    assert!(last(six(24, &day(&quarter))).starts_with("NUMBER 2.00"));
    // a point an hour, read just after one turn of the hour and just before the next
    let turns: Vec<u64> = (0..24).map(|h| if h % 2 == 0 { 2 } else { 0 }).collect();
    assert!(last(six(24, &day(&turns))).starts_with("NUMBER 2.00"));
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_command_takes_how_many_hours_the_mean_is_of() {
    let dir = TempDir::new("week-usage-busiest");
    let log: Vec<String> = day(&[0, 3, 1, 0]).iter().map(Value::to_string).collect();
    put(&dir.join(".git").join(FILE), &log.join("\n"));
    put(&dir.join(".git/HEAD"), "ref: refs/heads/main\n");
    let (root, since) = (dir.display().to_string(), utc(NOW - 4 * 3600));
    let ask = |n: &[&str]| {
        let args = ["--root", &root].into_iter().chain(n.iter().copied());
        let args = args.chain(["--since", &since]);
        cli(
            &args.map(str::to_owned).collect::<Vec<_>>(),
            NOW,
            &dir,
            &no_lines,
        )
    };
    let got = ask(&["--busiest", "2"]);
    assert!(got.code == 0 && got.stdout.ends_with("NUMBER 2.00 WORK 0.0\n"));
    for bad in ["0", "six"] {
        let got = ask(&["--busiest", bad]);
        assert!(got.code == 2 && got.stderr.contains("a number from 1 up"));
    }
}

// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn an_hour_is_stirred_by_a_task_or_by_the_larger_part_of_a_point() {
    let hour = secs(NOW - 3600);
    let ask = |each: &[Value]| {
        let rows: Vec<Row> = each
            .iter()
            .map(|r| r.as_object().unwrap().clone())
            .collect();
        stirred(&rows, hour)
    };
    assert!(!ask(&[]) && ask(&[task(60, "S1")]) && !ask(&[task(3600, "S1")]));
    assert!(ask(&day(&[0, 1])) && !ask(&day(&[1, 0])));
    // a point that came some time in four hours
    assert!(!ask(&[
        at(14_400, "Eli", RUNNING, 10),
        at(60, "Eli", RUNNING, 11)
    ]));
}
