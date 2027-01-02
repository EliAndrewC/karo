// The hours an ask states, and whether a page's own are those.

use super::{hours, Fit, Head, Hours, Page};

const HOUR: f64 = 3600.0;
const ASKED: f64 = 1000.0 * HOUR;

// A page of the hours `from` to `to` after the ask, made at `made` after it.
fn page(from: f64, to: f64, made: f64) -> Page {
    let at = |h: f64| ASKED + h * HOUR;
    Page {
        tasks: Vec::new(),
        head: Some(Head {
            from: at(from),
            to: at(to),
            words: String::new(),
        }),
        made: at(made),
    }
}

// Would catch the GM's way of stating hours unread, so that a page of others is only doubtful, or hours read where they stated none.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: the first use compiles each pattern of the hours
#[test]
fn the_hours_are_read_as_the_gm_states_them() {
    let at = |t: &str| karo_os::iso::parse(t).unwrap();
    let cases = [
        (
            "a TTT report for the past ~6 hours, let's say from 3am to 9am",
            Hours::Past(6.0 * HOUR),
        ),
        ("TTT for the last hour", Hours::Past(HOUR)),
        ("TTT for the past couple of days", Hours::Past(48.0 * HOUR)),
        ("TTT for the last three hours", Hours::Past(3.0 * HOUR)),
        ("TTT for the last 30 minutes", Hours::Past(0.5 * HOUR)),
        ("TTT for the last twenty-four hours", Hours::Recent),
        (
            "TTT since the previous TTT breakdown which ended at 2026-12-30T22:09:30Z ?",
            Hours::Since(at("2026-12-30T22:09:30Z")),
        ),
        (
            "TTT from 2026-12-30T22:00Z to 2026-12-30T23:00Z",
            Hours::Between(at("2026-12-30T22:00:00Z"), at("2026-12-30T23:00:00Z")),
        ),
        ("TTT up to 2026-12-30T22:00Z", Hours::Unsaid),
        ("TTT of the tasks since the last report", Hours::SinceLast),
        (
            "a TTT breakdown of all of the tasks that we did overnight",
            Hours::Night,
        ),
        (
            "a TTT breakdown of what we have recently done",
            Hours::Recent,
        ),
        (
            "a TTT report on the tasks worked after those performance changes went in",
            Hours::Recent,
        ),
        ("TTT of the tasks since those landed", Hours::Recent),
        ("the TTT of the last two tasks", Hours::Unsaid),
        (
            "another TTT report after we have addressed all known issues with it",
            Hours::Unsaid,
        ),
    ];
    for (said, is) in cases {
        assert_eq!(hours(said), is, "{said}");
    }
}

// Would catch a page of other hours called an answer, or one of the hours asked for refused.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_page_fits_by_its_own_hours() {
    let now = (ASKED, ASKED + 0.1 * HOUR);
    let fits = |hours, p: &Page| p.fit(hours, now, false, Some(ASKED - 4.0 * HOUR));
    let six = Hours::Past(6.0 * HOUR);
    let broad = Fit::Unsure("a page of many more hours than asked for");
    let old = Fit::Unsure("made before the ask");
    let cases = [
        (six, page(-6.1, 0.0, 0.01), Fit::Covers),
        (six, page(-2.0, 0.0, 0.01), Fit::Other),
        (six, page(-48.0, 0.0, 0.01), broad),
        (
            Hours::Since(ASKED - 5.0 * HOUR),
            page(-5.0, 0.0, 0.01),
            Fit::Covers,
        ),
        (
            Hours::Since(ASKED - 5.0 * HOUR),
            page(-1.0, 0.0, 0.01),
            Fit::Other,
        ),
        (Hours::SinceLast, page(-4.0, 0.0, 0.01), Fit::Covers),
        (Hours::SinceLast, page(-0.5, 0.0, 0.01), Fit::Other),
        (Hours::Night, page(-12.0, 0.0, 0.01), Fit::Covers),
        (Hours::Night, page(-1.0, 0.0, 0.01), Fit::Other),
        (
            Hours::Night,
            page(-12.0, -3.0, 0.01),
            Fit::Unsure("a new page that ends long before the ask"),
        ),
        (Hours::Recent, page(-6.0, -0.5, -0.4), old),
        (
            Hours::Between(ASKED - 9.0 * HOUR, ASKED - 8.0 * HOUR),
            page(-9.0, -8.0, -7.0),
            Fit::Covers,
        ),
        (
            Hours::Between(ASKED - 9.0 * HOUR, ASKED - 8.0 * HOUR),
            page(-9.0, -8.5, 0.01),
            Fit::Other,
        ),
    ];
    for (n, (hours, page, fit)) in cases.into_iter().enumerate() {
        assert_eq!(fits(hours, &page), fit, "{n}");
    }
    let first = page(-0.5, 0.0, 0.01).fit(Hours::SinceLast, now, false, None);
    assert_eq!(first, Fit::Covers);
    let none = Page {
        tasks: Vec::new(),
        head: None,
        made: ASKED + 1.0,
    };
    assert_eq!(
        fits(Hours::Recent, &none),
        Fit::Unsure("its heading gives no hours")
    );
    assert_eq!(none.words(), "hours unread");
    assert_eq!(none.ends(), None);
}
