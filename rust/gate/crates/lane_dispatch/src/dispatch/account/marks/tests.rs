// How long a refused key stays marked: its month, or a day where it was refused in the month's first two.

use karo_os::tempdir::TempDir;

use super::{mark, standing, FILE};

// Catches a spent key tried again by every start of the month, one never tried again, or credits that came back late lost for the month.
// Asserts BUILDER_ACCOUNT_BY_KNOB.spent_key_passed_over.
#[test]
fn a_refused_key_stays_marked_till_its_month_turns_or_a_day_at_its_start() {
    let t = TempDir::new("key-marks");
    let common = t.path().join(".git");
    // nowhere to write it
    assert!(mark(&common, "eli", "2027-01-01T10:00:00Z").is_err());
    let dir = common.join("karo-lane/agents");
    std::fs::create_dir_all(&dir).unwrap();
    for (refused, now, marked) in [
        // mid-month: to the turn, by the Eastern clock in winter and in summer time
        ("2027-01-15T10:00:00Z", "2027-01-15T10:00:05Z", true),
        ("2027-01-15T10:00:00Z", "2027-02-01T04:59:00Z", true),
        ("2027-01-15T10:00:00Z", "2027-02-01T05:01:00Z", false),
        ("2027-06-15T10:00:00Z", "2027-07-01T03:59:00Z", true),
        ("2027-06-15T10:00:00Z", "2027-07-01T04:01:00Z", false),
        // the 1st and the 2nd: a day; the 3rd: the month
        ("2027-02-01T06:00:00Z", "2027-02-02T05:59:59Z", true),
        ("2027-02-01T06:00:00Z", "2027-02-02T06:00:00Z", false),
        ("2027-02-03T05:00:59Z", "2027-02-04T05:01:00Z", false),
        ("2027-02-03T05:01:00Z", "2027-02-28T05:01:00Z", true),
    ] {
        let _ = std::fs::remove_file(dir.join(FILE));
        mark(&common, "eli", refused).unwrap();
        let got = standing(&common, "eli", now, &|_| false);
        assert_eq!(got.is_some(), marked, "{refused} at {now}");
        // one that had served by then: to the turn, whenever it was refused
        let got = standing(&common, "eli", now, &|at| at == refused);
        let same = super::month::of(now) == super::month::of(refused);
        assert_eq!(got.is_some(), same, "{refused} at {now}, served");
        assert_eq!(standing(&common, "julie", now, &|_| true), None);
    }
    // one refusal read twice is one line
    mark(&common, "eli", "2027-02-03T05:01:00Z").unwrap();
    let text = std::fs::read_to_string(dir.join(FILE)).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
}
