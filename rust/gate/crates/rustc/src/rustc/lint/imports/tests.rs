// The messages of a pass that say nothing of an import.

use std::path::Path;

use super::{Ran, Said};

#[test]
fn a_message_of_another_lint_says_nothing() {
    let ran = Ran {
        code: 0,
        stdout: r#"{"reason":"compiler-message","message":{"code":{"code":"dead_code"}}}"#
            .to_owned(),
        stderr: String::new(),
    };
    let mut said = Said::default();
    assert_eq!(said.hear(Path::new("rust/a"), &ran), Some(()));
    assert!(said.fixes.is_empty() && said.unused.is_empty());
}
