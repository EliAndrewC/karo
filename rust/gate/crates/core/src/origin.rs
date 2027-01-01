// PROCESS: NEW_TASKS_COUNTED_BY_KIND.kinds_apart
// WHERE A TASK COMES FROM: the value of the field `origin` in its file, which `make task-add` writes and `make task-origins` counts by. The
// groupings are told apart because one number of tasks filed cannot say whether work was decided on or came back. `recent` and `unfinished`
// name the task or the commit they follow, as the regression tag does. Not every bug was brought by a commit: a standard raised makes a bug
// of what was right before, and parts that do not fit together have none to blame; each is told in words. These are the groupings in use
// now, not all that exists: they may be split, joined or renamed, and `other` takes in words what fits none, so that a missing one shows.

use crate::regresses::{self, Target};

// The field, and its tag in a filing's title.
pub const FIELD: &str = "origin";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    // Work decided on.
    New,
    // A fault of long standing, found by an audit or a reader.
    Old,
    // A fault that a recent task or commit brought in.
    Recent(Target),
    // What a task left half done.
    Unfinished(Target),
    // A fault only by a standard that was raised, with what was raised.
    Standard(String),
    // Parts that do not fit together, with the parts; it blames none of them.
    Seam(String),
    // What fits no grouping here, with what it is.
    Other(String),
    // The filer could not tell.
    Unknown,
}

impl Origin {
    // The field's value.
    #[must_use]
    pub fn written(&self) -> String {
        match self {
            Self::New => "new".to_owned(),
            Self::Old => "old".to_owned(),
            Self::Recent(t) => format!("recent {}", t.written()),
            Self::Unfinished(t) => format!("unfinished {}", t.written()),
            Self::Standard(words) => format!("standard {words}"),
            Self::Seam(words) => format!("seam {words}"),
            Self::Other(words) => format!("other {words}"),
            Self::Unknown => "unknown".to_owned(),
        }
    }
}

// `given` read as an origin.
//
// # Errors
// It is none of the words, names no task or commit where it must, or says nothing where words are owed; the refusal opens with what was
// given. Words hold no square bracket, which would end the title's tag.
pub fn parse(given: &str) -> Result<Origin, String> {
    let given = given.trim();
    let (word, rest) = given.split_once(' ').unwrap_or((given, ""));
    let target =
        || regresses::parse(rest).map_err(|_| format!("`{given}` names no task or commit"));
    match (word, rest) {
        ("new", "") => Ok(Origin::New),
        ("old", "") => Ok(Origin::Old),
        ("unknown", "") => Ok(Origin::Unknown),
        ("recent", _) => target().map(Origin::Recent),
        ("unfinished", _) => target().map(Origin::Unfinished),
        ("standard", _) => words(rest, given).map(Origin::Standard),
        ("seam", _) => words(rest, given).map(Origin::Seam),
        ("other", _) => words(rest, given).map(Origin::Other),
        _ => Err(format!("`{given}` is no origin")),
    }
}

// The words of `given` after its first, on one line.
fn words(rest: &str, given: &str) -> Result<String, String> {
    let words = rest.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.is_empty() || words.contains(['[', ']']) {
        return Err(format!(
            "`{given}` needs a few words, with no square bracket"
        ));
    }
    Ok(words)
}

// `given` where it is an origin that stands in place of a commit.
#[must_use]
pub fn instead_of_a_commit(given: &str) -> Option<Origin> {
    let origin = parse(given).ok()?;
    matches!(
        origin,
        Origin::Standard(_) | Origin::Seam(_) | Origin::Other(_)
    )
    .then_some(origin)
}

#[cfg(test)]
mod tests {
    use super::{instead_of_a_commit, parse, Origin};

    // Catches a follow-up that names nothing taken as one that does, and a value that is not read back as it was written.
    // Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
    #[test]
    fn each_origin_is_read_as_it_was_written_and_a_follow_up_names_what_it_follows() {
        for word in [
            "new",
            "old",
            "unknown",
            "recent S12",
            "recent c44d9a14dc",
            "unfinished 529 T14",
            "unfinished T3",
            "standard a lint now refuses it",
            "seam the queue and the lane",
            "other a wish of the reader",
        ] {
            assert_eq!(parse(word).unwrap().written(), word);
        }
        assert!(matches!(
            parse(" recent 529:t14 ").unwrap(),
            Origin::Recent(_)
        ));
        for bad in [
            "",
            "recent",
            "unfinished yesterday",
            "new S12",
            "planned",
            "standard",
            "seam [a]",
            "other  ",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert!(instead_of_a_commit("seam a and b").is_some());
        assert!(instead_of_a_commit("old").is_none());
    }
}
