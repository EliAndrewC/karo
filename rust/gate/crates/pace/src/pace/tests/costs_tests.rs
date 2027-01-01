// What each small change cost, as the daily run is told it.

use serde_json::{json, Value};

use super::super::minutes::AT_WORK;
use super::{unit, World, T0};

fn asked(w: &World, judged: &str) -> String {
    let limit = json!([{"name": judged, "judge": "review-tasks", "says": "What it is", "needs": "none", "limit": 6, "reason": "a test's"}]);
    w.file(".settings/pace.json", &limit.to_string());
    let (said, code) = w.cli(&["look", "2026-12-26T04:00:00Z", T0, "review-tasks"]);
    assert_eq!(code, 0, "{said}");
    said
}

// A row of the usage log of the task `id`, with `more` in it.
fn row(w: &World, id: &str, more: &Value) {
    let mut v = json!({"utc": "2026-12-26T07:50:00Z", "feature": "standalone", "tasks": [id], "parts": [{"type": "builder", "activity": {}}]});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    w.add("usage/usage.jsonl", &v);
}

// Would catch a cost left out or counted twice (a hand-in's own steps beside its whole, an earlier hand-in's tokens), one that no log holds told as
// none, a larger change among the small, and the table where its figure is not asked.
// Asserts PROCESS_REVIEWED_DAILY.checklist_read_cheaply.
#[test]
fn each_small_change_is_told_with_what_it_cost() {
    let w = World::new("pace-costs");
    assert!(asked(&w, AT_WORK[0].0).ends_with("cost\n\nNo such task finished.\n"));
    for (id, lines) in [("S1", 3), ("S2", 1), ("S3", 11)] {
        let text = format!("let x = {id};\n").repeat(lines);
        w.file(&format!("rust/gate/low/src/{id}.rs"), &text);
        w.commit(&format!("{id}: low"));
    }
    let minutes = json!({"wall": 14.0, "by": {"compile": 14.0}, "unattributed": 0.0});
    let first = json!({"utc": "2026-12-26T03:00:00Z", "turns": 10, "tokens": {"total": 1_000_000}, "minutes": {"wall": 4.0, "by": {}, "unattributed": 0.0}});
    row(&w, "S1", &first);
    let whole = json!({"turns": 30, "tokens": {"total": 3_000_000}, "minutes": minutes});
    row(&w, "S1", &whole);
    let after = json!({"utc": "2026-12-26T07:55:00Z", "after": "2026-12-26T07:50:00Z", "turns": 1, "tokens": {"total": 500_000}, "minutes": {"wall": 1.0, "by": {}, "unattributed": 0.0}});
    row(&w, "S1", &after);
    row(&w, "S2", &json!({"turns": 5}));
    row(&w, "S3", &whole);
    let mut served = unit("karo_low", "x", "opt 0", 1.0, "none");
    served["served"] = json!(true);
    let made = json!({"cpu": 20.0, "wrote": 1_u64 << 30, "units": [unit("karo_low", "x", "opt 0", 1.0, "none")]});
    w.line(("S1", "b2"), "build", 1, &made);
    w.line(("S1", "b2"), "build", 2, &json!({"units": [served]}));
    let mut hand_in = made;
    hand_in["make"] = json!("builder-done");
    w.line(("S1", "b2"), "build", 3, &hand_in);
    let end = json!({"src": "hand-in", "make": "builder-done", "cpu": 40.0, "wrote": 1_u64 << 29});
    w.line(("S1", "b2"), "end", 4, &end);
    std::fs::create_dir_all(w.place.common.join("karo-events/samples")).unwrap();
    // one before the hours read, one that names no tree, and the two whose higher is the task's
    for (utc, held) in [
        (
            "2026-12-20T07:00:00Z",
            json!({"standalone S1": 9_u64 << 30}),
        ),
        ("2026-12-26T07:01:00Z", Value::Null),
        (
            "2026-12-26T07:02:00Z",
            json!({"standalone S1": 3_u64 << 29}),
        ),
        (
            "2026-12-26T07:03:00Z",
            json!({"standalone S1": 1_u64 << 30}),
        ),
    ] {
        let mut sample = format!("{{\"utc\":\"{utc}\"");
        if !held.is_null() {
            sample += &format!(",\"tree_pss\":{held}");
        }
        let at = w.place.common.join("karo-events/samples/mem-samples.jsonl");
        let had = std::fs::read_to_string(&at).unwrap_or_default();
        std::fs::write(&at, format!("{had}{sample}}}\n")).unwrap();
    }
    let said = asked(&w, AT_WORK[0].0);
    assert!(
        said.contains("of a one-word fix: under 1")
            && said.contains("most memory of its tree, GiB")
    );
    let (_, table) = said.split_once("| task | lines | ").unwrap();
    let rows: Vec<&str> = table.lines().skip(2).collect();
    assert_eq!(
        rows,
        [
            "| standalone S1 | 3 | 11.0 | 21 | 2.5 | 2 | 60 | 1.50 | 1.50 |",
            "| standalone S2 | 1 | unknown | 5 | unknown | unknown | unknown | unknown | unknown |",
            "| the middle of those known | | 11.0 | 21 | 2.5 | 2 | 60 | 1.50 | 1.50 |",
        ],
        "{said}"
    );
    assert!(!asked(&w, AT_WORK[1].0).contains("lines cost"));
}
