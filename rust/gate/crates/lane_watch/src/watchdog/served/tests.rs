use karo_os::tempdir::TempDir;
use karo_text::task_parts::titled;
use serde_json::json;

use super::{found, KIND};

fn at(t: &str) -> f64 {
    karo_os::iso::parse(&format!("2026-12-29T{t}Z")).unwrap()
}

// The line of a run in `tree` that ended at `to`.
fn line(to: &str, tree: &str, hits: u64, misses: u64) -> String {
    json!({"ev": "Phase", "step": "shared-build", "t1": format!("2026-12-29T{to}Z"), "clone": format!("/d/.worktrees/{tree}"),
        "task": "T1", "hits": hits, "misses": misses})
    .to_string()
}

// Catches the six hours of 2026-12-29 unsaid, one stretch said twice, and what is no such fall said: a quarter served, few crates asked
// for, an older run, promotion's trees, a batch under repair in a builder's tree or a torn line.
// Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
#[test]
fn a_cache_that_serves_little_is_filed_once() {
    let events = TempDir::new("watchdog-served");
    // the logs' own times are the clock's, so the checks stand before them
    let now = at("18:30:00");
    let asked = |lines: &[String], log: &[serde_json::Value]| {
        std::fs::write(events.join("standalone.jsonl"), lines.join("\n")).unwrap();
        found(&events, log, now)
    };
    let fell = [
        line("18:02:00", "b1", 0, 53),
        line("18:17:00", "b12", 5, 44),
    ];
    let beside = [
        line("17:20:00", "b1", 0, 500),
        line("18:03:00", "check", 500, 0),
        line("18:03:00", "bench", 500, 0),
        line("18:03:00", "b2", 0, 500).replace("\"task\"", "\"none\""),
        r#"{"step":"shared-build","t1":"x"}"#.to_owned(),
        r#"{"step":"other"}"#.to_owned(),
    ];
    let few = [&fell[..1], &beside[..]].concat();
    assert_eq!(asked(&few, &[]), None);
    assert_eq!(asked(&[line("18:02:00", "b1", 25, 75)], &[]), None);
    let one = asked(&[&fell[..], &beside[..]].concat(), &[]).unwrap();
    assert!(one.line.contains("5 of the 102 crates"), "{}", one.line);
    let all = super::super::filing::of(&one);
    assert_eq!((all.len(), all[0].mark.as_str()), (1, KIND));
    assert_eq!(titled(&all[0].title), all[0].title);
    let said = [json!({"event": "filing", "found": [{"kind": KIND, "evidence": one.evidence}]})];
    assert_eq!(asked(&fell, &said), None);
}
