use super::{About, List};
use crate::ties::words::Words;

const WORDS: &str = r#"{"cakes": ["icing"], "own names": ["bakery"]}"#;
const LIST: &str = r#"
[parts]
"icing/" = "{folders.top}/"
"icing/old/" = "{folders.old}/"
"icing.sh" = "{files.top}"
"icing-check" = "{checks.top}"
"far/rising" = "far/{branches.next}"
[whole]
"rising" = "{branches.next}"
[remote]
"baked" = "{branches.last}"
"#;

fn list(text: &str) -> Result<List, String> {
    List::of(text, &Words::of(WORDS).unwrap())
}

// `body` with what stands in the place of each name.
fn put(body: &str, about: About) -> String {
    let mut out = body.to_owned();
    for hit in list(LIST).unwrap().hits(body, about).iter().rev() {
        out.replace_range(hit.from..hit.to, &hit.form);
    }
    out
}

// Catches a name taken out of a longer one, a shorter row taken before a longer, and a name passed over.
#[test]
fn a_name_is_found_where_it_stands_alone() {
    for (body, new) in [
        ("icing/a.rs", "{folders.top}/a.rs"),
        ("icing/old/a.rs", "{folders.old}/a.rs"),
        ("../icing/a", "../{folders.top}/a"),
        (r"a\nicing/a", r"a\n{folders.top}/a"),
        ("the icing-check of a", "the {checks.top} of a"),
        (
            "gates/icing.sh icing-check",
            "gates/{files.top} {checks.top}",
        ),
        ("far/rising..HEAD", "far/{branches.next}..HEAD"),
        ("cakes/icing/a", "cakes/icing/a"),
        ("my-icing/a", "my-icing/a"),
        ("icing-checks", "icing-checks"),
        ("rising", "{branches.next}"),
        ("rising:a.rs", "{branches.next}:a.rs"),
        ("HEAD..rising", "HEAD..{branches.next}"),
        ("rising is late", "rising is late"),
        ("risings", "risings"),
        ("baked", "baked"),
    ] {
        assert_eq!(put(body, About::default()), new);
    }
}

// Catches a field's name taken for a branch's, a remote's branch missed, and a dot of a pattern missed.
#[test]
fn where_a_string_stands_says_what_a_name_in_it_is() {
    let field = About {
        field: true,
        ..About::default()
    };
    let remote = About {
        remote: true,
        ..About::default()
    };
    let pattern = About {
        pattern: true,
        ..About::default()
    };
    assert_eq!(put("rising", field), "rising");
    assert_eq!(put("baked", remote), "{branches.last}");
    assert_eq!(put("rising", remote), "{branches.next}");
    assert_eq!(put(r"^icing\.sh$", pattern), "^{files.top}$");
    assert_eq!(put("^icing.sh$", pattern), "^icing.sh$");
}

#[test]
fn a_list_that_is_wrong_is_refused() {
    let why = |text| list(text).err().unwrap_or_default();
    assert!(why("[parts").starts_with("renames.toml: "));
    assert_eq!(
        why("[whole]\n\"a\" = \"b\"\n"),
        "renames.toml: `a`: its text holds no `{table.key}`"
    );
    assert_eq!(
        why("[remote]\n\"a\" = \"{folders.icing}\"\n"),
        "renames.toml: `a`: its key says a word of the project's"
    );
}

// Catches a row whose key the tests' names lack, whose name a test would then read as one nowhere, and one that says another name than was
// written. The projects' own names are theirs to give.
#[test]
fn every_row_of_this_trees_list_is_answered_by_the_tests_names() {
    let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let read = |file: &str| std::fs::read_to_string(tree.join(file)).unwrap();
    let words = Words::of(&read(".settings/split/words.json")).unwrap();
    let list = List::of(&read(".settings/split/renames.toml"), &words).unwrap();
    let names = karo_project::Names::read(&read("rust/names-in-tests.toml")).unwrap();
    for row in list.parts.iter().chain(&list.whole).chain(&list.remote) {
        let (before, key, after) = super::key(&row.form).unwrap();
        let name = names.name(key).unwrap_or_default();
        assert_eq!(format!("{before}{name}{after}"), row.name, "{key}");
    }
}
