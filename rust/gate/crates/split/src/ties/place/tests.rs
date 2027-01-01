use std::collections::BTreeMap;

use super::{document, of_tests, within, Place, Places};
use crate::ties::strings::Code;

// Where the last letter of `text`'s last line stands, in the file at `path`.
fn place(path: &str, text: &str) -> Place {
    let mut places = Places::of(path, text);
    let mut last = None;
    // each line read in its turn, as what a line is goes by those before it
    for l in text.lines() {
        last = Some(places.next(l).at(l.len() - 1));
    }
    last.unwrap()
}

// Would catch a comment behind code taken for code, a mark inside a string taken for a comment, and a test or a record counted as either.
#[test]
fn each_line_is_told_as_code_comment_test_or_record() {
    let table = [
        ("a/x.rs", "let x = 1;", Place::Code),
        ("a/x.rs", "// a word", Place::Comment),
        ("a/x.rs", "let x = 1; // a word", Place::Comment),
        ("a/x.rs", "let x = \"http://a b // c\";", Place::Code),
        ("a/x.rs", "let x = \"a \\\" // c\";", Place::Code),
        ("a/x.sh", "echo a # word", Place::Comment),
        ("a/x.sh", "echo ${#word}", Place::Code),
        ("a/run", "#!/bin/sh\necho a # word", Place::Comment),
        ("a/x.js", "// a word", Place::Comment),
        ("a/x.json", "{\"a\": \"// b\"}", Place::Code),
        ("a/x.rs", "#[cfg(test)]\nmod tests {\n  // a", Place::Test),
        ("a/x.rs", "#[cfg(test)]\nmod tests;\nfn a", Place::Code),
        ("a/x.rs", "#[cfg(test)]\nuse a;\nmod b {", Place::Code),
        ("a/x/tests.rs", "// a word", Place::Test),
        ("a/kit_tests.rs", "a word", Place::Test),
        ("a/fixtures/x.txt", "a word", Place::Test),
        ("tests/hooks/test-x.sh", "a word", Place::Test),
        ("docs/a.md", "a word", Place::Code),
        ("specs/closed/a.md", "a word", Place::Record),
        ("docs/process/A/measurements/x.py", "a word", Place::Record),
        ("rust/measurements/x.rs", "a word", Place::Code),
        ("rust/logs/x.rs", "a word", Place::Code),
    ];
    for (path, text, wanted) in table {
        assert_eq!(place(path, text), wanted, "{path}: {text}");
    }
}

#[test]
fn a_document_is_what_people_read_or_a_program_records() {
    let table = [
        ("docs/process/A/ident.json", true),
        ("specs/open/a.txt", true),
        ("rust/CLAUDE.md", true),
        (".tooling/logs/a.jsonl", true),
        ("rust/a.json", false),
        ("scripts/a.sh", false),
    ];
    for (path, is) in table {
        assert_eq!(document(path), is, "{path}");
    }
}

// Would catch a string that acts told as a name or a message, which the count excepts, so that nobody would mend it.
#[test]
fn a_word_in_the_code_is_what_acts_unless_only_a_name_or_a_message_holds_it() {
    let table = [
        ("fn icing_dry() {}", Place::Name),
        ("let a = icing;", Place::Name),
        ("f(\"the icing dries in air\")", Place::Message),
        (
            "fn icing() { f(\"the icing dries in air\") }",
            Place::Message,
        ),
        ("f(\"icing\")", Place::Code),
        ("f(\"bake icing dry\")", Place::Code),
        ("icing(\"the icing dries in air\", \"icing\")", Place::Code),
        (r#"re(r"^the icing dries in \d")"#, Place::Code),
        ("f(\"cream\")", Place::Name),
        ("f(\" bake icing dry \")", Place::Code),
        (
            "if a.trim().starts_with(\"the icing dries in\") {}",
            Place::Code,
        ),
        ("a.contains(&f(\"the icing dries in air\"))", Place::Code),
        ("a == \"the icing dries in air\"", Place::Code),
        ("a != \"the icing dries in air\"", Place::Code),
        ("\"the icing dries in air\" == a", Place::Code),
        ("\"the icing dries in air\" != a", Place::Code),
        (
            "match a { \"the icing dries in air\" => 1, _ => 2 }",
            Place::Code,
        ),
        ("[\"the icing dries in air\"].iter().any(f)", Place::Code),
        ("[\"the icing dries in air\"].join(a)", Place::Message),
        (
            "a.map(|| { f(\"the icing dries in air\") }).contains(b)",
            Place::Message,
        ),
        (
            "a.any(|b| { b.contains(f) && g(\"the icing dries in air\") })",
            Place::Message,
        ),
    ];
    for (text, wanted) in table {
        assert_eq!(within(&Code::of(text), 1, "icing"), wanted, "{text}");
    }
}

// Would catch a test's file taken for code since its name does not say so, and a file of the code taken for a test's.
#[test]
fn a_file_that_only_a_test_declares_is_a_test_s() {
    let lib = "#[cfg(test)]\nmod kit;\n#[cfg(test)]\n#[path = \"held.rs\"]\npub(crate) mod t;\n#[cfg(not(test))]\nmod real;\nmod a;\n#[cfg(test)]\nuse a;\npub mod b;\n// a mod c;\n";
    let texts = BTreeMap::from([
        ("o/src/lib.rs", lib),
        ("o/src/kit.rs", "mod deep;\n"),
        ("o/src/kit/deep.rs", ""),
        ("o/src/held.rs", ""),
        ("o/src/real.rs", ""),
        ("o/src/a.rs", "#[cfg(test)]\nmod d;\n"),
        ("o/src/a/d/mod.rs", ""),
        ("o/src/b.rs", ""),
        ("alone.rs", ""),
    ]);
    let tests: Vec<&str> = of_tests(&texts).into_iter().collect();
    let wanted = [
        "o/src/a/d/mod.rs",
        "o/src/held.rs",
        "o/src/kit.rs",
        "o/src/kit/deep.rs",
    ];
    assert_eq!(tests, wanted);
}
