// A part's crates gathered from what each one gave.

use std::path::PathBuf;

use super::{gathered, Part, Ran, Verdict};

// Asserts COMPILER_PLACES_SHARED.builds_joined_by_family.
#[test]
fn a_crate_s_red_line_and_its_ended_run_are_kept_under_its_manifest() {
    let found = [PathBuf::from("rust/a/Cargo.toml")];
    let part = Part {
        cmd: "test",
        found: &found,
        inputs: None,
    };
    let built = gathered(&part, |_| {
        let ask = (Verdict::default(), false);
        let ran = Ran {
            code: 1,
            stdout: String::new(),
            stderr: String::new(),
        };
        (ask, Some("stands".to_owned()), Some(ran))
    });
    assert_eq!(built.across[&found[0]], "stands");
    assert_eq!(built.done[&found[0]].code, 1);
}
