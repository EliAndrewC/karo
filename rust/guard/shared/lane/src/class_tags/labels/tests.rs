// The labels of a task and their weights: read from the settings file and the record, worked out from a task's line, and weighed.

use super::*;

const SETTINGS: &str = r#"
[[label]]
name = "status-line"
names = ["status line", "status-line"]
files = [".settings/status-line.jinja", "rust/gate/crates/lane/src/segment/"]
bugs = "next"
note = "the GM, 2026-12-29: right below"

[[label]]
name = "ttt"
names = ["TTT"]
"#;

fn world() -> (impl Drop, std::path::PathBuf) {
    let dir = karo_os::testkit::dir("labels");
    let root = dir.path().to_path_buf();
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    std::fs::write(root.join(LABELS), SETTINGS).unwrap();
    (dir, root)
}

fn labels() -> Labels {
    let (_dir, root) = world();
    read(&root, &root).0
}

fn weigh(l: &Labels, title: &str) -> Option<(String, Weight)> {
    l.heaviest(&l.carried(title))
}

// Would catch: a bug of the status line missed by its title or its files, one of another thing taken for it by a detail, a tag's own colon
// read as the title's, and work on it that is no bug ranked as one.
// Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next.
#[test]
fn a_bug_of_the_status_line_is_told_by_its_opening_clause_or_its_files() {
    let l = labels();
    for title in [
        "[bugfix] [severity: minor 2026-12-28] the status line's count of queued tasks takes in those that cannot start: on 2026-12-28",
        "[bugfix] The Status-Line calls a tree empty",
        "[touches: docs/a.md .settings/status-line.jinja] [bugfix] a word is wrong",
        "[bugfix] a count is one behind: NAMES in rust/gate/crates/lane/src/segment/format.rs",
        "[labels: status-line] [bugfix] a word is wrong",
    ] {
        assert_eq!(l.next(title).as_deref(), Some("status-line"), "{title}");
    }
    let doubted = "[bugfix] a builder's question still reads as unanswered: the status line kept 'waiting for an answer'";
    assert_eq!(l.worked_out(doubted).in_doubt, ["status-line"]);
    for title in [
        doubted,
        "[bugfix] a hook is told twice [description] seen on the status line",
        "[touches: rust/gate/crates/lane/src/log.rs] [bugfix] a line is lost",
        "[labels: none] [bugfix] the status line miscounts",
        "the status line names the day",
        "[bugfix] the ttt page is slow",
    ] {
        assert_eq!(l.next(title), None, "{title}");
    }
}

// Would catch: a label with no weight changing anything, a smaller weight holding over a larger, and a bug's own weight not read.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn the_largest_weight_of_several_labels_holds() {
    let mut l = labels();
    let both = "[labels: ttt, status-line] x";
    assert_eq!(weigh(&l, both), None);
    let mut set = |label: &str, weight: &str| {
        let row = Row {
            label: label.to_owned(),
            weight: Some(weight.to_owned()),
            words: "the GM: his words".to_owned(),
            ..Row::default()
        };
        l.take(&row).unwrap();
        weigh(&l, both)
    };
    assert_eq!(set("ttt", "0.5"), None, "the other's 1 is larger");
    let half = Some(("status-line".to_owned(), Weight::Times(700)));
    assert_eq!(set("status-line", "0.7"), half);
    let two = Some(("ttt".to_owned(), Weight::Times(2500)));
    assert_eq!(set("ttt", "2.5"), two);
    let next = Some(("status-line".to_owned(), Weight::Next));
    assert_eq!(weigh(&l, "[bugfix] [labels: ttt, status-line] x"), next);
    assert_eq!(weigh(&l, "[labels: gone] x"), None);
}

// Would catch: a weight that is none taken for one, and one written otherwise than it was said.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn a_weight_is_a_number_of_0_or_more_or_next() {
    for (text, said) in [("2", "2"), (" 0.25 ", "0.25"), ("0", "0"), ("next", "next")] {
        assert_eq!(Weight::of(text).unwrap().to_string(), said);
    }
    for text in ["", "-1", "1001", "NaN", "inf", "first"] {
        let held = Weight::of(text).unwrap_err().contains("is no weight");
        assert!(held, "{text}");
    }
    assert!(Weight::Next > Weight::Times(1_000_000));
}

// Would catch: a weight set by command not standing before the settings file's, who, when and whose words lost, a new label not found in an
// older task's title, and one bad line that hides the rest.
// Asserts BUILDER_SCHEDULING_POLICY.label_weighted.
#[test]
fn what_a_command_sets_stands_before_the_settings_file() {
    let (_dir, root) = world();
    let row = |label: &str| Row {
        label: label.to_owned(),
        words: "the GM, 2026-12-30: sooner".to_owned(),
        who: "/karo".to_owned(),
        utc: "2026-12-30T22:00:00Z".to_owned(),
        ..Row::default()
    };
    let bugs = Row {
        bugs: Some("3".to_owned()),
        ..row("status-line")
    };
    add(&root, &bugs).unwrap();
    let voice = Row {
        names: Some(vec!["voice".to_owned()]),
        ..row("voice")
    };
    add(&root, &voice).unwrap();
    let (l, why) = read(&root, &root);
    assert_eq!(why, "");
    let own = l.named("status-line").unwrap();
    assert_eq!(own.names.len(), 2);
    let set = own.bugs.as_ref().unwrap();
    assert_eq!(
        (set.weight, set.who.as_str()),
        (Weight::Times(3000), "/karo")
    );
    assert!(set.words.contains("sooner") && set.utc.starts_with("2026-12-30"));
    assert_eq!(l.worked_out("the voice is shrill").labels, ["voice"]);
    assert_eq!(l.unknown("voice, ttt, gone"), ["gone"]);
    assert!(l.unknown(NONE).is_empty());
    let path = root.join(FILE);
    let good = std::fs::read_to_string(&path).unwrap();
    let bad = [
        "not json",
        r#"{"label":"Two Words","names":[]}"#,
        r#"{"label":"gone","weight":"2","words":"w"}"#,
        r#"{"label":"voice","weight":"2"}"#,
        r#"{"label":"voice","wait":"2"}"#,
    ];
    std::fs::write(&path, format!("{}\n\n{good}", bad.join("\n"))).unwrap();
    let (kept, why) = read(&root, &root);
    assert_eq!(kept, l);
    assert_eq!(why.lines().count(), bad.len(), "{why}");
    for said in [
        "no label's name",
        "there is no label `gone`",
        "none are given",
    ] {
        assert!(why.contains(said), "{why}");
    }
    std::fs::write(root.join(LABELS), "[[label").unwrap();
    assert!(read(&root, &root).1.contains("does not parse"));
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(add(&root, &voice).unwrap_err().contains(FILE));
}
