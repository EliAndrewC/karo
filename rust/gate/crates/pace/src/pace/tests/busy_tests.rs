use serde_json::json;

use super::World;

// A sample of the stall `cpu` at `at` on the 26th.
fn sample(at: &str, cpu: f64) -> String {
    format!("{{\"utc\":\"2026-12-26T{at}Z\",\"own\":{{\"cpu_some\":[0,{cpu},0]}}}}\n")
}

// Catches: the idle hours of a look in the mean set beside its times, and a task's steps begun before the look counted as before it.
// Asserts DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load.
#[test]
fn the_load_is_read_only_while_steps_ran_and_the_page_says_how_long() {
    let w = World::new("pace-busy");
    // another tree's step before the look, then the look's task across its start, then promotion's build
    w.line(
        ("S0", "b2"),
        "build",
        0,
        &json!({"t0": "2026-12-26T05:00:00.000Z", "t1": "2026-12-26T05:30:00.000Z"}),
    );
    w.line(
        ("S1", "b1"),
        "build",
        0,
        &json!({"t0": "2026-12-26T05:30:00.000Z", "t1": "2026-12-26T06:30:00.000Z"}),
    );
    w.promotes(0, 30, &json!([]));
    w.finished("standalone", "S1", "2026-12-26T07:40:00Z", 9);
    let dir = w.place.common.join("karo-events/samples");
    std::fs::create_dir_all(&dir).unwrap();
    let samples = [
        ("05:10:00", 6.0),
        ("05:45:00", 24.0),
        ("07:10:00", 12.0),
        ("07:50:00", 0.0),
    ];
    let text: String = samples.iter().map(|(at, cpu)| sample(at, *cpu)).collect();
    std::fs::write(dir.join("mem-samples.jsonl"), text).unwrap();
    let (said, _) = w.cli(&["look", "2026-12-26T06:00:00Z", "2026-12-26T08:00:00Z"]);
    // S1's steps of before six are the look's own, and the idle sample is in neither side
    let before = "The machine before: work waited for a processor 6.0%";
    let now = "now: work waited for a processor 18.0%";
    let hours = "now over the 1.5 h of the 2.5 h from 2026-12-26T05:30:00Z in which these tasks and promotion built or ran them; before over the 0.5 h of the 24 h";
    assert!(
        [before, now, hours].iter().all(|w| said.contains(w)),
        "{said}"
    );
}
