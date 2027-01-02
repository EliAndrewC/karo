// A piece of work's points of the week, over logs written here.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};
use std::fmt::Write as _;

use super::super::super::tests::{put, NOW};
use super::super::super::FILE;
use super::super::on_keys::tests::{days, paid};
use super::*;

#[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
fn secs(t: u64) -> f64 {
    t as f64
}

fn week(ago: u64, percent: u64) -> Value {
    json!({"utc": utc(NOW - ago), "read": utc(NOW - ago), "percent": percent, "resets": utc(NOW + 86_400), "account": {"name": "Eli"}})
}

fn task(ago: u64, feature: &str, id: &str, fresh: u64) -> Value {
    json!({"utc": utc(NOW - ago), "feature": feature, "tasks": [id], "parts": [{"model": "claude-opus-5-5", "tokens": {"fresh": fresh}}]})
}

fn spent(each: &[Value]) -> Option<Spend> {
    spent_in(each, 1000)
}

// What feature 532 spent in the last `back` seconds.
fn spent_in(each: &[Value], back: u64) -> Option<Spend> {
    let dir = TempDir::new("spend");
    let text: String = each.iter().fold(String::new(), |mut folded, r| {
        let _ = writeln!(folded, "{r}");
        folded
    });
    put(&dir.join(FILE), &text);
    let own = |n: &str| n.starts_with("532 ");
    // beside another work's longer stretch, which moves nothing
    let asks: [Ask; 2] = [
        (secs(NOW - back - 5400), &|_| true),
        (secs(NOW - back), &own),
    ];
    let mut got = since((&dir, &dir.join("home")), secs(NOW), &asks);
    got.pop().unwrap()
}

// Would catch: work before the price was told counted, a repair of the work left out, another feature's counted as its own, or a week
// nobody read told as nothing spent.
// Asserts WORK_PRICED_BEFORE_START.spend_beside_share.
#[test]
fn the_points_are_the_weeks_rise_by_the_works_share_of_the_tokens() {
    assert_eq!(spent(&[task(500, "532", "T01", 10)]), None);
    let mut mend = task(300, "main", "r7", 100);
    mend["for"] = json!(["T01", "532:T02"]);
    let got = spent(&[
        week(2000, 40),
        task(1500, "532", "T01", 9000),
        week(900, 42),
        task(800, "532", "T02", 500),
        mend,
        task(200, "standalone", "S1", 200),
        week(100, 50),
    ]);
    let got = got.unwrap();
    assert_eq!((got.points, got.risen, got.share), (7.5, 10.0, 0.75));
    assert_eq!(got.finished, BTreeSet::from(["532 T02".to_owned()]));
    let none = spent(&[week(900, 42)]).unwrap();
    assert_eq!((none.points, none.share), (0.0, 0.0));
}

// Catches a feature's spend that falls because its builders ran on a key, and one told as whole where a launch's tokens are not known.
// Asserts WORK_PRICED_BEFORE_START.spend_beside_share.
#[test]
fn what_a_key_paid_for_counts_as_the_points_it_would_have_been() {
    let spend = |rise: u64, key: Value| {
        let mut log = days([0, rise, 0]);
        log.extend([
            key,
            task(5000, "532", "T01", 300),
            task(4000, "537", "T01", 100),
        ]);
        spent_in(&log, 3 * 3600).unwrap()
    };
    let of = |s: &Spend| (s.points, s.risen, s.on_keys, s.share);
    let login = spend(4, paid(2, 0, &[]));
    assert_eq!(of(&login), (3.0, 4.0, 0.0, 0.75));
    let key = spend(0, paid(2, 40, &[]));
    assert_eq!(of(&key), (3.0, 0.0, 4.0, 0.75));
    assert_eq!((login.unknown, key.unknown), (None, None));
    let least = spend(4, paid(2, 40, &["a start"]));
    assert_eq!(of(&least), (6.0, 4.0, 4.0, 0.75));
    assert!(least.unknown.unwrap().ends_with("unknown: a start"));
}
