// The line's template: its fields filled, its ifs and its arithmetic, its free layout, a file that does not read giving way to
// the last that did, and a draft's errors named.

use std::path::Path;

use super::{built_in, faults, fill, line, Fields, Value, BUILT_IN, FILE, KEPT, NAMES};

fn said(template: &str, f: &Fields) -> String {
    fill(template, f).unwrap()
}

// `text` at `home`'s settings file.
fn put(home: &Path, text: &str) {
    karo_gate_core::ci::fixtures::put(home, FILE, text);
}

#[test]
fn a_template_tests_compares_and_reckons_with_the_fields() {
    let mut f = Fields::default();
    f.count("builders", 6);
    f.count("max", 9);
    f.set("promoting_minutes", 75);
    f.set("promoting_state", "checking");
    // a number against a number, with else, and two fields against each other
    let busy =
        "{% if queued > 20 %}busy{% elif queued %}{{ queued }} queued{% else %}idle{% endif %}";
    assert_eq!(said(busy, &f), "idle");
    f.count("queued", 17);
    assert_eq!(said(busy, &f), "17 queued");
    f.count("queued", 21);
    assert_eq!(said(busy, &f), "busy");
    assert_eq!(
        said(
            "{% if builders < max %}{{ max - builders }} free{% endif %}",
            &f
        ),
        "3 free"
    );
    // a state by its name, and the minutes since a time
    let state = "{% if promoting_state == \"checking\" %}testing{% endif %} {{ promoting_minutes // 60 }}h{{ promoting_minutes % 60 }}";
    assert_eq!(said(state, &f), "testing 1h15");
}

#[test]
fn a_field_with_nothing_to_say_is_false_and_reckons_as_nothing() {
    let f = Fields::default();
    for &(name, _) in NAMES {
        let test = format!("{{% if {name} %}}set{{% else %}}none{{% endif %}}");
        assert_eq!(said(&test, &f), "none", "{name}");
    }
    assert_eq!(said("{{ queued - 1 }}", &f), "-1");
    // a name newer than the build reads as nothing, with no error
    assert_eq!(
        said(
            "{{ builders }}{% if newer %} + {{ newer }}fix{% endif %}{{ newer }}",
            &f
        ),
        "0"
    );
}

#[test]
fn the_layout_is_free_and_a_comment_line_prints_nothing() {
    let mut f = Fields::default();
    f.count("max", 9);
    let laid = "# a comment, {{ queued\n{{ max }} builders\n  ,  2 queued\n·\n( testing\n ; rebuilding )\n";
    assert_eq!(
        said(laid, &f),
        "9 builders, 2 queued · (testing; rebuilding)"
    );
}

#[test]
fn an_error_names_its_line_in_the_file() {
    let f = Fields::default();
    let why = |t: &str| fill(t, &f).unwrap_err();
    // the comment line counts
    let open = why("# a comment\n{{ max }}\n{% if queued %}");
    assert!(open.contains("(in status-line.jinja:3)"), "{open}");
    let sum = why("{{ max }}\n{{ promoting_state - 1 }}");
    assert!(sum.contains("(in status-line.jinja:2)"), "{sum}");
    assert_eq!(why("# only a comment\n"), "it prints nothing");
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.words_in_template.
#[test]
fn a_file_that_does_not_read_gives_way_to_the_last_that_did_saying_so() {
    let dir = karo_gate_core::ci::fixtures::scratch("lane-segment-format");
    let (home, common) = (dir.path().join("home"), dir.path().join("common"));
    let mut f = Fields::default();
    f.count("max", 6);
    // no file: the built-in format, unsaid
    let built_in = fill(BUILT_IN, &f).unwrap();
    assert_eq!(line(&home, &common, &f), (built_in.clone(), None));
    // broken before any read: the built-in one, said
    put(&home, "{{ max\n");
    let (now, note) = line(&home, &common, &f);
    assert_eq!(now, built_in);
    let note = note.unwrap();
    assert!(note.starts_with(".settings/status-line.jinja does not read (syntax error: "));
    assert!(note.ends_with("(in status-line.jinja:1)): the built-in one is used"));
    // a good one is kept, and stands in for a broken one with the fields of now
    put(&home, "{{ max }} slots\n");
    assert_eq!(line(&home, &common, &f), ("6 slots".to_owned(), None));
    f.count("max", 7);
    // the built-in one, read once a process, is filled with the fields of each line
    let bare = dir.path().join("bare");
    let now = fill(BUILT_IN, &f).unwrap();
    assert_ne!(now, built_in);
    assert_eq!(line(&bare, &common, &f), (now, None));
    for broken in ["{{ max\n", "{{ promoting_state - 1 }}\n", "\n"] {
        put(&home, broken);
        let (now, note) = line(&home, &common, &f);
        assert_eq!(now, "7 slots");
        assert!(note.unwrap().ends_with(": the last one that did is used"));
    }
    // mended, it is the file's again, and the one kept is replaced
    put(&home, "{{ max }} trees\n");
    assert_eq!(line(&home, &common, &f), ("7 trees".to_owned(), None));
    assert_eq!(line(&home, &common, &f), ("7 trees".to_owned(), None));
    let kept = std::fs::read_to_string(common.join(crate::log::DIR).join(KEPT));
    assert_eq!(kept.unwrap(), "{{ max }} trees\n");
}

#[test]
fn a_draft_s_faults_name_a_misspelt_field_and_an_error_in_a_state_not_reached_now() {
    assert_eq!(
        faults("{{ max }} {{ range(2) | length }}"),
        Vec::<String>::new()
    );
    assert_eq!(faults(BUILT_IN), Vec::<String>::new());
    // a name of the template's own is no field; one nothing sets is
    let found = faults("{% set free = max - builders %}{{ free }} {{ quued }}");
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("no field `quued` (the fields: builders, doc, "));
    // met only where promotion is stuck, and said once
    let found = faults(
        "{{ max }}{% if promoting_state == \"stuck\" %}{{ promoting_state - 1 }}{% endif %}",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with(", with `promoting_state` \"stuck\""));
    // so is a red promotion's repair, in one of its states alone
    let found = faults(
        "{{ max }}{% for c in promoting_causes %}{% if c.cause == \"promotion red\" and c.state == \"handed in\" %}{{ c.state - 1 }}{% endif %}{% endfor %}",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with(", with a red promotion's repair \"handed in\""));
    let found = faults("{{ max");
    assert!(found[0].starts_with("syntax error: "), "{found:?}");
}

// A list, a cause's own names and a flag reach a template as such: joined, walked and tested by it.
#[test]
fn a_list_a_cause_and_a_flag_reach_the_template() {
    let mut f = Fields::default();
    let own = "{% if designated %}only {% endif %}{{ queued }} [{{ waiting | join(\", \") }}]{% for c in promoting_causes %} {{ c.cause }}/{{ c.repair }}/{{ c.state }}{% endfor %}";
    assert_eq!(said(own, &f), "0 []");
    f.count("queued", 21);
    f.set("designated", true);
    f.set("waiting", vec!["b1", "b2"]);
    let cause =
        |what, state| Value::from_pairs([("cause", what), ("repair", "r2"), ("state", state)]);
    let causes = vec![cause("one", "queued"), cause("two", "running")];
    f.set("promoting_causes", causes);
    assert_eq!(
        said(own, &f),
        "only 21 [b1, b2] one/r2/queued two/r2/running"
    );
}

// The built-in line gives each state by the code's own name for it, where its stage shows.
#[test]
fn the_built_in_format_prints_a_state_by_its_name() {
    let mut f = Fields::default();
    f.set("promoting_state", "checking a red");
    let cause = [("cause", "red"), ("repair", "r2"), ("state", "queued")];
    f.set("promoting_causes", vec![Value::from_pairs(cause)]);
    f.set("main_waits", true);
    f.set("main_waits_repair", "r3");
    f.set("main_waits_state", "handed in");
    f.count("validating", 1);
    f.set("validating_state", "gate");
    f.set("validating_also", vec!["fix-up"]);
    f.set("validation_stuck", "main conflict");
    f.set("validation_stuck_repair", "r4");
    f.set("validation_stuck_state", "running");
    let line = "0 / 0 builders · filings promoting (checking a red - red: r2 queued) · main change waiting on r3 (handed in) · 1 validating (gate + fix-up; stuck - main conflict: r4 running)";
    assert_eq!(built_in(&f), line);
}

mod tracked;
