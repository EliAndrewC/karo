// `make week-usage` over hours that a key paid for, through its command line. NOW is 14:00:00Z on the hour.

use karo_lane_facts::launched;
use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::tests::{put, row, NOW};
use super::super::super::FILE;
use super::super::busy_spend::{Commits, Key};
use super::super::rate;
use super::*;
use crate::Reply;

const H: u64 = 3600;
const MODEL: &str = "claude-opus-5-5";

fn read_at(ago_s: u64, percent: u64) -> Value {
    let at = utc(NOW - ago_s);
    json!({"utc": at, "read": at, "percent": percent, "resets": utc(NOW + 24 * H), "account": {"name": "Eli"}})
}

// The line of the hour that began `ago` hours before NOW.
pub(in super::super) fn hour(ago: u64, millions: u64) -> Value {
    let start = NOW - ago * H;
    let models = json!({MODEL: {"turns": 1, "fresh": millions * 1_000_000}});
    json!({"hour": utc(start), "utc": utc(start + H), "sources": {"builders": models}})
}

// Three days before, each of which tells a point at 10 million tokens, and the last three hours, read each hour.
pub(in super::super) fn days(rises: [u64; 3]) -> Vec<Value> {
    let mut log = Vec::new();
    for (n, ago) in [86, 62, 38].into_iter().enumerate() {
        let level = 10 * n as u64;
        log.extend([
            read_at((ago + 1) * H, level),
            hour(ago, 100),
            read_at((ago - 1) * H, level + 10),
        ]);
    }
    let mut level = 30;
    for (n, rise) in rises.into_iter().enumerate() {
        // each point at a reading of its own, the first after one as the hour began
        let each = (0..=rise).filter(|_| rise > 0);
        log.extend(each.map(|i| read_at((3 - n as u64) * H - i * 300, level + i)));
        level += rise;
        log.push(read_at((2 - n as u64) * H + 60, level));
    }
    log
}

// A launch on a key an hour and a half before NOW.
fn launch(tree: &str) -> Value {
    json!({"utc": utc(NOW - 5400), "tree": tree, "account": "eli"})
}

// The line of the hour that began `ago` hours before NOW, a key having paid for `millions` of its tokens, and the launches `lost`.
pub(in super::super) fn paid(ago: i64, millions: u64, lost: &[&str]) -> Value {
    let start = NOW.checked_add_signed(-ago * 3600).unwrap();
    let models = json!({MODEL: {"turns": 1, "fresh": millions * 1_000_000}});
    json!({"hour": utc(start), "utc": utc(start + H), "sources": {"builders": models}, FIELD: {"models": models, "lost": lost}})
}

// What the command answers of the last three hours less `cut` seconds, in its two forms, with the log `log`, the launches `lane` and a
// transcript in the tree `/t` that took `fresh` million tokens of `model` in the hour before the last.
fn ask(log: &[Value], lane: &[Value], (model, fresh): (&str, u64), cut: u64) -> [Reply; 2] {
    let dir = TempDir::new("on-keys");
    let (root, home) = (dir.join("repo"), dir.join("home"));
    let git = root.join(".git");
    let text = |rows: &[Value]| {
        let rows: Vec<String> = rows.iter().map(Value::to_string).collect();
        rows.join("\n")
    };
    put(&git.join("HEAD"), "ref: refs/heads/main\n");
    put(&git.join(FILE), &text(log));
    put(&launched::path(&git), &text(lane));
    let usage = json!({"input_tokens": fresh * 1_000_000});
    let message = json!({"id": "a", "model": model, "usage": usage});
    let line = row(NOW - 5390, json!({"type": "assistant", "message": message}));
    put(&home.join(".claude/projects/-t/s.jsonl"), &line);
    let changed = |_: &Path, _: &str, tasks: &[Key]| -> Commits { Ok(vec![None; tasks.len()]) };
    let (root, since, until) = (root.display().to_string(), utc(NOW - 3 * H), utc(NOW - cut));
    let args = ["--root", &root, "--since", &since, "--until", &until].map(str::to_owned);
    let most = [&["--busiest".to_owned(), "1".to_owned()], &args[..]].concat();
    [&args[..], &most].map(|a| rate::cli(a, NOW + 900, &home, &changed))
}

fn numbers(got: &[Reply; 2]) -> [&str; 2] {
    [0, 1].map(|n| {
        assert_eq!(got[n].code, 0, "{}", got[n].stderr);
        got[n].stdout.lines().next_back().unwrap_or_default()
    })
}

// Catches a number that falls because a key paid, and the two kinds of points told as one.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_same_tokens_give_the_same_figure_whether_the_login_or_a_key_paid() {
    let login = ask(&days([0, 6, 0]), &[], (MODEL, 60), 0);
    let key = ask(&days([0, 0, 0]), &[launch("/t")], (MODEL, 60), 0);
    let wanted = ["NUMBER 2.00 WORK 0", "NUMBER 6.00 WORK 0.0"];
    assert_eq!(numbers(&login), wanted);
    assert_eq!(numbers(&key), wanted);
    for got in &key {
        let told = "took 60.00 million weighted tokens, which raise no percentage: 6.00 points' worth, beside 0.00 points read. A point went with 10.00 million weighted tokens in the middle of 3 days";
        assert!(got.stdout.contains(told), "{}", got.stdout);
    }
    let at = utc(NOW - 2 * H);
    assert!(key[0].stdout.contains(&format!("| {at} | 0 | 6.00 | 0 |")));
    assert!(key[1]
        .stdout
        .contains(&format!("| {at} | 0.00 |  | 6.00 | yes |")));
    for got in &login {
        assert!(!got.stdout.contains("Builders on an API key"));
    }
    // both in one hour are added, and the week's own end is foretold from what was read alone
    let both = ask(&days([0, 3, 0]), &[launch("/t")], (MODEL, 30), 0);
    assert_eq!(numbers(&both), wanted);
    let held = both[0].stdout.contains("would stand at 57%");
    assert!(held, "{}", both[0].stdout);
}

// Catches a good number over a stretch whose key spending is not known.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// Asserts TASK_USAGE_LOGGED.unread_is_unknown.
#[test]
fn a_launch_with_no_transcript_or_no_day_to_price_by_gives_no_number() {
    let none = |got: [Reply; 2], why: &str| {
        for got in got {
            assert!(got.code == 1 && got.stderr.contains(why), "{}", got.stderr);
            assert!(!got.stdout.contains("NUMBER"), "{}", got.stdout);
        }
    };
    let lane = [launch("/t"), launch("/gone")];
    let named = format!("{} on eli's key in /gone", utc(NOW - 5400));
    none(ask(&days([0, 0, 0]), &lane, (MODEL, 60), 0), &named);
    let read = [read_at(4 * H, 30), read_at(2 * H + 60, 30), read_at(60, 30)];
    let why = "No day of the 30 before tells how many tokens a point of the week goes with, so";
    none(ask(&read, &lane[..1], (MODEL, 60), 0), why);
}

// Catches the key's share forgotten once the transcripts are deleted, one counted beside the line that keeps it, the whole of an hour the
// stretch holds half of, an hour with no reading left out of the busiest, and a model weighed as another that is not named.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn what_an_hours_line_keeps_stands_for_its_transcripts_by_the_part_of_the_hour_asked() {
    let kept = |ago: u64, own: Value| {
        let mut line = hour(ago, 60);
        line[FIELD] = own;
        line
    };
    let models =
        |n: u64| json!({"models": {MODEL: {"turns": 1, "fresh": n * 1_000_000}}, "lost": []});
    let gone = json!({"models": {}, "lost": ["a start"]});
    let mut log = days([0, 0, 0]);
    log.extend([kept(2, gone), kept(2, models(40)), kept(1, models(80))]);
    let half = ask(&log, &[launch("/t")], (MODEL, 60), H / 2);
    assert_eq!(
        numbers(&half),
        ["NUMBER 3.20 WORK 0", "NUMBER 4.00 WORK 0.0"]
    );
    // no percentage read in the hour that a key paid for
    let mut unread = days([0, 0, 0]);
    unread.retain(|r| *r != read_at(H + 60, 30));
    let got = ask(&unread, &[launch("/t")], ("claude-new-9", 60), 0);
    assert_eq!(numbers(&got)[1], "NUMBER 6.00 WORK 0.0");
    let named = "No price is known for claude-new-9";
    assert!(got[1].stdout.contains(named), "{}", got[1].stdout);
}

// Catches stretches read together of which a later one holds what an earlier one alone does.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn stretches_read_at_once_each_begin_at_their_own_start() {
    let dir = TempDir::new("on-keys-each");
    let (common, home) = (dir.join("repo/.git"), dir.join("home"));
    put(&launched::path(&common), &launch("/t").to_string());
    let usage = json!({"input_tokens": 60_000_000});
    let message = json!({"id": "a", "model": MODEL, "usage": usage});
    let line = row(NOW - 5390, json!({"type": "assistant", "message": message}));
    put(&home.join(".claude/projects/-t/s.jsonl"), &line);
    let rows = days([0, 0, 0]);
    let rows: Vec<Row> = rows.iter().filter_map(|r| r.as_object().cloned()).collect();
    let now = karo_os::iso::epoch(&utc(NOW));
    // both later starts lie in the hour of the message, one before it and one after
    let froms = [3.0 * HOUR, 5395.0, 5300.0].map(|back| now - back);
    let all = OnKeys::each((&common, &home), &rows, (&froms, now));
    let points: Vec<f64> = all.iter().map(OnKeys::points).collect();
    assert_eq!(points, [6.0, 6.0, 0.0]);
    assert!(all.iter().all(|k| k.unknown().is_none()));
}
