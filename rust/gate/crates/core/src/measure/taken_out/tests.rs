// The reverts' three forms, and which of a task's commits stand.

use super::TakenOut;

// A full hash that opens with `start`.
fn sha(start: &str) -> String {
    format!("{start:0<40}")
}

// The reverts, each its hash and its message, as git prints them.
fn reverts(all: &[(&str, &str)]) -> TakenOut {
    let one = |(at, message): &(&str, &str)| format!("\u{1e}{}\n{message}\n", sha(at));
    TakenOut::read(&all.iter().map(one).collect::<String>())
}

// Catches a form of revert not read, a hand-in reverted beside the one blamed left standing, and a commit told as taken out by a revert that
// was itself reverted.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_commit_is_out_by_any_form_of_revert_till_that_revert_is_reverted() {
    let eject = "eject: revert standalone-tasks S1 (c02b0a425a) of snapshot e8c174f509 - red\n\nThe record kept.\n\
        Reverted with it, to be carried back: aaaaaaaaa1, aaaaaaaaa2.\nS1 unticked, its tick bbbbbbbbb1 taken back";
    let mut all = vec![
        ("e1", eject),
        ("e2", "Revert \"a list\"\n\nThis reverts commit dddddddddd."),
        ("e3", "eject: revert   () of nothing"),
    ];
    let out = reverts(&all);
    for gone in ["c02b0a425a", "aaaaaaaaa1", "aaaaaaaaa2", "dddddddddd"] {
        assert!(out.holds(&sha(gone)), "{gone}");
    }
    for stands in ["e8c174f509", "bbbbbbbbb1", "e1", ""] {
        assert!(!out.holds(&sha(stands)), "{stands}");
    }
    // a hash as `git log --format=%h` cuts it, longer or shorter than the revert's
    assert!(out.holds("c02b0a425a9") && out.holds("c02b0a4") && !out.holds("c02b0"));
    let back = format!(
        "Revert \"eject: ...\"\n\nThis reverts commit {}.",
        sha("e1")
    );
    all.push(("e4", &back));
    let out = reverts(&all);
    assert!(!out.holds(&sha("c02b0a425a")) && out.holds(&sha("dddddddddd")));
}

// Catches a change counted at both of its landings, and a task left with no commit, or with its filing alone, where all of its own were
// taken out.
// Asserts GATE_TIME_ATTRIBUTED.size_beside_time.
#[test]
fn a_task_s_change_is_its_commits_but_those_taken_out() {
    let out = reverts(&[("e1", "eject: revert x S1 (c02b0a425a) of snapshot e8 - red")]);
    let (first, repair) = (sha("c02b0a425a"), sha("3ed8c3cef4"));
    let filing = sha("f11ed");
    let standing = |own: &[&str]| {
        let of = out.standing(own.to_vec(), |s| s, |s| *s != filing);
        of.join(" ")
    };
    assert_eq!(standing(&[&first, &repair]), repair);
    assert_eq!(standing(&[&first]), first);
    assert_eq!(standing(&[&filing, &first]), format!("{filing} {first}"));
}
