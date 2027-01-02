// PROCESS: `POOL_TREES_KEPT_BUSY.wishes_outside_said`
// THE GM'S WISHES THAT NOBODY WILL HAND OUT: while work is designated, an open task outside it that came of the GM's words and has stood
// [`STOOD_S`], with no tree and no hold. S2510 and S1222 lay so for three and eight days, until the GM asked again.
//
// WHAT COMES OF THEIR WORDS, as far as a program can see: a file with the field `purpose`, which a filing of the GM's words is asked for
// (`task_add/purpose.rs`), and of the older ones a text that quotes the GM, names a day they spoke or says what they asked. One a program of ours filed has the field
// `watch` and is none. Some of the rest only speak of the GM: one too many costs a line once, and one missed is never seen.

use std::path::Path;

use fancy_regex::Regex;
use karo_lane::pool_hold;
use karo_records::features::task_words;
use karo_text::builder_pool;
use karo_text::names::{own, STAGING};
use karo_text::regex::Lazy;

use super::designated::Set;
use super::goal;
use crate::builder_queue::common_of;
use crate::handout::idle::outside::designated_over;

// How long a wish stands before it is said, in seconds: two days. A GUESS, a knob.
// PROCESS: GUESS
const STOOD_S: f64 = 172_800.0;
// How much of a wish's words its line gives.
// PROCESS: NONE - how much a line prints
const WORDS: usize = 120;

fn built(form: &str) -> Regex {
    karo_text::regex::build(form).unwrap_or_else(|e| unreachable!("{e}"))
}

// The GM's words as a text quotes them, after a colon, a parenthesis or `the GM's message of <time>`, up to a closing quote mark that no letter follows.
static QUOTED: Lazy = Lazy::new(
    |text| text.contains("GM"),
    || {
        built(
            r#"(?s)\bGM(?:'s)?\b(?:[^;'"]{0,80}[:(]\s*| message of [^;'"]{0,100}\s)(['"])(?=\w)(.*?)\1(?!\w)"#,
        )
    },
);

// A day the GM spoke, given as where the task comes from: `(the GM, 2026-12-23, RN-246)`, `as the GM said on 2026-12-25`.
static DATED: Lazy = Lazy::new(
    |text| text.contains("he GM"),
    || built(r"(?:(?:\(|, )the GM,?|\b[Tt]he GM(?: [a-z]+){1,4}) (?:on )?\d{4}-\d\d-\d\d"),
);

// Words by which a text says, with no quotation, that the GM asked for the work: what they asked, a note or an aim of theirs, a complaint on the list.
// The process reviewer's notes (`RN-<n>`) are theirs: a task that one waits on is taken, and not one that only cites a note.
static ASKED: Lazy = Lazy::new(
    |text| {
        ["GM", "complaint #", "RN-"]
            .iter()
            .any(|n| text.contains(n))
    },
    || {
        built(
            r"\b[Tt]he GM (?:ask(?:s|ed) (?:for|that|whether)|want(?:s|ed)|wished|thought) [a-z]|\b[Tt]he GM's (?:RN-\d|message of \d|words? of \d|(?:aim|complaint|idea|proposal|request|wish)\b)|complaint #\d+ \(`make complaints`\)|answers RN-\d|(?:[Ff]rom|left of) the process reviewer notes|RN-\d+ waits? on this task",
        )
    },
);

// A wish that stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wish {
    // `530 T09`.
    pub name: String,
    // The GM's words where the task quotes them, else what it is for, else its title.
    pub words: String,
    // Whether the words are the GM's own.
    pub quoted: bool,
}

// What the GM wished in the task `name` of the title and description `title`, its `purpose` and its text `text`; none where it came of no words
// of theirs.
fn wished(name: String, title: &str, purpose: Option<&str>, text: &str) -> Option<Wish> {
    // up to the section's question lists, whose answers speak of the GM in passing
    let text: Vec<&str> = text
        .lines()
        .take_while(|l| !(l.starts_with("### ") && l.contains(" Questions")))
        .collect();
    let text = text.join("\n");
    let quoted = [title, &text].into_iter().find_map(|t| QUOTED.captures(t));
    let quoted = quoted.as_ref().and_then(|c| Some(c.get(2)?.as_str()));
    let asked = || {
        (DATED.is_match(title) || ASKED.is_match(title) || ASKED.is_match(&text))
            .then(|| task_words::parted(title).0)
    };
    let words = quoted.or(purpose).or_else(asked)?;
    let words: Vec<&str> = words.split_whitespace().collect();
    let words = words.join(" ").chars().take(WORDS).collect();
    Some(Wish {
        name,
        words,
        quoted: quoted.is_some(),
    })
}

// The wishes of `clone` outside the set `set` that stand at `now`, epoch seconds. Read on `staging` alone, by whose commits a file's age is known.
#[must_use]
pub fn waiting(clone: &Path, set: &Set, now: f64) -> Vec<Wish> {
    if !karo_os::work_base::tiered(clone) {
        return Vec::new();
    }
    let common = common_of(clone);
    let held = pool_hold::read(&common);
    let trees = builder_pool::read(&common);
    let started = |name: &str| {
        let mut tasks = trees
            .iter()
            .flat_map(|t| t.tasks.iter().map(|x| own(&t.feature, x)));
        tasks.any(|(key, id)| name == format!("{key} {id}"))
    };
    let mut out = Vec::new();
    for (name, title, file) in goal::open_tasks(clone) {
        let Some(file) = file else { continue };
        if file.other("watch").is_some()
            || set.takes(&name, &[])
            || pool_hold::holding(&held, &name).is_some()
            || started(&name)
        {
            continue;
        }
        if let Some(wish) = wished(name, &title, file.other("purpose"), &file.text) {
            out.push((file.id, wish));
        }
    }
    if out.is_empty() {
        return Vec::new();
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let since = format!("--since={}", karo_os::iso::utc((now - STOOD_S) as u64));
    let added = [
        "log",
        &since,
        "--no-renames",
        "--diff-filter=A",
        "--name-only",
        "--format=",
        *STAGING,
        "--",
        "specs/open",
    ];
    // one whose age cannot be read is not said
    karo_os::newest::git(clone, &added).map_or_else(Vec::new, |young| {
        let young: Vec<&str> = young
            .lines()
            .filter_map(|l| Path::new(l).file_stem()?.to_str())
            .collect();
        out.retain(|(id, _)| !young.contains(&id.as_str()));
        out.into_iter().map(|(_, w)| w).collect()
    })
}

// [`waiting`] under the git common directory `common`; none where nothing is designated, and the whole queue is handed out.
#[must_use]
pub fn told(common: &Path, now: f64) -> Option<Vec<Wish>> {
    let set = designated_over(common)?;
    let clone = karo_text::layout::Layout::from_common(common).coordinator();
    Some(waiting(&clone, &set, now))
}

// The names of those of [`told`].
#[must_use]
pub fn standing(common: &Path, now: f64) -> Option<Vec<String>> {
    Some(told(common, now)?.into_iter().map(|w| w.name).collect())
}

// `all` in one line, with what each asks of the session: in quotation marks only what the GM said.
#[must_use]
pub fn said(all: &[Wish]) -> String {
    if all.is_empty() {
        return "0 task(s) that came of the GM's words have stood two days or more, neither started, designated nor held".to_owned();
    }
    let each = |w: &Wish| match w.quoted {
        true => format!("{} \"{}\"", w.name, w.words),
        false => format!("{} (not their words: {})", w.name, w.words),
    };
    let each: Vec<String> = all.iter().map(each).collect();
    format!(
        "{} task(s) that came of the GM's words have stood two days or more, neither started, designated nor held, so nobody will start them: {} - for each, make designate ADD=\"<task>\" takes it, make pool-hold TASKS=\"<task>\" ON= or UNTIL= REASON=\"<why it waits>\" says why it waits, or make task-withdraw",
        all.len(),
        each.join("; ")
    )
}

#[cfg(test)]
mod tests;
