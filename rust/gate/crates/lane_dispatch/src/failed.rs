// WHAT A FAILURE IS SAID AS: the words made of an error where a caller logs or returns them as text. Named functions, each tested once for
// every site: a closure in a `map_err` that only a failing system call runs is a function no test of its site calls.

use std::fmt::{Debug, Display};

// The words of `e`.
pub(crate) fn said(e: impl Display) -> String {
    e.to_string()
}

// `e` as it stands, for one that has no words of its own.
pub(crate) fn shown(e: impl Debug) -> String {
    format!("{e:?}")
}

// The words of an error, after `what` it was met at: a path, or a command.
pub(crate) fn at<E: Display>(what: impl Display) -> impl FnOnce(E) -> String {
    move |e| format!("{what}: {e}")
}

#[cfg(test)]
mod tests {
    use super::{at, said, shown};

    // Catches a failure logged without its words, or without the path it was met at.
    #[test]
    fn a_failure_keeps_its_words_and_says_where_it_was_met() {
        let gone = || std::io::Error::other("no space");
        assert_eq!(said(gone()), "no space");
        assert_eq!(shown(Some(1)), "Some(1)");
        assert_eq!(at("/a/b")(gone()), "/a/b: no space");
    }
}
