// The carry's own pieces, tested beside it.

// A carried finding is filed with a kind tag, a local fix in the domain of the change it names or was found on, so it counts under
// a kind once it lands; a title already tagged is kept as it is, and one whose domain nothing settles is refused with the tags to give.
// Asserts TASK_APPROACH_ANSWERED.finding_takes_domain.
// Asserts TASK_IS_ITS_OWN_FILE.compiler_asked.
#[test]
fn a_carried_finding_is_filed_tagged_a_local_fix_in_the_domain_of_its_change() {
    let dir = karo_gate_core::ci::fixtures::scratch("tier-review-kinded");
    let tree = dir.path();
    let home = "specs/open/features/477-x";
    karo_gate_core::ci::fixtures::tasks(tree, home, &["T5 [kind: speed/map] x"]);
    let kinded = |title: &str, parents: &[String]| {
        super::kinded(tree, title, parents).unwrap_or_else(|no| no.why)
    };
    assert_eq!(
        kinded("[bugfix] a slip (edge, on abc, 477 T5)", &[]),
        "[bugfix] [kind: local/map] a slip (edge, on abc, 477 T5)"
    );
    assert_eq!(
        kinded("a slip (edge, on abc)", &["477 T5".to_owned()]),
        "[kind: local/map] a slip (edge, on abc)"
    );
    let no = kinded("a slip (edge, on abc, 477 T6)", &[]);
    assert!(no.contains("KIND=local/map or KIND=local/tooling"), "{no}");
    let file = super::file_task(tree, "477", "a slip that names no file", &[]);
    assert!(file.unwrap_err().why.starts_with("no task, file or"));
    assert_eq!(
        kinded("a slip [domain: tooling]", &[]),
        "[kind: local/tooling] a slip [domain: tooling]"
    );
    assert_eq!(
        kinded("[kind: docs/map] a slip (477 T5)", &[]),
        "[kind: docs/map] a slip (477 T5)"
    );
}

// Would catch a finding about documents alone filed for a builder that compiles, or one that also names code filed for one that does not.
// Asserts TASK_IS_ITS_OWN_FILE.compiler_asked.
// Asserts EDGE_FINDING_CARRIED_AS_TASK.edge_carried.
// Asserts TASK_APPROACH_ANSWERED.finding_takes_domain.
#[test]
fn a_carried_finding_that_names_documents_alone_is_filed_as_docs() {
    let dir = karo_gate_core::ci::fixtures::scratch("tier-review-kinded-docs");
    let kinded = |title: &str| super::kinded(dir.path(), title, &[]).unwrap();
    let docs = "`docs/process/X/why.md:12` still says ten (edge, 477 T6), as docs/process/a.md.";
    assert_eq!(kinded(docs), format!("[kind: docs/tooling] {docs}"));
    for code in [
        "docs/process/X/why.md:12 disagrees with rust/gate/a.rs:9",
        ".settings/knobs.json lacks a row",
        "a slip that names no file [domain: tooling]",
    ] {
        assert_eq!(kinded(code), format!("[kind: local/tooling] {code}"));
    }
}

// Would catch a finding whose title `make task-add` refuses, or whose words past a description's length are lost.
// Asserts TASK_IS_ITS_OWN_FILE.form_refused.
#[test]
fn a_finding_is_filed_in_form_and_a_long_one_whole_in_its_details() {
    let text = "[domain: map] a::b in rust/a.rs:9 says ten: it is nine";
    let title = super::worded(text, &format!("the tier review: {text}"));
    let want = "a.b in rust/a.rs.9 says ten - it is nine";
    let told = "the tier review: [domain: map] a::b in rust/a.rs:9 says ten: it is nine";
    assert_eq!(super::in_parts(&title), (want, told.to_owned(), ""));
    let long = format!("a slip: {}", "word ".repeat(200).trim_end());
    let title = super::worded(&long, &long);
    let (short, about, details) = super::in_parts(&title);
    assert_eq!(karo_text::task_parts::faults(short, &about), [""; 0]);
    assert_eq!(details, long);
}
