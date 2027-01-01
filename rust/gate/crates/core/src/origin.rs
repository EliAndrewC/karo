// PROCESS: NEW_TASKS_COUNTED_BY_KIND.kinds_apart
// WHERE A TASK COMES FROM: the value of the field `origin` in its file, which `make task-add` writes and `make task-origins` counts by. The four
// are told apart because one number of tasks filed cannot say whether work was decided on or came back. The last two name the task or
// the commit they follow, as the regression tag does.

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
            Self::Unknown => "unknown".to_owned(),
        }
    }
}

// `given` read as an origin.
//
// # Errors
// It is none of the five words, or names no task or commit where it must; the refusal opens with what was given.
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
        _ => Err(format!("`{given}` is no origin")),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, Origin};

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
        ] {
            assert_eq!(parse(word).unwrap().written(), word);
        }
        assert!(matches!(
            parse(" recent 529:t14 ").unwrap(),
            Origin::Recent(_)
        ));
        for bad in ["", "recent", "unfinished yesterday", "new S12", "planned"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
