// Each flag by value, on days made up for it; the sizes of the cases are guesses.

use super::super::flags::{last, told, Kind, Told};
use super::super::page::one;
use super::super::settings::Estimate;
use super::super::Steps;
use super::{name, set, Row, DAY};

fn row(day: i64, runs: usize, median: f64) -> Row {
    Row {
        day: name(DAY + day),
        runs,
        judged: runs,
        median: Some(median),
        ..Row::default()
    }
}

// A day a median, each of `runs` runs.
fn days(runs: usize, medians: &[f64]) -> Vec<Row> {
    (0..).zip(medians).map(|(d, m)| row(d, runs, *m)).collect()
}

fn read(rows: &[Row], size: Option<usize>, answered: &[i64]) -> Told {
    let estimate = size.map(|size| Estimate {
        size,
        per: "run".to_owned(),
        amount: None,
    });
    let answered: Vec<i64> = answered.iter().map(|d| DAY + d).collect();
    told(rows, estimate.as_ref(), &answered, &set())
}

// The moves in words: the day, the kind and whether it was raised.
fn moves(t: &Told) -> Vec<(i64, &'static str, bool)> {
    t.moves
        .iter()
        .map(|(d, k, up)| (d - DAY, k.word(), *up))
        .collect()
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a flag for one run or one day on the wrong side of a line, and one that comes and goes as a step moves about its line.
#[test]
fn a_step_is_held_to_its_estimate_by_a_wide_gap_over_several_days() {
    for (what, runs, medians, size, moved) in [
        (
            "0.9 and 1.1 s are one answer",
            9,
            &[0.9, 1.1, 0.9, 1.1][..],
            2,
            vec![],
        ),
        (
            "three times the top, not more than twice on one day",
            9,
            &[5.9, 6.1, 5.9, 5.9],
            2,
            vec![],
        ),
        (
            "two days of three",
            9,
            &[6.1, 5.0, 6.1],
            2,
            vec![(2, "above", true)],
        ),
        (
            "about the line it stays",
            9,
            &[6.1, 6.1, 5.9, 4.1, 6.1],
            2,
            vec![(1, "above", true)],
        ),
        (
            "well inside it ends",
            9,
            &[6.1, 6.1, 3.9],
            2,
            vec![(1, "above", true), (2, "above", false)],
        ),
        ("too few runs a day", 4, &[60.0, 60.0, 60.0], 2, vec![]),
        (
            "two sizes under",
            9,
            &[0.2, 0.05, 0.05, 0.16, 0.05, 0.16, 0.14, 0.16, 0.16],
            2,
            vec![(2, "below", true), (8, "below", false)],
        ),
        ("one size under", 9, &[0.11, 0.11, 0.11], 2, vec![]),
        (
            "no size stands two under the second",
            9,
            &[0.001, 0.001],
            1,
            vec![],
        ),
        ("a step of no time", 9, &[0.0, 0.0], 0, vec![]),
    ] {
        assert_eq!(
            moves(&read(&days(runs, medians), Some(size), &[])),
            moved,
            "{what}"
        );
    }
    let t = read(&days(10, &[8.0, 7.0]), Some(2), &[]);
    let f = &t.flags[0];
    assert_eq!((f.kind, f.since - DAY, f.past), (Kind::Above, 0, None));
    // ten runs of 7 s, each 5 s past the top
    assert!((f.loss - 50.0).abs() < 1e-9);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a step estimated for one loaf held to that by a run of ten.
#[test]
fn a_step_that_grows_is_held_to_the_time_of_one() {
    let mut rows = days(9, &[20.0, 20.0]);
    for r in &mut rows {
        r.per.insert("a loaf".to_owned(), 2.0);
    }
    let e = |per: &str| Estimate {
        size: 2,
        per: per.to_owned(),
        amount: Some(per.to_owned()),
    };
    assert!(told(&rows, Some(&e("a loaf")), &[], &set())
        .flags
        .is_empty());
    // an amount that no line counts is one a run
    assert_eq!(told(&rows, Some(&e("a cake")), &[], &set()).flags.len(), 1);
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a slow step let off once its slow days are its own past, and an answered one flagged again for the same time.
#[test]
fn a_slower_step_stays_flagged_until_it_is_faster_or_answered() {
    let mut medians = vec![0.2; 7];
    medians.extend([0.5; 21]);
    let t = read(&days(100, &medians), None, &[]);
    assert_eq!(moves(&t), [(8, "slower", true)]);
    let f = &t.flags[0];
    assert_eq!((f.since - DAY, f.past), (7, Some(0.2)));
    assert!((f.loss - 30.0).abs() < 1e-9);
    // found rightly slower on day 12: a further rise alone is told, and that from the time it had
    let mut more = medians.clone();
    more.extend([0.7, 0.7, 0.8, 0.8]);
    assert_eq!(
        moves(&read(&days(100, &more), None, &[12])),
        [
            (8, "slower", true),
            (12, "slower", false),
            (31, "slower", true)
        ]
    );
    // answered after its last day
    assert_eq!(
        moves(&read(&days(100, &medians), None, &[40])),
        [(8, "slower", true), (40, "slower", false)]
    );
    // an answer to a step that is not slower is of nothing
    assert_eq!(
        moves(&read(&days(100, &medians), None, &[2])),
        [(8, "slower", true)]
    );
    // a rise right after the answer has the answered time alone as its past
    let near = [0.2, 0.2, 0.2, 0.5, 0.5, 0.9, 0.9];
    assert_eq!(
        moves(&read(&days(100, &near), None, &[5])),
        [
            (4, "slower", true),
            (5, "slower", false),
            (6, "slower", true)
        ]
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a tiny step of very many runs passed over, and one that loses nothing worth a look put before a reader.
#[test]
fn a_rise_counts_by_what_a_day_loses() {
    let rise = [0.02, 0.02, 0.02, 0.06, 0.06];
    assert_eq!(
        moves(&read(&days(50_000, &rise), None, &[])),
        [(4, "slower", true)]
    );
    let rare = read(&days(20, &rise), None, &[]);
    assert!(rare.flags.is_empty() && rare.little);
    for (what, medians, moved) in [
        ("one slow day", &[1.0, 1.0, 1.0, 9.0, 1.0][..], vec![]),
        ("one day is no week", &[1.0, 9.0, 9.0], vec![]),
        (
            "faster again",
            &[1.0, 1.0, 2.0, 2.0, 1.3, 1.1],
            vec![(3, "slower", true), (5, "slower", false)],
        ),
    ] {
        assert_eq!(
            moves(&read(&days(100, medians), None, &[])),
            moved,
            "{what}"
        );
    }
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a slow tail let off for being too rare, too common or too cheap, and one that comes and goes at its third run.
#[test]
fn slow_runs_are_told_whatever_share_they_are() {
    let tail = |of: &[(usize, usize, f64)]| {
        let rows = (0..).zip(of).map(|(d, (runs, slow, slow_s))| Row {
            slow: *slow,
            slow_s: *slow_s,
            ..row(d, *runs, 1.0)
        });
        read(&rows.collect::<Vec<_>>(), None, &[])
    };
    assert_eq!(moves(&tail(&[(100, 30, 300.0)])), [(0, "tail", true)]);
    assert_eq!(moves(&tail(&[(10_000, 100, 1000.0)])), [(0, "tail", true)]);
    // two runs, and three that lose hardly a second
    assert!(tail(&[(100, 2, 900.0), (100, 0, 0.0)]).moves.is_empty());
    assert_eq!(moves(&tail(&[(100, 3, 0.6)])), [(0, "tail", true)]);
    // one a day, then none for three days
    let t = tail(&[
        (9, 1, 90.0),
        (9, 1, 90.0),
        (9, 1, 90.0),
        (9, 1, 90.0),
        (9, 0, 0.0),
        (9, 0, 0.0),
        (9, 0, 0.0),
    ]);
    assert_eq!(moves(&t), [(2, "tail", true), (6, "tail", false)]);
    // three days of one run each show nothing gone
    assert_eq!(
        moves(&tail(&[
            (100, 9, 900.0),
            (1, 0, 0.0),
            (1, 0, 0.0),
            (1, 0, 0.0)
        ])),
        [(0, "tail", true)]
    );
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a flag that came twice in a week counted as none, and one from before the week counted.
#[test]
fn a_flag_that_comes_again_is_counted() {
    let t = read(&days(9, &[7.0, 7.0, 1.0, 7.0, 7.0]), Some(2), &[]);
    assert_eq!((t.flipped(DAY), t.flipped(DAY + 2)), (1, 0));
}

// Asserts PROCESS_REVIEWED_DAILY.wide_gap_flagged.
// Would catch a day with no date ending the reading, and days counted by the lines and not by the calendar.
#[test]
fn the_last_days_are_the_calendar_s() {
    let mut rows = vec![row(0, 9, 1.0), row(1, 9, 1.0), row(5, 9, 1.0)];
    assert_eq!(
        (
            last(&rows, DAY + 5, 3).len(),
            last(&rows, DAY + 5, 5).len(),
            last(&rows, DAY + 5, 9).len()
        ),
        (1, 2, 3)
    );
    rows[0].day = "never".to_owned();
    assert!(read(&rows, None, &[]).moves.is_empty());
}

// Asserts PROCESS_REVIEWED_DAILY.run_after_a_days_tasks.
// Would catch a task on a slow tail filed with one figure and judged by another: a last day with no slow run called a mend.
#[test]
fn a_slow_tail_s_figure_is_the_loss_its_flag_tells() {
    // the runs, the slow ones and what these lost, a day each
    let asked = |of: &[(usize, usize, f64)], today: i64| {
        let rows = (0..).zip(of).map(|(d, (runs, slow, slow_s))| Row {
            slow: *slow,
            slow_s: *slow_s,
            ..row(d, *runs, 1.0)
        });
        let rows: Vec<Row> = rows.collect();
        let flag = read(&rows, None, &[]);
        let loss = flag.flags.iter().find(|f| f.kind == Kind::Tail);
        let loss = loss.map(|f| f.loss);
        let steps = Steps {
            set: set(),
            estimates: Default::default(),
            rows: [("a".to_owned(), rows)].into(),
            told: Default::default(),
            day: DAY + today,
            left: Vec::new(),
        };
        let said = one(&steps, "a", true);
        let said = said.map(|s| s.lines().last().unwrap_or_default().to_owned());
        (loss, said)
    };
    let burst = [(20, 3, 30.0), (20, 6, 60.0), (20, 3, 30.0), (20, 0, 0.0)];
    let (loss, said) = asked(&burst, 3);
    assert_eq!(loss, Some(30.0));
    // three days before, the first day alone stood at 10 s
    assert_eq!(said, Ok("NUMBER 30 VARIES 20".to_owned()));
    // gone once all three days hold none, the step not having run on the last of them
    let gone = [(20, 3, 30.0), (20, 0, 0.0), (20, 0, 0.0)];
    assert_eq!(asked(&gone, 3).1, Ok("NUMBER 0 VARIES 10".to_owned()));
    // too few runs to show that it is gone
    let few = [(20, 3, 30.0), (1, 0, 0.0), (1, 0, 0.0), (1, 0, 0.0)];
    let (loss, said) = asked(&few, 3);
    assert_eq!(loss, Some(0.0));
    assert!(said.unwrap_err().contains("no day of `a` could be judged"));
}
