// Citations of the decisions another project holds.

use super::{has, judge, put, run, world, P, WAIT, WAITS};
use crate::process::elsewhere::LIST;

// Catches a citation of another project's decision owed a check here, that decision written into a row beside one of ours, its old row
// kept as one this tool could not read, and a decision on no list passed over.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn a_decision_another_project_holds_is_no_claim_here() {
    let root = world("process-elsewhere");
    put(&root, LIST, "{\"shop\": {\"FAR_RULE\": [\"kept\"]}}");
    put(
        &root,
        "scripts/far.sh",
        &format!("# {P} FAR_RULE.kept\nN=1\n"),
    );
    let both = format!("# {P} SLOW_RULE, FAR_RULE.kept\nN=2\n");
    put(&root, "scripts/both.sh", &both);
    put(
        &root,
        "scripts/ghost.sh",
        &format!("# {P} GHOST_RULE\nN=3\n"),
    );
    let row = r#"{"scripts/far.sh::N=1#FAR_RULE": {"pages": {"FAR_RULE": {"blocks": ["b1"], "ident": "i"}}}}"#;
    put(&root, "docs/process/claims-index.json", row);
    put(
        &root,
        "docs/process/claims-blocks.json",
        r#"{"b1": "Far."}"#,
    );
    let (_, said) = run(&root, &["owed"]);
    assert!(!said.contains("FAR_RULE"), "{said}");
    has(&said, "scripts/both.sh::N=2#SLOW_RULE");
    has(&said, "scripts/ghost.sh::N=3#GHOST_RULE");
    let reply = [
        WAIT,
        WAITS,
        "scripts/both.sh::N=2#SLOW_RULE",
        "scripts/ghost.sh::N=3#GHOST_RULE",
    ];
    let reply = reply.map(|k| format!("VERDICT {k} IN-STEP - as decided\n"));
    let (code, said) = judge(&root, &reply.concat());
    assert_eq!(code, 0, "{said}");
    assert!(!said.contains("kept as they stood"), "{said}");
    let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap();
    let index: serde_json::Value =
        serde_json::from_str(&read("docs/process/claims-index.json")).unwrap();
    assert_eq!(index.as_object().unwrap().len(), 4);
    let pages = &index["scripts/both.sh::N=2#SLOW_RULE"]["pages"];
    assert!(pages["SLOW_RULE"].is_object() && pages["FAR_RULE"].is_null());
    assert!(!read("docs/process/claims-blocks.json").contains("Far."));
}
