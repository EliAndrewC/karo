use super::made;

// Catches changes made out of their order, by which one would be written over another.
#[test]
fn changes_are_made_from_first_to_last() {
    let edits = [(4, 5, "E"), (2, 2, "-"), (0, 1, "A")].map(|(a, b, c)| (a, b, c.to_owned()));
    assert_eq!(made("abcdefg", &edits), "Ab-cdEfg");
}
