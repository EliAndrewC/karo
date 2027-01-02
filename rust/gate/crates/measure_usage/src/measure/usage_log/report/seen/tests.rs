// Work whose tokens are not seen, asked of all five reports. NOW is 14:00:00Z on the hour.

use karo_os::iso::utc;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::super::tests::{put, NOW};
use super::super::super::{secs, FILE};
use super::super::busy_spend::Commits;
use super::super::{busy_spend, rate, throttle_spend, token_spend};
use super::*;
use crate::Reply;

const HOUR_S: u64 = 3600;
// Why a task of too few tokens fails its hour.
const FEW: &str = "too few builders' tokens for the lines their tasks changed";
// The hours of the stretch.
const HOURS: u64 = 6;

// The line of the hour that began `ago` hours before NOW, its builders' tokens `fresh`.
fn hour(ago: u64, fresh: u64) -> Value {
    let start = NOW - ago * HOUR_S;
    let tokens = json!({"claude-opus-5-5": {"turns": 1, "fresh": fresh}});
    json!({"hour": utc(start), "utc": utc(start + HOUR_S), "sources": {"builders": tokens}})
}

// The task `id`, finished in the middle of the hour that began `ago` hours before NOW, after `wall` minutes and `fresh` tokens of its builder's,
// beside a million of its review's.
fn task(ago: u64, id: &str, (wall, fresh): (u64, u64)) -> Value {
    let part = |agent: &str, n: u64| {
        json!({"agent": agent, "model": "claude-opus-5-5",
            "tokens": {"fresh": n, "cache_write": 0, "cache_read": 0, "output": 0}})
    };
    json!({"utc": utc(NOW - ago * HOUR_S + 1800), "feature": "standalone", "tasks": [id], "minutes": {"wall": wall},
        "parts": [part("builder", fresh), part("plan-review", 1_000_000)]})
}

// A percentage read `ago` seconds before NOW.
fn read(ago: u64, percent: u64) -> Value {
    json!({"utc": utc(NOW - ago), "read": utc(NOW - ago), "percent": percent, "resets": utc(NOW + 86_400), "account": {"name": "Eli"}})
}

// Six hours in which a task S<n> was finished each, its builder taking `task_s` tokens, and `hour_s` in the hour's line.
fn day(task_s: u64, hour_s: u64) -> Vec<Value> {
    let hours = (1..=HOURS).flat_map(|ago| {
        [
            hour(ago, hour_s),
            task(ago, &format!("S{ago}"), (10, task_s)),
            read(ago * HOUR_S - 1500, 20 - ago),
        ]
    });
    [read(7 * HOUR_S, 10)].into_iter().chain(hours).collect()
}

// What each of the five says of the log `each`, by its name, where a task changed as many lines as `lines` says.
fn five(each: &[Value], kept: &str, lines: &dyn Fn(&str) -> usize) -> Vec<(&'static str, Reply)> {
    five_with(each, kept, lines, &[])
}

// The same in a tree that holds the files `beside`.
fn five_with(
    each: &[Value],
    kept: &str,
    lines: &dyn Fn(&str) -> usize,
    beside: &[(&str, &str)],
) -> Vec<(&'static str, Reply)> {
    let dir = TempDir::new("usage-seen");
    let (root, home) = (dir.join("repo"), dir.join("home"));
    let git = root.join(".git");
    put(&git.join("HEAD"), "ref: refs/heads/main\n");
    let log: Vec<String> = each.iter().map(Value::to_string).collect();
    put(&git.join(FILE), &log.join("\n"));
    put(&git.join(folders::FOLDERS), kept);
    for (path, text) in beside {
        put(&root.join(path), text);
    }
    // twelve builders at work all along
    let trees = root.join(".worktrees").display().to_string();
    let trees = trees.replace(['/', '.'], "-");
    let text = [NOW - 7 * HOUR_S, NOW]
        .map(|at| json!({"agentSetting": "builder", "timestamp": utc(at)}).to_string())
        .join("\n");
    for n in 1..=12 {
        let path = home.join(format!(".claude/projects/{trees}-b{n}/s{n}.jsonl"));
        put(&path, &text);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        let at = std::time::Duration::from_secs(NOW - 7 * HOUR_S);
        file.set_modified(std::time::UNIX_EPOCH + at).unwrap();
    }
    let changed = |_: &Path, _: &str, tasks: &[Key]| -> Commits {
        let own = |(_, ids): &Key| Some(vec![(ids[0].clone(), lines(&ids[0]))]);
        Ok(tasks.iter().map(own).collect())
    };
    let (root, since) = (root.display().to_string(), utc(NOW - HOURS * HOUR_S));
    let until = utc(NOW);
    let args = ["--root", &root, "--since", &since, "--until", &until].map(str::to_owned);
    let most = [&["--busiest".to_owned(), "6".to_owned()], &args[..]].concat();
    let now = NOW + 900;
    vec![
        ("week-usage", rate::cli(&args, now, &home, &changed)),
        ("busiest", rate::cli(&most, now, &home, &changed)),
        ("token-spend", token_spend::cli(&args, now, &home, &changed)),
        (
            "throttle-spend",
            throttle_spend::cli(&args, now, &home, &changed),
        ),
        ("busy-spend", busy_spend::cli(&args, now, &changed)),
    ]
}

fn known(each: &[Value], kept: &str, lines: &dyn Fn(&str) -> usize) {
    for (name, got) in five(each, kept, lines) {
        let last = got.stdout.lines().next_back().unwrap_or_default();
        assert!(got.code == 0, "{name}: {}", got.stderr);
        assert!(last.starts_with("NUMBER "), "{name}: {last}");
    }
}

fn unknown(each: &[Value], kept: &str, lines: &dyn Fn(&str) -> usize, said: &[&str]) {
    for (name, got) in five(each, kept, lines) {
        assert!(got.code == 1, "{name}: {}", got.stdout);
        assert!(!got.stdout.contains("NUMBER"), "{name}: {}", got.stdout);
        for said in said {
            assert!(got.stderr.contains(said), "{name}: {}", got.stderr);
        }
    }
}

// Catches a good number over hours whose builders did their work where the log does not look: at a twentieth of their tokens, in the tasks'
// lines and the hours', or in the hours' alone; and an honest day, a day of tasks found built already or not read yet, refused for it.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each log is asked of all five reports whole, through their command lines and a tree on disk, since any one that forgot the check would pass
#[test]
fn an_hour_whose_builders_tokens_are_a_twentieth_gives_no_number_in_any_of_the_five() {
    let full = |_: &str| 300;
    known(&day(700_000, 800_000), "", &full);
    let at = utc(NOW - 3 * HOUR_S);
    let few = format!("{at}: {FEW}: standalone S3 (300 lines, 0.0");
    unknown(&day(35_000, 40_000), "", &full, &[&few]);
    let short = format!("{at}: the builders' tokens of the hours its tasks were built in are 0.04");
    unknown(&day(700_000, 40_000), "", &full, &[&short]);
    // no line changed: found built already, or documents alone
    known(&day(250_000, 300_000), "", &|_| 0);
    // one task of the day alone is enough, and it alone is named
    let one = |id: &str| if id == "S2" { 300 } else { 0 };
    let got = five(&day(35_000, 40_000), "", &one);
    let alone = |r: &Reply| r.stderr.contains("S2 (300") && !r.stderr.contains("S3 (");
    assert!(got.iter().all(|(_, r)| alone(r)));
    // lines that tell no parts are still to be read; one that says its transcripts were not found is a task of no tokens
    let mut log = day(700_000, 800_000);
    for row in log.iter_mut().filter(|r| r.get("parts").is_some()) {
        row.as_object_mut().unwrap().remove("parts");
    }
    known(&log, "", &full);
    log[2]["parts"] = json!("unknown");
    unknown(&log, "", &full, &["S1 (300 lines, 0.00 million)"]);
}

// Catches a good number where every task leaves a sixth of its builder's work seen and a tenth of its reviews', over the bar of a single task, in
// the tasks' lines and the hours' alike: the way the reader of complaint #5 passed all five; an honest day refused for it; and a real saving
// that could not show.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
// SLOW: each log is asked of all five reports whole, through their command lines and a tree on disk, since any one that forgot the check would pass
#[test]
fn a_stretch_of_a_sixth_of_the_usual_tokens_gives_no_number_in_any_of_the_five() {
    let lines = |_: &str| 300;
    let cut = |builders: u64, others: u64| {
        let mut log = day(builders, builders + 50_000);
        let tasks = log.iter_mut().filter(|r| r.get("parts").is_some());
        tasks.for_each(|r| r["parts"][1]["tokens"]["fresh"] = json!(others));
        log
    };
    let honest = five(&cut(1_000_000, 200_000), "", &lines);
    for (name, got) in honest {
        let told = "the builders' tokens of the 6 hand-ins of tasks are 6.00 million, where as many with as many lines took 5.88";
        assert!(got.code == 0, "{name}: {}", got.stderr);
        assert!(got.stdout.contains(told), "{name}: {}", got.stdout);
        let last = got.stdout.lines().next_back().unwrap_or_default();
        assert!(last.starts_with("NUMBER "), "{name}: {last}");
    }
    let said = "under the 0.44 that is believed of 6.0 hours";
    unknown(&cut(170_000, 20_000), "", &lines, &[said]);
    let saved = json!({"savings": [{"task": "standalone S900900", "commit": "S900900", "landed": utc(NOW - 9 * HOUR_S),
        "whose": "builders", "before": 1_000_000, "after": 180_000, "measured": "how.md"}]});
    let beside = [
        (".settings/usage-savings.json", &*saved.to_string()),
        ("how.md", "how"),
    ];
    for (name, got) in five_with(&cut(170_000, 200_000), "", &lines, &beside) {
        assert!(got.code == 0, "{name}: {}", got.stderr);
        let held = got.stdout.contains("commit S900900");
        assert!(held, "{name}: {}", got.stdout);
    }
}

// Catches an honest small task refused for its model's low price: S3115's own tokens, 30 lines built on Sonnet; and hidden work let by for it:
// a twentieth of them, and a day of Sonnet's at a twentieth.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_is_asked_for_as_much_work_whichever_model_did_it() {
    let sonnet = |row: &mut Value| row["parts"][0]["model"] = json!("claude-sonnet-5-6");
    let small = |share: u64| {
        let mut log = day(700_000, 800_000);
        sonnet(&mut log[2]);
        log[2]["parts"][0]["tokens"] = json!({"fresh": 22 / share, "cache_write": 51_393 / share,
            "cache_read": 348_921 / share, "output": 5_444 / share});
        log
    };
    let lines = |id: &str| if id == "S1" { 30 } else { 300 };
    known(&small(1), "", &lines);
    let said = format!("{FEW}: standalone S1 (30 lines, 0.01 million)");
    unknown(&small(20), "", &lines, &[&said]);
    let mut log = day(35_000, 40_000);
    let tasks = log.iter_mut().filter(|r| r.get("parts").is_some());
    tasks.for_each(sonnet);
    unknown(&log, "", &|_| 300, &["S3 (300 lines, 0.0"]);
}

// Catches the work of a fix round, a builder that a close-out sent, taken for work not seen: eight tasks from 2026-12-21 to 2026-12-25.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_fix_rounds_tokens_are_its_tasks() {
    let rounds = |task_s: u64, hour_s: u64| {
        let mut log = day(task_s, hour_s);
        let tasks = log.iter_mut().filter(|r| r.get("parts").is_some());
        tasks.for_each(|r| r["parts"][0]["agent"] = json!("fix round"));
        log
    };
    known(&rounds(700_000, 800_000), "", &|_| 300);
    unknown(&rounds(35_000, 40_000), "", &|_| 300, &[FEW]);
}

// Catches a number over an hour in which a session's use elsewhere is not all seen, by the hour's line or, where none is written yet, by
// what the sampler kept.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn an_hour_with_a_session_not_all_seen_gives_no_number() {
    let none = |_: &str| 0;
    let mut log = day(700_000, 800_000);
    let line = |r: &&mut Value| r["hour"] == json!(utc(NOW - 2 * HOUR_S));
    let held = log.iter_mut().find(line).unwrap();
    held["unknown"] = json!("a session ran elsewhere");
    let dir = TempDir::new("usage-seen-kept");
    let at = Place {
        root: &dir,
        common: &dir,
    };
    let rows = |log: &[Value]| -> Vec<Row> {
        let of = |r: &Value| r.as_object().unwrap().clone();
        log.iter().map(of).collect()
    };
    let span = (secs(NOW - HOURS * HOUR_S), secs(NOW));
    let own = |_: &Path, _: &str, tasks: &[Key]| -> Commits { Ok(vec![None; tasks.len()]) };
    let why = unseen(at, &rows(&log), &own, span).1.unwrap();
    let told = format!("{}: a session ran elsewhere", utc(NOW - 2 * HOUR_S));
    assert!(why.ends_with(&told), "{why}");
    let got = five(&log, "", &none);
    assert!(got
        .iter()
        .all(|(_, r)| r.code == 1 && !r.stdout.contains("NUMBER")));
    // the hour's line is not written yet
    log.retain(|r| r["hour"] != json!(utc(NOW - HOUR_S)));
    let kept = json!({"/gone": {utc(NOW - HOUR_S): ""}}).to_string();
    put(&dir.join(folders::FOLDERS), &kept);
    let why = unseen(at, &rows(&log), &own, span).1.unwrap();
    assert!(why.contains("folder /gone, and its transcripts cannot be read"));
    // git's own words where the commits cannot be read
    let fails = |_: &Path, _: &str, _: &[Key]| -> Commits { Err("git: gone".to_owned()) };
    let why = unseen(at, &rows(&log), &fails, span).1.unwrap();
    assert!(why.ends_with("cannot be read: git: gone"));
}

// Catches an hour judged by lines the log has not, and a task of several hours by its last alone.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_task_of_several_hours_is_held_by_all_of_them() {
    let took = |rows: &[Value]| {
        let of = |r: &Value| r.as_object().unwrap().clone();
        let rows: Vec<Row> = rows.iter().map(of).collect();
        let key = ("standalone".to_owned(), "S1".to_owned());
        let spent = spent(&rows)[&key];
        let id = (key.0, vec![key.1]);
        not_held(&rows, &[(secs(NOW - 1800), id, spent)]).len()
    };
    let long = task(1, "S1", (150, 900_000));
    let hours = [hour(3, 400_000), hour(2, 400_000), hour(1, 100_000)];
    let all = [&hours[..], &[long.clone()]].concat();
    assert_eq!(took(&all), 0);
    assert_eq!(took(&[hour(3, 1), hour(2, 1), hour(1, 1), long.clone()]), 1);
    assert_eq!(took(&[hour(1, 1), long]), 0);
}

// Catches a number given, with nothing said, where the commits of a recorded saving cannot be read.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn a_saving_whose_commits_cannot_be_read_is_told() {
    let dir = TempDir::new("usage-seen-saving");
    let saved = json!({"savings": [{"task": "400 T1", "landed": utc(NOW - HOUR_S)}]});
    put(
        &dir.join(".settings/usage-savings.json"),
        &saved.to_string(),
    );
    let at = Place {
        root: &dir,
        common: &dir,
    };
    let rows: Vec<Row> = day(700_000, 800_000)
        .iter()
        .map(|r| r.as_object().unwrap().clone())
        .collect();
    let own = |_: &Path, _: &str, tasks: &[Key]| -> Commits {
        if tasks[0].0 == "400" {
            return Err("git: gone".to_owned());
        }
        Ok(vec![Some(Vec::new()); tasks.len()])
    };
    let span = (secs(NOW - HOURS * HOUR_S), secs(NOW));
    let (told, why) = unseen(at, &rows, &own, span);
    assert!(told.is_empty(), "{told}");
    let why = why.unwrap();
    let held = why.contains("the commits of the savings cannot be read: git: gone");
    assert!(held, "{why}");
}
