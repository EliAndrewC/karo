use super::Excepted;

// Would catch a row that speaks for another file or name than its own, a sort that speaks for a word it only begins, and the first row
// passed over for a later one.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn a_row_speaks_for_its_own_files_and_names() {
    let text = r#"[
      {"reason": "messages", "paths": ["tools/say.sh", "bin/*/"], "names": ["icing"]},
      {"reason": "samples", "paths": ["tools/say.sh"]},
      {"reason": "its tree's", "names": ["task id"]}
    ]"#;
    let list = Excepted::of(text).unwrap();
    for (path, name, row) in [
        ("tools/say.sh", "icing", Some(0)),
        ("bin/a/b.sh", "icing", Some(0)),
        ("tools/say.sh", "oven", Some(1)),
        ("tools/more.sh", "icing", None),
        ("tools/more.sh", "task id S1", Some(2)),
        ("tools/more.sh", "task ids", None),
    ] {
        assert_eq!(list.row(path, name), row, "{path} {name}");
    }
    let reasons: Vec<&str> = list.reasons().collect();
    assert_eq!(reasons, ["messages", "samples", "its tree's"]);
}

// Would catch a row that hides every tie, or one that gives no reason, taken as it stands.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn a_row_with_no_reason_or_nothing_named_is_refused() {
    for text in [
        "no list",
        "{}",
        r#"[{"paths": ["a"]}]"#,
        r#"[{"reason": " ", "names": ["a"]}]"#,
        r#"[{"reason": "all of them"}]"#,
    ] {
        let why = Excepted::of(text).err().unwrap_or_default();
        assert!(why.starts_with(".settings/split/excepted.json: "), "{why}");
    }
}
