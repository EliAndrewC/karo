// `specs/` is no crate's read: the record of the work changes all day, and each filing would compile and run the tests of every crate that
// declares the whole tree. No test reads the live `specs/`: it is given a fixture, or what it asks is a check of the filing. A manifest
// that names a file there is refused (`rustc`'s `kept/specs.rs`), since no change of that file would run its test again. The records that
// stand elsewhere (`karo_text::work_record`) are held to the same.

use karo_text::work_record;

// Whether `path`, from the repository's root, is under `specs/` or another record of the work.
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test
pub(crate) fn holds(path: &str) -> bool {
    path.starts_with("specs/") || work_record::holds(path)
}

// Does the declared read `read` name a file of `specs/`, by its path or by a feature's or a task's id (`F463/migration.md`, `S118`), or
// another record?
// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test
#[must_use]
pub fn named(read: &str) -> bool {
    let id = read.split(['/', '.']).next().unwrap_or_default();
    let number = id.strip_prefix(['F', 'S']).unwrap_or_default();
    let numbered = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    id == "specs" || numbered || work_record::holds(read)
}

#[cfg(test)]
mod tests;
