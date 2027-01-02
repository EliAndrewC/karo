// Whether a hold rests on a message that the GM typed: its reason gives their day and quotes their words, a message of that day holds the
// words, they ask to put something off, and they are of the task held. The session writes the reason itself, so the reason's own say that
// the GM asked for it is worth nothing (S2683).

use std::collections::BTreeSet;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_lane::pool_hold::Held;
use karo_os::iso;
use karo_os::transcript::norm;
use karo_text::names::STANDALONE;

use crate::turns::said::Theirs;

fn built(form: &str) -> Regex {
    karo_text::regex::build(form).unwrap_or_else(|e| unreachable!("{e}"))
}

// The GM given with a day: `the GM, 2026-12-25`, and after a colon what they said on it.
static CITED: LazyLock<Regex> = LazyLock::new(|| {
    built(r"\b[Tt]he GM,? (?:on )?(\d{4}-\d\d-\d\d)(?: ~?\d\d:\d\dZ)?(?:: ?([^;(]+))?")
});
static QUOTED: LazyLock<Regex> = LazyLock::new(|| built(r#""([^"]+)""#));
// From how many words on a quotation tells one message from others (a GUESS, a knob).
// PROCESS: GUESS
const WORDS: usize = 3;

// A task by its id, `S12`, `F502.T08` or `502 T08`, or a whole feature, `feature 502`.
const ID: &str = r"(?:S ?\d+[a-z]?|(?:F|feature )?\d+[.: ]T\d+[a-z]?|(?:F|feature )\d+)";

// The sentences by which a thing is asked to be put off, each with what it is asked of as `what`: a task, several, or a word for one. A
// sentence is one of them from its first word to its last, for words left over can turn it round in more ways than a list could hold
// (`It's ridiculous that S12 can wait`). What they miss counts as no ask, which can only raise the figure.
static ASKS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    let one = format!(r"(?:{ID}|(?:that|this) feature|that|this|it|them|those|these)\b");
    let what = format!(r"(?P<what>{one}(?:(?:, and |, | and ){one})*)");
    let lead = r"(?:(?:yes|yeah|yep|ok|okay|sure|please|and|but|then|also|now|just|actually|for now|let's|i think|(?:you|we) (?:can|should)|i(?:'d| would)? (?:want|like|prefer)(?: you| us)? to),? )*";
    let off =
        r"(?:held|put off|put on hold|deferred|postponed|paused|shelved|parked|left for later)";
    let end = r"(?:tomorrow|later|then|next week|(?:mon|tues|wednes|thurs|fri|satur|sun)day|the (?:week's )?reset|the end of the (?:day|week))";
    let until = format!(
        r"(?:until|till) (?:{end}|(?:after )?{ID}(?: is (?:done|finished)| lands| has landed)?)"
    );
    let span = r"(?:for )?(?:a|this|the|some|a few|\d+) (?:day|week|while|bit|time)s?";
    let tail = format!(
        r"(?: (?:for (?:now|later|today)|{span}|{until}|today|tonight|back|too|as well|then|now|yet|any ?time soon)\b)*"
    );
    [
        format!(r"(?:hold off on|hold off|hold back|hold|wait with|defer|postpone|pause|shelve|park|put off) {what}"),
        format!(r"put {what} (?:off|aside|on hold)"),
        format!(r"(?:let|leave|save) {what} (?:wait|for later|for now|alone)"),
        format!(r"{what} (?:can|could|should) (?:both |all )?(?:wait|be {off})"),
        format!(r"(?:don't|do not|i (?:don't|do not) want (?:you |us )?to) (?:start|begin|touch|work on) {what}"),
    ]
    .map(|form| built(&format!("(?i)^{lead}{form}{tail}[.!]?$")))
    .into()
});
static END: LazyLock<Regex> = LazyLock::new(|| built(r"(?<=[.?!])\s+"));
// A task or a feature by its parts.
static NAMED: LazyLock<Regex> = LazyLock::new(|| {
    built(r"(?i)\b(?:S ?(\d+[a-z]?)|(?:F|feature )?(\d+)[.: ]T0*(\d+[a-z]?)|(?:F|feature )(\d+))\b")
});

// What the GM's messages say of a hold on a task.
#[derive(Debug, Clone, PartialEq)]
pub enum Asked {
    // the reason cites no day of theirs, or quotes nothing they said on it
    Unquoted,
    // no message of the day holds the words, or none sent by then
    Unfound,
    // theirs, at this time, and of something else
    Other(f64),
    // theirs, and no ask to put anything off
    NoHold(f64),
    Yes(f64),
}

impl Asked {
    pub fn said(&self) -> String {
        let at = |t: &f64| super::super::utc(*t);
        match self {
            Self::Unquoted => "it quotes no words of the GM's with their day".to_owned(),
            Self::Unfound => "no message of the GM's on that day holds its words".to_owned(),
            Self::Other(t) => format!("the GM's message of {} is not of this task", at(t)),
            Self::NoHold(t) => format!("the GM's message of {} asks for no hold", at(t)),
            Self::Yes(t) => format!("THE GM ASKED for it at {}", at(t)),
        }
    }

    // When the message was sent.
    fn at(&self) -> Option<f64> {
        match self {
            Self::Unquoted | Self::Unfound => None,
            Self::Other(t) | Self::NoHold(t) | Self::Yes(t) => Some(*t),
        }
    }

    // How near it comes to an ask, so that the best of several messages is told.
    fn rank(&self) -> u8 {
        match self {
            Self::Unquoted => 0,
            Self::Unfound => 1,
            Self::Other(_) => 2,
            Self::NoHold(_) => 3,
            Self::Yes(_) => 4,
        }
    }
}

// The days that `reason` cites the GM for, and the words it gives as theirs, each as its parts between the cuts marked `[...]`.
fn cited(reason: &str) -> (BTreeSet<String>, Vec<Vec<String>>) {
    let reason = norm(reason);
    let (mut days, mut words) = (BTreeSet::new(), Vec::new());
    for c in CITED.captures_iter(&reason).map_while(Result::ok) {
        days.insert(c[1].to_owned());
        words.extend(c.get(2).map(|m| m.as_str().replace('"', "")));
    }
    let quoted = QUOTED.captures_iter(&reason).map_while(Result::ok);
    words.extend(quoted.map(|c| c[1].to_owned()));
    let parts = |w: String| -> Vec<String> {
        let parts = w.split("[...]");
        let trim = |p: &str| {
            let p = p.trim().trim_end_matches(['.', ',']);
            p.to_lowercase()
        };
        parts.map(trim).filter(|p| !p.is_empty()).collect()
    };
    let long =
        |p: &Vec<String>| !p.is_empty() && p.iter().all(|p| p.split_whitespace().count() >= WORDS);
    (days, words.into_iter().map(parts).filter(long).collect())
}

// The GM's day `day`, by UTC or by their own clock: from and to, epoch seconds.
fn span(day: &str) -> (f64, f64) {
    let from = iso::epoch(&format!("{day}T00:00:00Z"));
    let behind = i32::try_from(-iso::gm_utc_offset_hours()).unwrap_or_default();
    (from, from + 86_400.0 + 3600.0 * f64::from(behind.max(0)))
}

// The days whose messages `holds` ask to be read, each from and to: those cited with words of theirs.
pub fn days<'h>(holds: impl Iterator<Item = &'h Held>) -> Vec<(f64, f64)> {
    let of = |h: &Held| {
        let (days, words) = cited(&h.reason);
        days.into_iter().filter(move |_| !words.is_empty())
    };
    let all: BTreeSet<String> = holds.flat_map(of).collect();
    all.iter().map(|d| span(d)).collect()
}

// Whether `said` names the task `name` (`502 T8`, `standalone S12`), by its id or by its whole feature.
fn names(said: &str, name: &str) -> bool {
    NAMED.captures_iter(said).map_while(Result::ok).any(|c| {
        let of = |n: usize| c.get(n).map(|m| m.as_str().to_lowercase());
        match (of(1), of(2), of(3)) {
            (Some(own), ..) => name == format!("{STANDALONE} S{own}"),
            (_, Some(key), Some(id)) => name == format!("{key} T{id}"),
            _ => of(4).is_some_and(|key| name.split(' ').next() == Some(&key)),
        }
    })
}

// What the message `m` says of a hold on `name` whose reason gives `parts` as its words, where it holds them all.
fn of(m: &Theirs, parts: &[String], name: &str) -> Option<Asked> {
    let low = m.said.to_lowercase();
    if !parts.iter().all(|p| low.contains(p)) {
        return None;
    }
    // the sentences that the words stand in; words over several stand in the whole message
    let all: Vec<&str> = END.split(&m.said).map_while(Result::ok).collect();
    let quoted = |s: &&str| {
        let s = s.to_lowercase();
        parts.iter().any(|p| s.contains(p))
    };
    let mut own: Vec<&str> = all.iter().copied().filter(quoted).collect();
    if own.is_empty() {
        own = all;
    }
    let any = |s: &str| NAMED.is_match(s).unwrap_or(false);
    let about = names(&m.said, name) || names(&m.answers, name);
    // a sentence that names tasks and not this one is of those
    let of_it = |s: &str| names(s, name) || (!any(s) && about);
    if !own.iter().any(|s| of_it(s)) {
        return Some(Asked::Other(m.at));
    }
    let asks = |s: &&str| {
        ASKS.iter().any(|form| {
            let Some(c) = form.captures(s.trim()).ok().flatten() else {
                return false;
            };
            let what = &c["what"];
            if any(what) {
                names(what, name)
            } else {
                of_it(s)
            }
        })
    };
    Some(if own.iter().any(asks) {
        Asked::Yes(m.at)
    } else {
        Asked::NoHold(m.at)
    })
}

// What each of `messages` that holds the words of `hold` says of it on the task `name`; none where its reason quotes no words of a day.
pub fn heard(hold: &Held, name: &str, messages: &[Theirs]) -> Option<Vec<Asked>> {
    let (days, words) = cited(&hold.reason);
    if days.is_empty() || words.is_empty() {
        return None;
    }
    let spans: Vec<(f64, f64)> = days.iter().map(|d| span(d)).collect();
    let within = |m: &&Theirs| spans.iter().any(|(a, b)| (*a..*b).contains(&m.at));
    let sent = messages.iter().filter(within);
    let said = sent.flat_map(|m| words.iter().filter_map(move |w| of(m, w, name)));
    Some(said.collect())
}

// The best of what was `heard`, by the messages sent by then.
pub fn best(heard: Option<&Vec<Asked>>, by: f64) -> Asked {
    let Some(all) = heard else {
        return Asked::Unquoted;
    };
    let sent = all.iter().filter(|a| a.at().is_some_and(|at| at <= by));
    sent.max_by_key(|a| a.rank())
        .cloned()
        .unwrap_or(Asked::Unfound)
}

#[cfg(test)]
mod tests;
