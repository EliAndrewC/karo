use std::collections::BTreeSet;

use super::annotate;

const SRC: &str = "// fn ghost() {\nfn outer(v: [u8; 2]) -> u8 {\n    let s = \"} |x| {\";\n    let c = '{';\n    let r = r#\"\"{\"#;\n    /* { /* } */ */\n    let f = v.map(|x| x + 1);\n    if a || b {\n        inner();\n    }\n}\n\ntrait T {\n    fn declared(&self);\n}\nconst A: u8 = 1;\nfn later<'a>() { let g = move |y| y; }\n";

// Asserts COVERAGE_FLOOR_FULL.own_lines_own_tests.
// Catches a brace in a literal or comment moving a line to another function, and a closure told as a branch.
#[test]
fn each_line_stands_under_its_function_with_what_did_not_run_and_its_code() {
    let never = BTreeSet::from([7, 9]);
    let got = annotate(SRC, &[7, 8, 9, 16, 17, 99], &never);
    assert_eq!(
        got,
        "  ~ in outer:\n  ~ 7 [closure never called] let f = v.map(|x| x + 1);\n  ~ 8 [not run] if a || b {\n  ~ 9 [function never called] inner();\n  ~ in outside any function:\n  ~ 16 [not run] const A: u8 = 1;\n  ~ in later:\n  ~ 17 [not run, holds a closure] fn later<'a>() { let g = move |y| y; }\n"
    );
}
