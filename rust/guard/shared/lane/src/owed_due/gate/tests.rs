// An expedite's gate is due at once and stays owed until it is closed.

use karo_os::tempdir::TempDir;

use super::super::{due_open, open_ids, FILE};
use super::{owe, unowe};

// Catches a gate written down with a time that never comes, which no turn's end would be held over, and a failed push left owing one.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gate_excused.
#[test]
fn an_expedites_gate_is_due_at_once_and_a_push_that_failed_owes_none() {
    let dir = TempDir::new("owed-gate");
    let at = dir.path();
    std::fs::write(
        at.join(FILE),
        "{\"note\":\"other\",\"state\":\"open\"}\nnot json\n",
    )
    .unwrap();
    assert_eq!(owe(at, 120, "0123456789abcdef", "the gate hangs"), Ok(3));
    let due = due_open(at, 120);
    assert_eq!(due.len(), 1);
    let said = &due[0].1;
    assert!(
        said.contains("make done on main at or past 0123456789 ")
            && said.contains("- the gate hangs")
    );
    unowe(at, 180, 3).unwrap();
    assert_eq!(open_ids(at), [1]);
    for none in [0, 2, 9] {
        assert!(unowe(at, 180, none).is_err(), "{none}");
    }
    assert!(owe(&at.join("none"), 0, "c", "r")
        .unwrap_err()
        .contains(FILE));
}
