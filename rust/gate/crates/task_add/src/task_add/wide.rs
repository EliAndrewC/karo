// A TASK OVER MANY MODULES IS TOLD SO AS IT IS FILED, before anyone is briefed on it. A builder of one fills its context by reading and stops
// part way, and a second one reads much of it again. Of the 132 standalone tasks built from 2026-12-29T18Z on, the 9 whose title named four or more Rust
// files or modules held 4 whose builder passed 290,000 tokens, the other 123 held 13 (S3084). That is too weak a sign to refuse on, so it is a note,
// and the filer, who knows the work, decides.

use std::collections::BTreeSet;

use karo_text::regex::Lazy;

use super::could::holds;
use crate::re;

// The Rust files and modules a title names from which it is told.
//
// PROCESS: GUESS
const MANY: usize = 4;

pub(super) static MODULE: Lazy = Lazy::new(
    |title| holds(title, &[".rs", "::", "rust/"]),
    || re(r"[\w/.-]+\.rs\b|\b[a-z_]\w*(?:::[a-z_]\w*)+|\brust/[\w/]+"),
);

// The note on a task titled `title`; "" where it names fewer than [`MANY`] files and modules.
// PROCESS: BUILDER_CONTEXT_CAP.wide_task_told
pub(super) fn told(title: &str) -> String {
    let found = MODULE.find_iter(title).map_while(Result::ok);
    let named: BTreeSet<&str> = found.map(|m| m.as_str()).collect();
    if named.len() < MANY {
        return String::new();
    }
    format!(
        "task-add: its title names {} Rust files or modules, and near half of such tasks fill a builder's context before they are done. Where the parts can land apart, file one task a module, or two, in this one's place (make task-withdraw takes it back)\n",
        named.len()
    )
}

#[cfg(test)]
mod tests {
    use super::told;

    // Catches a wide task filed with no word of it, and a note on one that names the same module many times over or few.
    // Asserts BUILDER_CONTEXT_CAP.wide_task_told.
    #[test]
    fn a_title_of_four_modules_is_told_and_one_of_three_is_not() {
        let wide = "slow: staged::once 3.5, confirmed::tests::whole 4.0, late.rs and rust/gate/crates/plan";
        assert!(told(wide).contains("names 4 Rust files or modules"));
        for few in [
            "slow: staged::once, late.rs and rust/gate/crates/plan",
            "a::b, a::b, a::b and a::b",
            "a hook that says too much",
        ] {
            assert_eq!(told(few), "", "{few}");
        }
    }
}
