// The word to a builder that the sampler ended busy loops working in its tree (`measure_sampler`'s `busy.rs`). The builder's next Bash call
// prints it and takes it away (`builder_memory_hooks/loops.rs`). It is one JSON file, named by the tree's holder: `{"utc", "ended", "why"}`,
// `ended` the loops ended since the word was last read.

use std::path::{Path, PathBuf};

// The word's file for the tree `holder` holds, in the clone whose git common directory is `common`.
#[must_use]
pub fn file(common: &Path, holder: &str) -> PathBuf {
    common
        .join("karo-events/samples/busy-loops")
        .join(crate::tree_memory::named(holder))
}

#[cfg(test)]
mod tests {
    // Asserts COMPILER_RUNS_SUPERVISED.load_bounded.
    // Would catch one holder's word read as another's.
    #[test]
    fn a_word_is_named_by_its_tree_s_holder() {
        assert_eq!(
            super::file(std::path::Path::new("/c/.git"), "536 T01"),
            std::path::Path::new("/c/.git/karo-events/samples/busy-loops/536-T01.json")
        );
    }
}
