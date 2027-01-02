use super::{read, Said};

// Would catch: a second count of waiting tasks passed over, beside the first, under another word, spelled out, in brackets or in another part
// of the line; a count lost where its word is changed; and `0 queued` read as a count gone from the line.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn every_count_of_waiting_tasks_is_read() {
    let b = "6 / 6 builders active, 57 queued";
    let none: &[&str] = &[];
    for (line, shown, unplaced) in [
        (
            format!("{b}, 1 designated queued for a date"),
            Some(58),
            none,
        ),
        (format!("{b} and 1 designated task queued"), Some(58), none),
        (format!("{b} (1 queued for a date)"), Some(58), none),
        (
            format!("{b} · promotion: 3 queued, 1 queued for a date"),
            Some(58),
            none,
        ),
        (
            format!("{b} · promotion queue empty, 1 queued"),
            Some(58),
            none,
        ),
        (
            format!("{b} · 1 validating (gate; 1 queued for a date), 3 queued"),
            Some(58),
            none,
        ),
        (
            format!("{b}, 1 more waits for a date"),
            Some(57),
            &["1 more waits for a date"],
        ),
        (
            format!("{b}, 1more for a date"),
            Some(57),
            &["1more for a date"],
        ),
        (
            format!("{b}, one more queued for a date"),
            Some(57),
            &["one more queued for a date"],
        ),
        (
            format!("{b} · 1 for a date · validation queue empty"),
            Some(57),
            &["1 for a date"],
        ),
        (
            format!("{b}, on hold: 97 research, 1 designated"),
            Some(57),
            &["1 designated"],
        ),
        (
            "1 / 6 builders (b2, b4), 57 to come".to_owned(),
            Some(57),
            none,
        ),
        ("1 / 6 builders, to come: 57".to_owned(), Some(57), none),
        ("3 / 6 builders (b57)".to_owned(), None, none),
        (
            "1 / 6 builders, 30 to come".to_owned(),
            None,
            &["30 to come"],
        ),
    ] {
        let said = read(&line, 57);
        assert_eq!(said.shown, shown, "{line}");
        assert_eq!(said.unplaced, unplaced, "{line}");
    }
    assert_eq!(read("1 / 6 builders, 0 to come", 0), Said::default());
    for counted in [0, 57] {
        let said = read("1 / 6 builders, 0 queued · promotion queue empty", counted);
        assert_eq!((said.shown, said.unplaced), (Some(0), vec![]));
    }
}

// Would catch: the builders, a name, a time, the hand-ins, a category on hold or the line's own note taken for a count of waiting tasks, which
// would leave every minute of a true line not known.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_numbers_of_the_line_that_count_no_waiting_task_are_known_by_their_place() {
    for (builders, rest) in [
        ("5 + 1doc + 1rep / 6 builders (handing in: b7)", "promotion: 3 queued"),
        ("8 / 8 builders", "1 promoting since 3:13 (checking) · validation off, 595 queued"),
        ("9 builders", "filings promoting (checking) · validation off since Sat 12:00 AM, 14 queued"),
        (
            "1 / 6 builders (handing in: b1; filing: b2; waiting: b3; no builder: 534 T37 in b7 (its builder died), repair r8 in b4 (none was started); waiting for an answer: b5)",
            "promotion queue empty · main change waiting on r4 (queued) · validation queue empty",
        ),
        (
            "1 / 6 builders",
            "4 promoting since 11:02 (retest #2, last landed 9:40; rebuilding tools since 11:10), 3 queued · 2 validating since 1:02 (recheck #3 + fix-up; stuck - main conflict: r4 queued), 3 queued · watchdog down since 3:04",
        ),
        (
            "1 / 6 builders",
            "filings promoting (stuck - develop red: r2 queued) · promotion: 5 queued (rebuilding tools since 1:10) · validation: 2 queued (stuck - main conflict: r4 queued)",
        ),
        (
            "1 / 6 builders",
            "promotion queue empty · .settings/status-line.jinja does not read (unknown filter (in status-line.jinja:12)): the last one that did stands in",
        ),
    ] {
        for hold in ["", ", on hold: 97 research, 44 map"] {
            let line = format!("{builders}, 57 queued{hold} · {rest}");
            let said = read(&line, 57);
            assert_eq!((said.shown, said.unplaced), (Some(57), vec![]), "{line}");
        }
    }
}
