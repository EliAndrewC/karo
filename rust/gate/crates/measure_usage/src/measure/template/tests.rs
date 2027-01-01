use karo_os::tempdir::TempDir;
use serde_json::json;

use super::*;

const NOTE: File = File {
    at: ".settings/x/note.jinja",
    built_in: "built in {{ n }}",
};

fn said(dir: &TempDir) -> (String, Option<String>) {
    let trees = [dir.join("own"), dir.join("tools")];
    NOTE.read(&trees, &dir.join("git"), |t| {
        fill("note.jinja", t, &json!({"n": 1}))
    })
}

fn put(dir: &TempDir, tree: &str, text: &str) {
    let at = dir.join(tree).join(NOTE.at);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// Catches a report that ends, or says nothing, where its template does not read, and one that takes the built-in words though a tree has a file.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_file_that_does_not_read_gives_way_to_the_last_that_did() {
    let dir = TempDir::new("template");
    assert_eq!(said(&dir), ("built in 1".to_owned(), None));
    put(&dir, "own", "{{ n ");
    let (text, note) = said(&dir);
    assert_eq!(text, "built in 1");
    let note = note.unwrap();
    assert!(
        note.starts_with(".settings/x/note.jinja does not read (")
            && note.ends_with(": the built-in one is used")
    );
    put(&dir, "own", "own {{ n }}");
    assert_eq!(said(&dir), ("own 1".to_owned(), None));
    assert_eq!(said(&dir).0, "own 1");
    put(&dir, "own", "{{ n / 0 }}");
    let (text, note) = said(&dir);
    assert_eq!(text, "own 1");
    assert!(note.unwrap().ends_with("the last one that did is used"));
    std::fs::remove_file(dir.join("own").join(NOTE.at)).unwrap();
    put(&dir, "tools", "tools {{ n }}");
    assert_eq!(said(&dir).0, "tools 1");
}

// Catches a statement's line that leaves an empty one on the page, a value that a template cannot read, and a text whose `<` is escaped.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_statement_alone_on_its_line_prints_nothing() {
    let text = "{# what\n it is #}\n{% for x in all %}\n* {{ x }}\n{% endfor %}\n{% if on and empty is none %}\nyes {{ a.b }} <b>{% endif %}\n";
    let data = json!({"all": [1, 2.5, "<i>"], "on": true, "empty": null, "a": {"b": "c"}});
    let want = "* 1\n* 2.5\n* <i>\nyes c <b>";
    assert_eq!(fill("t", text, &data).unwrap(), want);
    assert_eq!(
        fill("t", "{{ no }}", &data).unwrap_err(),
        "it prints nothing"
    );
}

// Catches a misspelt field, and an error inside an `if`, that nothing says until a report meets it.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_draft_s_faults_are_named() {
    let samples = [json!({"n": 1}), json!({"n": 0})];
    assert_eq!(faults("t", "{{ n }} {{ range(2) }}", &samples), [""; 0]);
    let got = faults(
        "t",
        "{{ m }}{% if n %}{{ 1 // 0 }}{% else %}x{% endif %}",
        &samples,
    );
    assert_eq!(got[0], "no field `m`");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(faults("t", "{% if %}", &samples)[0].contains("syntax error"));
}

// Catches a name within a field that is not there, which a report prints nothing for.
// Asserts REPORT_TO_GM_READS_ALONE.reworded_without_build.
#[test]
fn a_hole_is_told_by_its_sample() {
    let text = "{% set words = {1: \"x\"} %}y {{ words[n] }}";
    let samples = [json!({"n": 1}), json!({"n": 0})];
    assert_eq!(faults("t", text, &samples), [""; 0]);
    let got = holes("t", text, &samples);
    assert_eq!(got[0], None);
    assert!(got[1].as_ref().is_some_and(|w| w.contains("undefined")));
    assert_eq!(holes("t", "{% if %}", &samples), [None; 0]);
}
