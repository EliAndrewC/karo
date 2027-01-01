// A `continue` ruled on a round past its cap lets that round run.

use super::{clone_at, repeating_state, req, MANIFEST};
use crate::checks::rounds::{dispatch, unit_rulings};
use serde_json::json;

// Rounds that ran past the cap unheld, such as a wave's reads launched by hand, leave the count above it, so the `continue` on round 6
// lifts the cap to round 6, not to one past the base cap.
#[test]
fn a_continue_on_a_round_past_the_cap_lets_that_round_run() {
    let ruled = clone_at("continued");
    std::fs::write(
        ruled.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@6\", \"ruling\": \"continue\"}\n",
    )
    .unwrap();
    let ask = req("n", "quote-check", MANIFEST, Some(&ruled));
    assert_eq!(dispatch(&mut repeating_state(5, ""), &ask), "");
    let next = dispatch(&mut repeating_state(6, ""), &ask);
    assert!(
        next.contains("round 7 of `quote-check` on q:0105 passes its cap of 6"),
        "{next}"
    );
}

// Would catch the ruling a unit's home holds lost to the active feature's row on the same trigger, or not read at all: a round ruled
// `continue` under the home would stay refused.
#[test]
fn a_unit_s_rulings_are_the_active_feature_s_and_its_home_s() {
    let root = clone_at("unit-rulings");
    let rows = |feature: &str, rows: &str| {
        let dir = root.join("specs/open/features").join(feature);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("arbiter.jsonl"), rows).unwrap();
    };
    rows("998-here", "{\"trigger\": \"a@1\", \"ruling\": \"accept\"}\n{\"trigger\": \"b@1\", \"ruling\": \"accept\"}\n");
    rows(
        "999-x",
        "{\"trigger\": \"b@1\", \"ruling\": \"continue\"}\n",
    );
    let env = |name: &str| (name == "SPECIFY_FEATURE").then(|| "998-here".to_owned());
    let got = unit_rulings(
        &json!({"feature": "999-x"}),
        &root,
        "quote-check|q:0105",
        &env,
    );
    assert_eq!(got["a@1"]["ruling"], "accept");
    assert_eq!(got["b@1"]["ruling"], "continue");
}
