// The tokens spent an hour, over logs written here. NOW is 14:00:00Z on the hour.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::super::tests::{put, NOW};
use super::super::super::FILE;
use super::super::busy_spend::{Commits, Key};
use super::*;

const HOUR_S: u64 = 3600;

// No task's commits are asked for: the logs here say no builder's tokens.
fn no_task(_: &Path, _: &str, _: &[Key]) -> Commits {
    Err("asked for commits".to_owned())
}

// The line of the hour that began `ago` hours before NOW, `millions` of fresh tokens to each source and model of `of`.
fn hour(ago: u64, of: &[(&str, &str, u64)]) -> Value {
    let start = NOW - ago * HOUR_S;
    let mut sources = json!({});
    for (source, model, millions) in of {
        sources[*source][*model] = json!({"turns": 1, "fresh": millions * 1_000_000});
    }
    json!({"hour": utc(start), "utc": utc(start + HOUR_S), "sources": sources})
}

fn plain(ago: u64, millions: u64) -> Value {
    hour(ago, &[("builders", "claude-opus-5-5", millions)])
}

fn task(ago_s: u64, id: &str) -> Value {
    json!({"utc": utc(NOW - ago_s), "feature": "standalone", "tasks": [id]})
}

fn rows(each: &[Value]) -> Vec<Row> {
    let of = |r: &Value| r.as_object().unwrap().clone();
    each.iter().map(of).collect()
}

// The report from `from` to `to` seconds before NOW, read a quarter of an hour after it.
fn over((from, to): (u64, u64), each: &[Value], starts: &[Start]) -> (String, Option<String>) {
    let span = (secs(NOW - from), secs(NOW - to));
    render(&rows(each), starts, span, secs(NOW + 900))
}

fn number(span: (u64, u64), each: &[Value]) -> String {
    let (out, why) = over(span, each, &[]);
    assert_eq!(why, None);
    out.lines().next_back().unwrap().to_owned()
}

// Catches a source, a model or a price left out, and an hour whose week did not rise passed over.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn every_source_and_model_is_summed_by_its_price_whatever_the_week_did() {
    let both = hour(
        2,
        &[
            ("builders", "claude-opus-5-5", 4),
            ("coordinator", "claude-fable-5-2", 3),
        ],
    );
    // 4 + 3 at twice the price, then 2 of a model with no price of its own; no line reads a percentage
    let log = [
        both,
        hour(1, &[("other", "claude-new-9", 2)]),
        task(5000, "S1"),
    ];
    let (out, why) = over((7200, 0), &log, &[]);
    assert_eq!(why, None);
    assert!(out.ends_with("NUMBER 6.00 WORK 1\n"), "{out}");
    assert!(out.contains("| builders | 4.00 | 33.3% |"), "{out}");
    assert!(out.contains("No price is known for claude-new-9: weighed as claude-opus-5-5."));
    assert!(out.contains("No builder's start on an API key"));
    assert!(out.contains("No day of the 30 before tells"));
}

// Catches a part of an hour counted in the tokens, the tasks or the hours, and a line written again counted twice.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_part_of_an_hour_is_in_no_figure_and_a_line_written_again_counts_once() {
    let log = [
        plain(3, 50),
        plain(2, 9),
        plain(2, 6),
        plain(1, 70),
        task(9000, "before"),
        task(6000, "S1"),
        task(5000, "S1"),
        task(1800, "after"),
    ];
    // from 11:30 to 13:30: the hour 12 alone
    assert_eq!(number((9000, 1800), &log), "NUMBER 6.00 WORK 1");
}

// Catches an unknown hour read as 0.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_hour_the_log_lacks_or_no_whole_hour_gives_no_number() {
    let (out, why) = over((7200, 0), &[plain(1, 6)], &[]);
    let at = utc(NOW - 7200);
    assert!(why.unwrap().contains(&format!("no line for {at}")));
    assert!(out.contains(&format!("| {at} | - | 0 |")) && !out.contains("NUMBER"));
    let (out, why) = over((3000, 0), &[plain(1, 6)], &[]);
    assert!(why.unwrap().contains("no whole finished hour") && !out.contains("NUMBER"));
}

// Catches an hour still open read as one the log lacks.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_hour_not_yet_logged_is_left_out() {
    let span = (secs(NOW - 7200), secs(NOW));
    let (out, why) = render(&rows(&[plain(2, 6)]), &[], span, secs(NOW + 300));
    assert_eq!(why, None);
    assert!(out.ends_with("NUMBER 6.00 WORK 0\n"));
}

// Catches a key's hours left in the tokens a point, where they would make a point look dear.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_point_is_told_by_the_days_without_the_hours_on_a_key() {
    // NOW is 14:00, so yesterday began 38 hours ago, and the day before 62
    let read = |ago: u64, percent: u64| {
        json!({"utc": utc(NOW - ago * HOUR_S), "read": utc(NOW - ago * HOUR_S), "percent": percent,
            "resets": utc(NOW + 48 * HOUR_S), "account": {"name": "Eli"}})
    };
    let log = [
        read(63, 10),
        plain(62, 100),
        read(61, 20),
        plain(38, 60),
        read(37, 40),
        plain(20, 900),
        plain(1, 6),
    ];
    let key = (secs(NOW - 21 * HOUR_S), "eli".to_owned());
    let (out, _) = over((HOUR_S, 0), &log, &[key]);
    let day = |ago: u64| utc(NOW - ago * HOUR_S)[..10].to_owned();
    let told = format!(
        "6.50 million weighted tokens in the middle of 2 days, from 3.00 ({}) to 10.00 ({})",
        day(38),
        day(62)
    );
    assert!(out.contains(&told), "{out}");
    // 6.5 million at the 4 dollars a fresh token of the base model takes; the key's hours hold 900 more, and no start is on record here
    let dir = TempDir::new("a-point");
    let kept: Vec<String> = log
        .iter()
        .filter(|r| **r != plain(20, 900))
        .map(Value::to_string)
        .collect();
    put(&dir.join(FILE), &kept.join("\n"));
    assert_eq!(dollars_of_a_point(&dir, &dir, secs(NOW)), Some(26.0));
}

// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn the_command_reads_the_log_and_both_records_of_starts_on_a_key() {
    let dir = TempDir::new("token-spend");
    let (root, home) = (dir.join("repo"), dir.join("home"));
    put(&root.join(".git/HEAD"), "ref: refs/heads/main\n");
    put(&root.join(".git").join(FILE), &plain(1, 6).to_string());
    let at = utc(NOW - 1800);
    put(
        &home.join(super::super::super::keyed::BY_HAND),
        &format!("{at} julie /t\n{at} julie /u\nno time\n\n"),
    );
    let lane = [json!({"utc": at, "account": "eli"}), json!({"utc": at})].map(|l| format!("{l}\n"));
    put(&launched::path(&root.join(".git")), &lane.concat());
    let ask = |since: u64| {
        let args = [
            "--root",
            &root.display().to_string(),
            "--since",
            &utc(NOW - since),
        ]
        .map(str::to_owned);
        cli(&args, NOW + 900, &home, &no_task)
    };
    let got = ask(HOUR_S);
    assert!(got.code == 0 && got.stdout.ends_with("NUMBER 6.00 WORK 0\n"));
    assert!(got.stdout.contains("1 on eli's, 2 on julie's."));
    let got = ask(2 * HOUR_S);
    assert!(
        got.code == 1
            && got
                .stderr
                .starts_with("token-spend: the usage log has no line")
    );
}

// Catches a number over an hour whose transcripts were not found, and another project's tokens in ours or in no line at all.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_unknown_hour_gives_no_number_and_other_projects_are_told_apart() {
    let model = "claude-opus-5-5";
    let whole = hour(1, &[("builders", model, 2), ("other-projects", model, 5)]);
    let mut unknown = whole.clone();
    unknown["unknown"] = json!(true);
    let over = |each: &[Value]| over((HOUR_S, 0), each, &[]);
    let (out, why) = over(&[unknown.clone(), whole.clone()]);
    assert_eq!(why, None);
    let told = "Other projects' sessions took 5.00 million more in 1 turns: in no figure here.";
    let held = out.contains(told) && out.ends_with("NUMBER 2.00 WORK 0\n");
    assert!(held, "{out}");
    let (out, why) = over(&[whole, unknown]);
    assert!(why
        .unwrap()
        .contains("or one whose transcripts were not found"));
    assert!(!out.contains("NUMBER"), "{out}");
}

// Would catch the stand-in for the commits answering as one that found them.
// Asserts TASK_USAGE_LOGGED.ttt_line_clear_alone.
#[test]
fn the_stand_in_for_the_commits_refuses() {
    assert!(no_task(Path::new("/"), "", &[]).is_err());
}
