// The builder of a promotion's repair, as `make promotion-report` has it told.

use super::*;

// Would catch a repair not found by its id, one told that no log holds, and steps that lose the time, the turns or the parts of the task's report.
// Asserts TASK_USAGE_LOGGED.ttt_shows_where_time_goes.
#[test]
fn a_repair_is_told_by_the_steps_of_a_task() {
    let w = World::new(
        &["T1"],
        &[line_of(NOW - 700, "main", &["r1"], 3.5, 1_500_000)],
    );
    w.transcript(
        "s1.jsonl",
        &known_case().replace("BUILDER-BRIEF 494 T1", "BUILDER-BRIEF main r1"),
    );
    put(&w.common().join("karo-events/494.jsonl"), &steps_of_it());
    let [root, home] = ["root", "home"].map(|d| w.dir.join(d));
    let of_by = |ids: &[&str], until: f64| {
        let ids: Vec<String> = ids.iter().map(|i| (*i).to_owned()).collect();
        repairs(
            &root,
            &w.common(),
            &home,
            &ids,
            (float(i64::try_from(T0).unwrap()), until),
        )
    };
    let of = |ids: &[&str]| of_by(ids, f64::MAX);
    // one whose builder began after the time asked is not looked for
    assert!(of_by(&["r1"], 0.0)[0].steps.is_empty());
    assert!(of(&[]).is_empty() && of(&["r2"]).is_empty());
    let got = of(&["r1", "r2"]);
    assert_eq!(
        (got.len(), got[0].id.as_str(), got[0].turns, got[0].tokens),
        (1, "r1", 9, 3_000_000)
    );
    let steps = &got[0].steps;
    assert_eq!(
        (&steps[0]["name"], &steps[0]["secs"], &steps[0]["turns"]),
        (
            &json!("reading the task and the code"),
            &json!(18.0),
            &json!(3)
        )
    );
    let all: f64 = steps.iter().filter_map(|s| s["secs"].as_f64()).sum();
    assert!((all - 150.0).abs() < 0.01, "{steps:?}");
    assert_eq!(
        steps[0]["under"][0],
        json!({"name": "reading and searching files", "secs": 9.0, "under": []})
    );
    // each step's bullets come to it, but for what a step of one piece says in its title and what has no time
    for s in steps {
        let under: Vec<f64> = s["under"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|u| u["secs"].as_f64())
            .collect();
        let sum: f64 = under.iter().sum();
        assert!(
            under.is_empty() || (sum - s["secs"].as_f64().unwrap()).abs() < 0.01,
            "{s}"
        );
    }
    let each = steps.iter().flat_map(|s| s["under"].as_array().unwrap());
    let mut group = each.filter(|u| u["under"] != json!([]));
    assert!(
        group
            .next()
            .is_some_and(|g| g["under"][1]["secs"].is_number()),
        "{steps:?}"
    );
}
