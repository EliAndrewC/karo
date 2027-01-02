use super::{texts, written, Store, FILE};
use std::cell::RefCell;
use std::collections::HashMap;

// Catches a text asked of git though the file holds it, a file written for a few lacking, one that goes on holding what the revision dropped,
// and a torn file's bytes given as a text.
#[test]
fn many_texts_are_asked_of_git_once() {
    let dir = karo_os::testkit::clone_at("stored-texts");
    let asked = RefCell::new(Vec::new());
    let git = |ids: &[&str]| -> HashMap<String, Option<String>> {
        asked
            .borrow_mut()
            .extend(ids.iter().map(|i| (*i).to_owned()));
        let text = |i: &str| (i != "gone").then(|| format!("text of {i}\né"));
        ids.iter().map(|i| ((*i).to_owned(), text(i))).collect()
    };
    let listing = |ids: &[&str]| {
        ids.iter()
            .map(|i| (format!("{i}.md"), (*i).to_owned()))
            .collect()
    };
    let ask = |ids: &[&str], of: &[&str]| {
        let got = texts(&dir, ids, &listing(of), 2, &git);
        for id in ids.iter().filter(|i| **i != "gone") {
            assert_eq!(
                got[*id].as_deref(),
                Some(format!("text of {id}\né").as_str())
            );
        }
        (got.len(), asked.take().join(" "))
    };
    let said = |n: usize, ids: &str| (n, ids.to_owned());
    let file = dir.join(".git").join(FILE);
    assert_eq!(ask(&["a"], &["a", "b"]), said(1, "a"));
    assert!(!file.exists(), "a few are git's alone");
    assert_eq!(
        ask(&["a", "b", "gone"], &["a", "b", "gone"]),
        said(3, "a b gone")
    );
    assert_eq!(ask(&["a", "b"], &["a", "b"]), said(2, ""));
    // one lacking is asked and not kept; two are, and what the listing holds no more is dropped
    assert_eq!(ask(&["a", "c"], &["a", "b", "c"]), said(2, "c"));
    assert_eq!(ask(&["c", "d"], &["b", "c", "d"]), said(2, "c d"));
    assert_eq!(ask(&["a", "b", "c", "d"], &["b", "c", "d"]), said(4, "a"));
    let whole = std::fs::read(&file).unwrap();
    for torn in [
        &whole[..whole.len() - 1],
        &whole[..20],
        &whole[..3],
        b"no number here \nx",
    ] {
        std::fs::write(&file, torn).unwrap();
        assert!(Store::open(&file).is_none());
    }
    assert_eq!(ask(&["b", "c"], &["b", "c"]), said(2, "b c"));
    assert_eq!(
        written(&[("x", "ab".to_owned())]),
        b"4              \nx 2\nab"
    );
}
