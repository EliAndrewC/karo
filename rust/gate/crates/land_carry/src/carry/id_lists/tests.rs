// A task file's header, merged by field and its lists as sets.

use super::laid;

// A task's file with `fields` after its id.
fn task(fields: &str) -> String {
    format!("---\nid: S1\n{fields}watch: x\n---\n\n### S1 (why)\n")
}

fn merged(base: &str, ours: &str, theirs: &str) -> Option<Vec<String>> {
    laid(&[task(base), task(ours), task(theirs)])
}

// Catches a side's added id lost, one it took out put back, and one laid twice: the lines of F532.T26 and F532.T27 that stopped.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn each_side_s_additions_are_kept_and_its_removals_taken_out() {
    let all = |line: &str| Some(vec![task(line); 3]);
    assert_eq!(
        merged(
            "waits-on: T18 T19 T20\n",
            "waits-on: T18, T19, T20, T23, T24\n",
            "waits-on: T19 T20 T24 T65\n"
        ),
        all("waits-on: T19, T20, T23, T24, T65\n")
    );
    // a side that took the line out took out its ids, and one that has none yet adds its own
    assert_eq!(
        merged("waits-on: T1\n", "", "waits-on: T1, T2\n"),
        all("waits-on: T2\n")
    );
    assert_eq!(
        merged("", "touches: a/ b/\n", "touches: a/ c/\n"),
        all("touches: a/ b/ c/\n")
    );
    // no id left: no line
    assert_eq!(
        merged("waits-on: T1 T2\n", "waits-on: T1\n", "waits-on: T2\n"),
        all("")
    );
}

// Catches a field laid at two places, which the text merge would keep both of, and one side's own setting lost beside another's.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id.
#[test]
fn a_field_one_side_changed_is_that_sides_and_stands_at_one_place() {
    let all = |fields: &str| Some(vec![task(fields); 3]);
    assert_eq!(
        merged(
            "type: a\n",
            "type: b\nwaits-on: T1\n",
            "waits-on: T2\ntype: a\n"
        ),
        all("type: b\nwaits-on: T1 T2\n")
    );
    // S3065: closed on one side, labeled on the other
    assert_eq!(
        merged(
            "type: a\n",
            "type: a\nverify: DONE.\n",
            "type: a\nlabels: none\n"
        ),
        all("type: a\nverify: DONE.\nlabels: none\n")
    );
    // a field one side took out is gone, and one both took out too
    assert_eq!(
        merged(
            "type: a\nold: 1\nkind: k\n",
            "type: a\nkind: k\n",
            "type: b\n"
        ),
        all("type: b\n")
    );
}

// Catches one side's word taken over the other's where both set one field (S2133's `labels`).
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.task_file_by_id.
#[test]
fn a_field_both_changed_stays_as_each_side_has_it() {
    assert_eq!(
        merged("type: a\n", "type: b\nkind: k\n", "type: c\n"),
        Some(vec![
            task("type: a\nkind: k\n"),
            task("type: b\nkind: k\n"),
            task("type: c\nkind: k\n"),
        ])
    );
    assert_eq!(merged("", "labels: none\n", "labels: lane\n"), None);
}

// Catches a header rewritten that no rule can read, or a field given twice with one of its values lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn a_header_that_does_not_read_is_left() {
    assert_eq!(
        laid(&[String::new(), task(""), task("waits-on: T1\n")]),
        None
    );
    assert_eq!(merged("", "type: a\n", "kind: k\nkind: l\n"), None);
}
