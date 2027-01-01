// The keys' month by the GM's clock: 11:59 PM Eastern on a month's last day and 12:01 AM on the 1st, in winter and in summer time.

use super::{of, turn};

// Catches the month turned at midnight UTC, or by one offset the year round.
// Asserts BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over.
#[test]
fn the_month_turns_at_a_minute_past_midnight_eastern() {
    for (before, after, old, new) in [
        (
            "2027-01-01T04:59:00Z",
            "2027-01-01T05:01:00Z",
            "2026-12",
            "2027-01",
        ),
        (
            "2027-03-01T05:00:59Z",
            "2027-03-01T05:01:00Z",
            "2027-02",
            "2027-03",
        ),
        (
            "2027-04-01T03:59:00Z",
            "2027-04-01T04:01:00Z",
            "2027-03",
            "2027-04",
        ),
        (
            "2027-07-01T03:59:00Z",
            "2027-07-01T04:01:00Z",
            "2027-06",
            "2027-07",
        ),
        (
            "2026-11-01T03:59:00Z",
            "2026-11-01T04:01:00Z",
            "2026-10",
            "2026-11",
        ),
        (
            "2026-12-01T04:59:00Z",
            "2026-12-01T05:01:00Z",
            "2026-11",
            "2026-12",
        ),
    ] {
        assert_eq!((of(before).as_str(), of(after).as_str()), (old, new));
    }
    assert_eq!(turn("2027-01"), "2027-01-01T05:01:00Z");
    // what is no time names itself
    assert_eq!(["", "x"].map(of), ["", "x"]);
}
