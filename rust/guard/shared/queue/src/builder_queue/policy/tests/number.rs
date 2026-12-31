// The number that orders the queue where the record names no class: the points of what a task is, its saving in proportion, its age.

use super::super::benefit::{of, value};
use super::super::place::{filed, Kind, Points, Worth};
use super::*;

fn worth(title: &str, types: &str) -> Worth {
    Worth::of(title, types, false)
}

fn number(title: &str) -> u64 {
    worth(title, "").number(&Points::default(), 0).0
}

// Would catch time and tokens told as one sum, a fraction that lowers a place or is rounded away, a percent taken for a share, and a saving not said read as 0 or as none.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_larger_saving_never_stands_lower_and_no_fraction_of_it_is_lost() {
    for unit in ["%/week", "min/day", "turns/day"] {
        let all = ["0", "0.01", "0.1", "0.4", "0.5", "1", "5", "20", "100"]
            .map(|n| number(&format!("[benefit: {n} {unit}, GUESS] x")));
        assert!(all.windows(2).all(|w| w[0] < w[1]), "{unit}: {all:?}");
    }
    let above = |n: &str| number(&format!("[benefit: {n} %/week, GUESS] x")) - 300_000_000;
    let ten = [above("0.1") * 10, above("1") * 10];
    assert_eq!(ten, [above("1"), above("10")]);
    let both = number("[benefit: 100 min/day + 1 %/week, GUESS] x") - 300_000_000;
    assert_eq!(both, 30_000_000);
    let unsaid = Worth::of("[perf] x", "", true).number(&Points::default(), 0);
    assert_eq!(unsaid.0, 300_000_000);
    assert!(unsaid.1.contains("size not said"), "{}", unsaid.1);
    let nought = worth("[benefit: 0 %/week, GUESS] x", "").number(&Points::default(), 0);
    assert_eq!(nought.1, "number 300 (saving)");
    let p = Points {
        age_100: 5.0,
        ..Points::default()
    };
    let all = worth("[benefit: 1 %/week, GUESS] x", "").number(&p, 50);
    assert_eq!(all.1, "number 322.5 (saving, tokens 20, age 2.5)");
    let parts = worth("[benefit: 50 min/day + 1 %/week, GUESS] x", "").number(&p, 0);
    assert_eq!(parts.1, "number 325 (saving, tokens 20, time 5)");
}

// Would catch tokens said alone read as a time of 0, and each malformed form taken for a figure.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_percent_of_a_week_is_read_alone_and_beside_a_time() {
    let b = of("[benefit: 0.5 %/week, GUESS] x").unwrap();
    assert_eq!((b.time, b.week, b.said_minutes()), (None, Some(0.5), None));
    assert_eq!((b.minutes(), b.said()), (0.0, "0.5 %/week".to_owned()));
    let b = of("[benefit: 4 turns/day + 2 %/week, GUESS] x").unwrap();
    assert_eq!(b.said(), "4 turns/day + 2 %/week");
    for (inside, why) in [
        ("101 %/week, G", "more than 100 percent"),
        ("1 %/week + 2 %/week, G", "one unit twice"),
        ("1 min/day + 2 turns/day, G", "one unit twice"),
        ("0.5 week, G", "nor %/week"),
        ("0.5%/week, G", "no unit"),
    ] {
        assert!(value(inside).unwrap_err().contains(why), "{inside}");
    }
}

// Would catch a kind read wrongly from the severity, the tags or the types.
// Asserts BUILDER_SCHEDULING_POLICY.perf_by_benefit.
#[test]
fn a_task_counts_as_the_most_pressing_thing_it_is() {
    for (title, types, want) in [
        (
            "[bugfix] [severity: critical 2026-12-28] x",
            "Speed-up",
            Kind::Critical,
        ),
        (
            "[bugfix] [severity: showstopper 2026-12-28] x",
            "",
            Kind::Critical,
        ),
        ("[bugfix] [severity: major 2026-12-28] x", "", Kind::Bug),
        ("[bugfix] filed before the field", "", Kind::Bug),
        ("[bugfix] [severity: theoretical] x", "", Kind::Theoretical),
        (
            "[bugfix] [severity: theoretical] x",
            "Lane, Token-efficiency",
            Kind::Saving,
        ),
        ("x", "Lane, Speed-up", Kind::Saving),
        ("x", "Measurement", Kind::Measurement),
        ("[measurement] x", "", Kind::Measurement),
        ("[bugfix] measure x", "Measurement", Kind::Measurement),
        (
            "[benefit: 3 min/day, G] x",
            "Measurement",
            Kind::Measurement,
        ),
        ("x", "Lane", Kind::Rest),
    ] {
        assert_eq!(worth(title, types).kind, want, "{title} {types}");
    }
    let two = worth("x", "").or(worth("[benefit: 3 min/day, G] x", ""));
    assert_eq!((two.kind, two.minutes), (Kind::Saving, Some(3_000_000)));
}

// Would catch the order of the kinds lost, an old task never moving up, and age read from a feature's id.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn the_kinds_stand_in_the_order_of_their_points_and_age_lifts_a_task() {
    let p = Points {
        age_100: 5.0,
        ..Points::default()
    };
    let of = |kind| Worth {
        kind,
        ..Worth::default()
    };
    let all = [
        Kind::Critical,
        Kind::Measurement,
        Kind::Saving,
        Kind::Bug,
        Kind::Rest,
        Kind::Theoretical,
    ]
    .map(|k| of(k).number(&p, 0));
    assert!(all.windows(2).all(|w| w[0].0 > w[1].0), "{all:?}");
    assert_eq!(all[4].1, "number 100 (other work)");
    assert!(of(Kind::Theoretical).number(&p, 2_001).0 > all[4].0);
    let ids = ["S2451", "S2288a", "T12", "Sx"].map(filed);
    assert_eq!(ids, [Some(2451), Some(2288), None, None]);
}

// Would catch the ranking not asking the number, a slot above it lost, and the older of two alike standing behind the newer.
// Asserts BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn work_ranks_by_its_number_behind_what_stops_everyone() {
    let of = |task: &str, title: &str| Work {
        worth: Worth::of(title, "", false),
        blocking: title.contains("[blocking]"),
        ..work(
            "standalone",
            task,
            Source::Unlisted(filed(task).unwrap()),
            false,
            false,
        )
    };
    let w = vec![
        of("S900", "x"),
        of("S700", "x"),
        of("S901", "[benefit: 0.4 %/week, G] x"),
        of("S902", "[benefit: 0.5 %/week, G] x"),
        of("S903", "[bugfix] [severity: critical 2026-12-28] x"),
        of("S904", "[blocking] x"),
    ];
    let r = rank(&Policy::default(), w, &[], "");
    let ids: Vec<&str> = r.iter().map(|r| r.work.tasks[0].as_str()).collect();
    assert_eq!(ids, ["S904", "S903", "S902", "S901", "S700", "S900"]);
    assert_eq!(r[1].short, "number 400 (critical bug), then share");
}

// Would catch a task refused at a start for its age alone, a smaller saving let past a larger, and a type not read from the task's file.
// Asserts BUILDER_SCHEDULING_POLICY.departure_refused.
#[test]
fn a_brief_of_a_task_that_only_is_younger_is_no_departure() {
    let (_dir, clone) = world("place-departs", "");
    answered(&clone);
    let at = clone.join("specs/open/standalone-tasks");
    let file = |id: &str, head: &str| {
        put(
            &at.join(format!("{id}.md")),
            &format!("---\nid: {id}\ntitle: a thing\ntype: {head}\n---\n"),
        );
    };
    file("S10", "Lane, Speed-up");
    file("S500", "Lane, Speed-up");
    file("S600", "Lane");
    let one = |id: &str| asked(&clone, "standalone", &[id.to_owned()], &BTreeMap::new());
    let kinds = ["S10", "S500", "S600"].map(|id| one(id).worth.kind);
    assert_eq!(kinds, [Kind::Saving, Kind::Saving, Kind::Rest]);
    let r = Ranking {
        work: rank(&Policy::default(), vec![one("S10"), one("S500")], &[], ""),
        ..Ranking::default()
    };
    assert_eq!(r.work[0].work.name(), "standalone S10");
    let off = |id: &str| departs(&r, &clone, "standalone", &[id.to_owned()]).is_some();
    assert_eq!((off("S500"), off("S600")), (false, true));
}

// Would catch a changed point not read, a misspelled or negative one passed in silence, and points kept beside a named class.
// Asserts BUILDER_SCHEDULING_POLICY.policy_record.
#[test]
fn the_record_s_points_order_the_queue_unless_it_names_a_class() {
    let p = super::super::parse("[points]\nweek_percent = 50\n").unwrap();
    let points = p.points.unwrap();
    assert_eq!((points.week_percent, points.saving), (50.0, 300.0));
    for (text, why) in [
        ("[points]\nweek = 5\n", "unknown field"),
        (
            "[points]\nage_100 = -1\n",
            "age_100 is no number of 0 or more",
        ),
    ] {
        assert!(
            super::super::parse(text).unwrap_err().contains(why),
            "{text}"
        );
    }
    let named = "[[class]]\nname = \"perf\"\nnote = \"the GM\"\n";
    assert_eq!(super::super::parse(named).unwrap().points, None);
}
