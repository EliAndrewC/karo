// A wait that leads back to its own task, told apart from one that ends.

use super::repo;
use crate::features::lookup::{round, At};

const ALONE: &str = "specs/open/standalone-tasks";

fn waiting(id: &str, on: &str) -> String {
    format!("---\nid: {id}\ntitle: t\nwaits-on: {on}\n---\n")
}

// Would catch: two tasks that wait on each other passed, a longer round or one through a feature missed, a round among others blamed on
// the task that waits on it, or a wait through a closed task called one.
// Asserts POOL_TREES_KEPT_BUSY.unread_wait_refused.
#[test]
fn a_wait_that_leads_back_to_its_task_is_named_with_its_way() {
    let d = repo(
        "round",
        &[
            (&format!("{ALONE}/S1.md"), &waiting("S1", "S2")),
            (&format!("{ALONE}/S2.md"), &waiting("S2", "S3, F3.T1")),
            (&format!("{ALONE}/S4.md"), &waiting("S4", "F3")),
            (&format!("{ALONE}/S5.md"), &waiting("S5", "S6")),
            (&format!("{ALONE}/S6.md"), &waiting("S6", "S5")),
            ("specs/closed/standalone-tasks/S7.md", &waiting("S7", "S8")),
            ("specs/open/features/3-a/spec.md", "# A\n"),
            (
                "specs/open/features/3-a/tasks/F3.T1.md",
                &waiting("F3.T1", "S9"),
            ),
        ],
    );
    let on = |id: &str, w: &str| round(At::Tree(&d), id, &[w.to_owned()]);
    assert_eq!(on("S2", "S1").unwrap(), "S2 waits on S1, which waits on S2");
    let far = on("F3.T1", "S1").unwrap();
    assert_eq!(
        far,
        "F3.T1 waits on S1, which waits on S2, which waits on F3.T1"
    );
    let of_feature = on("F3.T1", "S4").unwrap();
    assert_eq!(
        of_feature,
        "F3.T1 waits on S4, which waits on F3, which waits on F3.T1"
    );
    for (id, w) in [("S3", "S4"), ("S10", "S5"), ("S8", "S7")] {
        assert_eq!(on(id, w), None, "{id} {w}");
    }
}
