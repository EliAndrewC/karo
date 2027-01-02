use serde_json::{json, Value};

use super::{theirs, Theirs};
use crate::turns::screen::tests::{at, copied, from, sent, wrote, NOON};

const ONE: &str = "2026-12-25T13:00:00Z";

fn gm(said: &str) -> Value {
    let mut r = from("human");
    r["message"]["content"] = json!(said);
    r
}

// Catches a message of the GM's laid to no message of the session's, or to one of another hour, where a copy of the transcript is read after
// it; and a notice of the harness's taken for the GM's words.
// Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
#[test]
fn each_message_of_the_gm_s_stands_beside_the_one_it_answers() {
    let old = [at(1, wrote("S12 is next.")), at(2, gm("Let  it\nwait."))];
    let new = [
        at(0, gm("Morning.")),
        at(3, sent("let S13 wait")),
        at(4, wrote("Held.")),
        at(5, gm("Thanks.")),
    ];
    let d = copied("said", &new, &old);
    let of = |minute: u32, said: &str, answers: &str| Theirs {
        at: karo_os::iso::epoch(&format!("2026-12-25T12:{minute:02}:00Z")),
        said: said.to_owned(),
        answers: answers.to_owned(),
    };
    let want = [
        of(0, "Morning.", ""),
        of(2, "Let it wait.", "S12 is next."),
        of(5, "Thanks.", "Held."),
    ];
    assert_eq!(theirs(&d, (NOON, ONE)).unwrap(), want);
    assert!(theirs(&d, (ONE, "2026-12-25T14:00:00Z"))
        .unwrap()
        .is_empty());
    assert_eq!(theirs(&d, (ONE, NOON)).unwrap_err().code, 2);
}
