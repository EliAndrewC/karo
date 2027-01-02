use super::{names, parsed, read, FILE};

// Catches a tree with no list asked nothing.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_tree_with_no_list_is_asked_the_tools_own() {
    let own = "[[row]]\nname = \"a\"\ncommand = [\"x\"]\nsays = \"no\"\n";
    let asked = read(std::path::Path::new("/no/such/tree"), own).unwrap();
    assert_eq!(asked, parsed(own).unwrap());
    assert_eq!(asked.len(), 1);
}

// Catches a broken row or file passed over in silence.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_list_that_does_not_read_is_said() {
    assert_eq!(parsed("# none\n"), Ok(Vec::new()));
    assert!(parsed("row = 3\n").is_err());
    assert!(parsed("[[row\n").is_err());
    let whole = "[[row]]\nname = \"a\"\ncommand = [\"x\"]\nsays = \"no\"\n";
    assert!(parsed(&whole.replace("[[row]]", "[[rows]]")).is_err());
    assert!(parsed(&format!("{whole}need = \"a\"\n")).is_err());
    let one = &parsed(whole).unwrap()[0];
    assert_eq!(
        (one.selftest, one.needs.as_str(), &one.asks),
        (false, "", &None)
    );
    assert!(parsed(&format!("{whole}asks = \"one\"\n")).is_err());
    let asked = parsed(&format!("{whole}asks = \"list one\"\n")).unwrap();
    assert_eq!(asked[0].asks, Some(("list".to_owned(), "one".to_owned())));
    let dir = karo_os::tempdir::TempDir::new("push-rows");
    let root = dir.path();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join(FILE).parent().unwrap()).unwrap();
    std::fs::write(root.join(FILE), "row = 3\n").unwrap();
    assert!(read(root, "")
        .unwrap_err()
        .contains("push.toml cannot be read"));
}

// Catches a name lost for its spelling or for a row's missing keys, and a broken or rowless text naming something.
// Asserts MECHANISM_ARRIVES_WITH_AUDIT.landing_step.
#[test]
fn a_rows_name_is_read_in_any_spelling() {
    let said = names("[[row]]\nname='a'\n[[row]]\nname=\"b\"\n[[row]]\nsays = \"no name\"\n");
    assert_eq!(said.into_iter().collect::<Vec<_>>(), ["a", "b"]);
    for none in ["[[row\n", "row = 3\n", "# none\n"] {
        assert!(names(none).is_empty(), "{none}");
    }
}
