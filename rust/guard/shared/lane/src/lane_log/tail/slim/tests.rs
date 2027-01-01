use serde_json::{json, Value};

use super::super::{enable, rows};
use super::{cut, lists, old};
use karo_os::tempdir::TempDir;

// A log of `lines` at `name` of a directory of its own.
fn log(name: &str, lines: &[Value]) -> (TempDir, std::path::PathBuf) {
    let t = TempDir::new("tail-slim");
    let file = t.path().join(name);
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(&file, text).unwrap();
    (t, file)
}

// Promotion's line `event` of day `day` of December, with `more` fields.
fn check(day: u32, event: &str, more: &Value) -> Value {
    let mut v =
        json!({"utc": format!("2026-12-{day:02}T00:00:00Z"), "event": event, "tier": "check"});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

// Would catch: a long list still in the kept rows, lost to a reader that copies the lines or asks for it, or missed by a token search.
#[test]
fn a_long_list_stands_beside_its_row() {
    let lines = [
        json!({"event": "priority", "list": "run", "was": ["1 T1", "1 T2"], "joined": ["1 T2"]}),
        json!({"event": "move", "move": "run-listed", "tasks": ["1 T3"]}),
        json!({"event": "move", "move": "run-named", "tasks": ["1 T4"]}),
    ];
    let (_t, file) = log("builder-pool.log", &lines);
    enable();
    let kept = rows(&file);
    assert!(kept[0]["was"].is_null() && kept[0]["joined"].is_null() && kept[1]["tasks"].is_null());
    assert_eq!(kept.list(0, "was"), ["1 T1", "1 T2"]);
    assert_eq!(kept.list(1, "tasks"), ["1 T3"]);
    assert_eq!(kept.list(2, "tasks"), ["1 T4"]);
    assert!(kept.list(2, "was").is_empty());
    assert_eq!(crate::lane_log::lines_of(&file), lines);
    let held = crate::lane_log::lines_with(&file, &["\"1 T1\"", "\"1 T3\""]);
    assert_eq!(held, lines[..2]);
}

// Would catch: a list of anything but words cut down to its words.
#[test]
fn a_list_of_more_than_words_stays() {
    let mut v = json!({"event": "direct", "left": ["a", 1]});
    assert!(lists(&mut v).is_empty());
    assert_eq!(v["left"], json!(["a", 1]));
}

// Would catch: a runner's rows holding every finished check of the log's history, or lacking a red run, a repair's move, a hand-in's
// line, a recent check's or a test reported again in the last week; and a process that keeps no log given fewer lines than the log has.
#[test]
fn a_runner_leaves_out_the_old_lines_of_finished_checks() {
    let stays = [
        check(1, "run", &json!({"code": 2})),
        check(1, "recheck", &json!({"code": 2})),
        check(1, "moved", &json!({"repair": "r1"})),
        check(1, "owed", &json!({})),
        json!({"utc": "2026-12-01T00:00:00Z", "event": "start"}),
        check(14, "test-again", &json!({})),
        check(20, "snapshot", &json!({})),
        check(20, "run", &json!({"code": 0})),
        check(20, "moved", &json!({})),
        check(21, "stop", &json!({})),
    ];
    let mut lines = vec![
        check(1, "run", &json!({"code": 0})),
        check(1, "recheck", &json!({"code": 0})),
        check(12, "test-again", &json!({})),
        check(1, "snapshot", &json!({})),
        check(1, "moved", &json!({})),
        json!({"utc": "2026-12-01T00:00:00Z", "event": "knob"}),
    ];
    lines.extend_from_slice(&stays);
    let (_t, file) = log("lane.jsonl", &lines);
    assert_eq!(crate::lane_log::lines_of(&file).len(), lines.len());
    enable();
    assert_eq!(rows(&file).to_vec(), stays);
}

// Would catch: the last move of `develop` or its snapshot left out after days without one, so that what came before it reads as after it
// and the next snapshot has no number to follow; and lines left out of a log with no such move.
#[test]
fn the_last_move_of_develop_bounds_the_cut() {
    let move_of = |day| check(day, "moved", &json!({}));
    let cut_of = |day| check(day, "snapshot", &json!({}));
    let of = |lines: &[Value]| {
        let (_t, file) = log("lane.jsonl", lines);
        cut(&file)
    };
    let end = check(30, "stop", &json!({}));
    let at = |day: u32| Some(format!("2026-12-{day:02}T00:00:00Z"));
    let idle = [
        cut_of(2),
        move_of(2),
        cut_of(9),
        move_of(10),
        cut_of(11),
        end.clone(),
    ];
    assert_eq!(of(&idle), at(9));
    assert_eq!(of(&[cut_of(28), move_of(29), end.clone()]), at(27));
    assert_eq!(of(&[cut_of(30), move_of(30)]), at(27));
    assert_eq!(of(&[move_of(29), end.clone()]), None);
    assert_eq!(of(&[cut_of(29), end]), None);
    assert!(!old(&move_of(10), "2026-12-10T00:00:00Z"));
    assert!(old(&move_of(9), "2026-12-10T00:00:00Z"));
}

// Would catch: a torn last line, as a killed writer leaves, ending the look for the cut.
#[test]
fn a_torn_line_is_passed() {
    let (_t, file) = log(
        "lane.jsonl",
        &[
            check(29, "snapshot", &json!({})),
            check(29, "moved", &json!({})),
        ],
    );
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{text}{{\"utc\": \"20")).unwrap();
    assert_eq!(cut(&file).as_deref(), Some("2026-12-26T00:00:00Z"));
}
