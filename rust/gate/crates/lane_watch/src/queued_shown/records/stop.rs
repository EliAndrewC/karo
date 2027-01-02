// What a stopped builder's own words wait for, where its stop also names tasks (S3800). The tasks it names are no proof: S2644's stop named
// S2645 and waited for thirty reviews, and S2630's would have read as able to start with any task named.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
//
// A stop is read as a wait on its tasks only where its words speak of them or of a landing. Words that tell neither that nor a date, a count
// of things still to come or a word of the GM's are `Unplaced`, and so is a stop with no words: nobody can tell, and it is never good.
//
// ITS WEAKNESS: the words are matched, not understood. A condition told in words that are not listed here, beside a task's name and a
// landing, reads as the landing alone.

use karo_records::features::{gm_word, waits};

use super::only_names;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Words {
    // the landing of the tasks it names
    Landing,
    // what no record here tells the end of: data, a number of runs, the GM's word
    Cannot,
    // a date, over once it is past
    Date(f64),
    Unplaced,
}

// What comes with time and is counted.
const THINGS: [&str; 27] = [
    "runs",
    "times",
    "reviews",
    "replays",
    "samples",
    "readings",
    "figures",
    "data",
    "turns",
    "trials",
    "sections",
    "rebuilds",
    "amendments",
    "landings",
    "lines",
    "hours",
    "day",
    "days",
    "week",
    "weeks",
    "tasks",
    "builders",
    "changes",
    "hand-ins",
    "validations",
    "promotions",
    "launches",
];

// Those of them that stand in a plain wait on tasks too, and count only where the words say they are to be finished.
const WORKED: [&str; 4] = ["tasks", "builders", "changes", "lines"];

const FINISHED: [&str; 5] = ["finished", "done", "ended", "measured", "filed"];

const COUNTS: [&str; 27] = [
    "a", "an", "no", "none", "enough", "more", "few", "first", "whole", "full", "two", "three",
    "four", "five", "six", "seven", "eight", "nine", "ten", "twelve", "fifteen", "twenty",
    "thirty", "forty", "fifty", "hundred", "each",
];

// What says that they are still to come.
const WANTED: [&str; 22] = [
    " ask",
    "need",
    "want",
    "owed",
    " yet",
    "so far",
    "once ",
    "not met",
    "unmet",
    "not begun",
    "not passed",
    "not over",
    "only begun",
    "not there",
    "not exist",
    "must ",
    "waits for",
    "until ",
    "not before ",
    "still to ",
    "required",
    "to come",
];

const LANDS: [&str; 8] = [
    "handed in",
    "land",
    "develop",
    "staging",
    "at work",
    "in progress",
    "being built",
    "built inside",
];

// The words of `said`, each without the marks around it.
fn split(said: &str) -> Vec<&str> {
    let mark = |c: char| !c.is_alphanumeric();
    said.split_whitespace()
        .map(|w| w.trim_matches(mark))
        .filter(|w| !w.is_empty())
        .collect()
}

// `why` without each `until <tasks> land` that names none but `after`, and whether there was one. `key` is the stopped task's feature.
fn without_landing(why: &str, key: &str, after: &[String]) -> (String, bool) {
    let (mut rest, mut left, mut any) = (String::new(), why, false);
    while let Some((before, from)) = left.split_once("until ") {
        rest.push_str(before);
        let names = from.split_once(" land").filter(|(names, _)| {
            only_names(key, &names.replace("standalone ", ""))
                .is_some_and(|all| all.iter().all(|n| after.contains(n)))
        });
        left = if let Some((_, on)) = names {
            any = true;
            on.strip_prefix('s').unwrap_or(on)
        } else {
            rest.push_str("until ");
            from
        };
    }
    (rest + left, any)
}

// Whether `said`, in small letters, tells of things that come with time: with how many of them, and with that they are still to come.
fn counted(said: &str) -> (bool, bool) {
    let wanted = WANTED.iter().any(|w| said.contains(w));
    let finished = FINISHED.iter().any(|w| said.contains(w));
    let words = split(said);
    let number = |w: &&str| COUNTS.contains(w) || w.replace(',', "").parse::<u32>().is_ok();
    let thing = |w: &str| THINGS.contains(&w) && (finished || !WORKED.contains(&w));
    let mut all = words
        .iter()
        .enumerate()
        .filter(|(_, w)| thing(w))
        .peekable();
    let some = all.peek().is_some() && wanted;
    let many = all.any(|(i, _)| words[i.saturating_sub(4)..i].iter().any(|w| number(w)));
    (some, some && many)
}

// The latest time that `said` names as the one it waits for.
fn date(said: &str) -> Option<f64> {
    let after = ["until ", "not before "]
        .iter()
        .flat_map(|o| said.split(o).skip(1));
    let first = after.filter_map(|s| split(s).first().copied());
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    let times = first.filter_map(|w| waits::time(w).map(|t| t as f64));
    times.reduce(f64::max)
}

// Whether `said` speaks of one of `after` by its id: `S12`, `T8`, `F502.T8`.
fn speaks_of(said: &str, after: &[String]) -> bool {
    let ids = after
        .iter()
        .filter_map(|a| a.split_once(' '))
        .map(|(_, id)| id);
    let named: Vec<String> = said
        .split(|c: char| !c.is_alphanumeric())
        .map(|w| super::name("", w).trim().to_owned())
        .collect();
    ids.into_iter().any(|id| named.iter().any(|n| n == id))
}

// What the reason `why` of a stop of a task of the feature `key` waits for, where the stop names the tasks `after`.
pub fn read(why: &str, key: &str, after: &[String]) -> Words {
    if gm_word::said(why) {
        return Words::Cannot;
    }
    let (rest, landing) = without_landing(why, key, after);
    let small = rest.to_lowercase();
    let (some, many) = counted(&small);
    if many {
        return Words::Cannot;
    }
    if let Some(t) = date(&rest) {
        return Words::Date(t);
    }
    let lands = LANDS.iter().any(|w| small.contains(w));
    let names = speaks_of(&rest, after);
    let bare = landing && split(&rest).is_empty();
    if !some && (bare || (landing && (lands || names)) || (lands && names)) {
        Words::Landing
    } else {
        Words::Unplaced
    }
}

#[cfg(test)]
mod tests;
