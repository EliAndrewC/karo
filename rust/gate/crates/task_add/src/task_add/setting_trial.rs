// A TASK THAT TRIES A SETTING IS FILED ONLY WHERE ITS TITLE NAMES THE SETTING'S PAGE. A value is tried by setting it: that opens a trial, and the
// page under `.settings/sheets/` says what judges it and when. S2890 was filed for a replay of its own of `compiler-places`, and withdrawn.
//
// Read from the title: a setting's name in full beside a word of trying ([`TRIED`]), at most [`APART`] characters between. A name of one word
// (`builders`) is a plain word too, so it counts only in a code span. Of 2,415 titles on 2026-12-29 that asks 2, S2890 and one that names a
// replay beside the setting.
//
// The answer is in the title itself: one that names the page, or `make settled`, says by what the trial is judged, and is filed.

use std::ops::Range;
use std::path::Path;

use karo_lane_facts::knobs::list::{Knobs, Place, SHEETS};
use karo_text::regex::Lazy;

use super::could::holds;
use crate::re;
use crate::{reply, Reply};

const TRIED: &str = "tried|try|trying|trials?|tested|testing|compared|comparison|replay(ed)?";
// PROCESS: GUESS
const APART: usize = 40;

// A word of trying. Built once, and for a title that could hold one: a pattern of each setting's name with it was built at each filing for
// every name the title held, and `builders` is one.
// PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten
static TRY: Lazy = Lazy::new(
    |title| {
        holds(
            title,
            &["tried", "try", "trial", "test", "compar", "replay"],
        )
    },
    || re(&format!(r"(?i)\b({TRIED})\b")),
);

// The places in `title` where `name` stands for the setting: in a code span where it is one word, else no part of a longer name or a path,
// and not set there (`name=`).
fn stands<'a>(title: &'a str, name: &'a str) -> impl Iterator<Item = Range<usize>> + 'a {
    let inner = |c: char| c.is_alphanumeric() || c == '_';
    let places = title.match_indices(name).map(|(at, _)| at..at + name.len());
    places.filter(move |at| {
        let (before, after) = (&title[..at.start], &title[at.end..]);
        if !name.contains('-') {
            return before.ends_with('`') && after.starts_with('`');
        }
        let goes_on = after.starts_with(|c| inner(c) || c == '-' || c == '=')
            || after
                .strip_prefix('.')
                .is_some_and(|a| a.starts_with(inner));
        !goes_on && !before.ends_with(|c| inner(c) || c == '/' || c == '-')
    })
}

// The setting of the tree `root` that `title` tries, with its page.
fn tried(root: &Path, title: &str) -> Option<(String, String)> {
    let tries: Vec<_> = TRY.find_iter(title).map_while(Result::ok).collect();
    if tries.is_empty() {
        return None;
    }
    let near = |at: Range<usize>| {
        tries.iter().any(|t| {
            let between = title.get(t.end()..at.start);
            let between = between.or_else(|| title.get(at.end..t.start()));
            between.is_some_and(|b| b.chars().count() <= APART)
        })
    };
    let knobs = Knobs::of(root).ok()?;
    let found = knobs.names().find_map(|name| {
        stands(title, name).find(|at| near(at.clone()))?;
        match knobs.knob(name).ok()?.place? {
            Place::Sheet(page) => Some((name.to_owned(), page)),
            Place::General => Some((name.to_owned(), "general".to_owned())),
            Place::Never(_) => None,
        }
    });
    found
}

// `make task-add`'s refusal of a `title` that tries a setting and names no page, nothing written; recorded (`make guard-log GUARD=task-add`).
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.view_from_the_page
pub(super) fn refusal(root: &Path, title: &str) -> Option<Reply> {
    if title.contains(SHEETS) || title.contains("make settled") {
        return None;
    }
    let (name, page) = tried(root, title)?;
    super::record("blocked", title, "setting-trial");
    Some(reply(
        String::new(),
        format!(
            "task-add: refused, nothing written - the title tries the setting `{name}`, which takes no task: read {SHEETS}/{page}.md and `make settled SET={name}`, then `make tiers SET={name}=<value> REASON=\"<why>\"` sets it and the look is taken by itself. A task all the same (a reader, a tool, a trial that page asks for): name {SHEETS}/{page}.md in the title\n"
        ),
        2,
    ))
}

#[cfg(test)]
mod tests;
