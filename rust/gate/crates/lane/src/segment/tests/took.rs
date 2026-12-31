// Which `run` lines of an older log took the gate that ran beside their batch's review, and so are no gate run of their own.

use serde_json::json;

// A `run` line took the gate beside it only where it says `took`. The lines of older logs, from before that field was written,
// are read as taking it where they follow the unread `beside` of their attempt.
#[test]
fn a_run_line_since_t215_took_the_beside_only_where_it_says_so() {
    use crate::lines::gate_runs;
    let beside =
        |utc: &str| json!({"utc": utc, "event": "beside", "batch": "lane-9", "n": 1, "done": 0});
    let run = |utc: &str| json!({"utc": utc, "event": "run", "batch": "lane-9", "n": 1, "code": 0});
    let (old, new) = ("2026-12-05T17:57:18Z", "2026-12-06T01:00:00Z");
    // a newer line: with no `took` a gate of its own, with `took` none
    assert_eq!(gate_runs(&[beside(new), run(new)]).0, 2);
    let mut took = run(new);
    took["took"] = json!(1);
    assert_eq!(gate_runs(&[beside(new), took]).0, 1);
    // an older one, and one with no time: inferred from the unread beside
    assert_eq!(gate_runs(&[beside(old), run(old)]).0, 1);
    let mut bare = run(old);
    bare.as_object_mut().unwrap().remove("utc");
    assert_eq!(gate_runs(&[beside(old), bare]).0, 1);
}
