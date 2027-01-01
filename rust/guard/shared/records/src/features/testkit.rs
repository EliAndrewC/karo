// What a test of any crate lays of a feature.

use std::path::Path;

use super::review_record::path;

// Lays `text` as the whole plan review record of feature directory `dir`, made where there is none yet, where every reader looks for it. A
// test's repository is made before this: until then the record stands beside the plan, where nothing reads it afterwards.
//
// # Panics
//
// It cannot be written.
pub fn review(dir: &Path, text: impl AsRef<str>) {
    std::fs::create_dir_all(dir).unwrap();
    let to = path(dir);
    std::fs::create_dir_all(to.parent().unwrap_or(dir)).unwrap();
    std::fs::write(to, text.as_ref()).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch: a test's review record laid where no reader looks.
    #[test]
    fn a_review_is_laid_where_it_is_read() {
        let t = karo_os::tempdir::TempDir::new("testkit-review");
        review(t.path(), "{}");
        assert_eq!(std::fs::read_to_string(path(t.path())).unwrap(), "{}");
    }
}
