// What the agents answered, read from their last messages, and what the steps' report printed. A line that does not hold is no answer: what it was
// of stands on the page as not answered.
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks

use serde_json::{json, Value};

// The lines of the steps' report (`make step-times TEXT=1`): each flag as it stands there, the steps with no estimate, and the seconds that all
// steps took in a day.
#[must_use]
pub fn flags(text: &str) -> (Vec<Value>, Vec<String>, f64) {
    let of = |word: &'static str| {
        text.lines()
            .filter_map(move |l| l.strip_prefix(word))
            .map(str::trim)
    };
    let flags = of("FLAG ").filter_map(|l| serde_json::from_str::<Value>(l).ok());
    let flags = flags.filter(|f| f["step"].is_string()).collect();
    let missing = of("UNESTIMATED ").map(str::to_owned).collect();
    let total = of("TOTAL ").find_map(|l| l.parse().ok());
    (flags, missing, total.unwrap_or_default())
}

// The number that `words` print, and how far it varies from day to day, where they say so: `NUMBER 4.1 VARIES 0.3`.
#[must_use]
pub fn number(words: &str) -> Option<(f64, Option<f64>)> {
    let line = words
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix("NUMBER "))?;
    let (is, varies) = line.split_once(" VARIES ").unwrap_or((line, ""));
    let first = |s: &str| s.split_whitespace().next().and_then(|w| w.parse().ok());
    Some((first(is)?, first(varies)))
}

// The names of a checklist's questions: its list items `- **T1. ...`.
#[must_use]
pub fn questions(checklist: &str) -> Vec<String> {
    let opens = checklist.lines().filter_map(|l| l.strip_prefix("- **"));
    let named = opens.filter_map(|l| l.split_once(". ").map(|(name, _)| name));
    let is = |n: &&str| {
        let digits = n.trim_start_matches(|c: char| c.is_ascii_uppercase());
        digits.len() < n.len() && digits.parse::<u32>().is_ok()
    };
    named.filter(is).map(str::to_owned).collect()
}

// How a report's own numbered line ends: the share, in 100, of its days' tokens that went on what it names.
pub const OF_DAYS: &str = " in 100 of these days' tokens";

// How such a line says that what it names is a file of the GM's own: a finding on it is told to them, and no task is filed.
pub const THEIRS: &str = "the GM's own file";

// The lines that a report numbers itself, in the form of a checklist's questions: the name of each, the share of tokens it ends with, and whether it
// names a file of the GM's own.
#[must_use]
pub fn lines(report: &str) -> Vec<(String, f64, bool)> {
    let share = |l: &str| {
        let words = l.trim_end().strip_suffix(OF_DAYS)?;
        words.rsplit(' ').next()?.parse::<f64>().ok()
    };
    let each = report
        .lines()
        .filter_map(|l| Some((questions(l).pop()?, l)));
    each.map(|(name, l)| {
        (
            name,
            share(l).unwrap_or_default() / 100.0,
            l.contains(THEIRS),
        )
    })
    .collect()
}

// The names and the answer of a line `<name>, <name>: <answer>`, where every name is one of `names`.
fn named<'a>(line: &'a str, names: &[String]) -> Option<(Vec<&'a str>, &'a str)> {
    let line = line.trim_start_matches(['-', ' ', '`', '*']);
    let (who, what) = line.split_once(':')?;
    let who: Vec<&str> = who
        .split(',')
        .map(|w| w.trim_matches([' ', '`', '*']))
        .collect();
    let known = who.iter().all(|w| names.iter().any(|n| n == w));
    known.then(|| (who, what.trim()))
}

// The lines of a report's command that say which form of ours could not be read, so that an older one stands in and the text may lack parts.
pub fn older(text: &str) -> impl Iterator<Item = String> + '_ {
    let is = |l: &&str| l.starts_with(".settings/") && l.contains(" does not read (");
    text.lines().filter(is).map(str::to_owned)
}

// The line by which a report's command says that what it printed is the opening alone, where the review asked for no more.
#[must_use]
pub fn opening(text: &str) -> Option<String> {
    let line = text.lines().find(|l| l.starts_with("For a model"))?;
    Some(format!("this is its opening alone. {line}"))
}

// How the answer of a question begins that the report could not answer: it is not passed.
pub const UNTOLD: &str = "UNTOLD";

// Of `names`, each that a reader called `FINE`, `WRONG` or `UNTOLD`, with its words; a `FINE not told` is no `FINE`.
// PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply
#[must_use]
pub fn read(said: &str, names: &[String]) -> Value {
    let mut out = json!({});
    for (who, what) in said.lines().filter_map(|l| named(l, names)) {
        let missing = what.strip_prefix("FINE not told");
        let what = missing.map_or_else(
            || what.to_owned(),
            |m| format!("{UNTOLD} {}", m.trim_start_matches([':', ' '])),
        );
        let why = what.split_once(' ').map_or("", |(_, w)| w.trim());
        if ["FINE", "WRONG", UNTOLD].contains(&what.split(' ').next().unwrap_or_default())
            && !why.is_empty()
        {
            for w in who {
                out[w] = json!(what);
            }
        }
    }
    out
}

// The cause reader's lines on `names` that hold, in its order: `{of, kind, why}`, a `TASK` with its cause as `title` and its four parts.
#[must_use]
pub fn causes(said: &str, names: &[String]) -> Vec<Value> {
    let lines = said.lines().filter_map(|l| named(l, names));
    lines.filter_map(|(of, what)| cause(&of, what)).collect()
}

fn cause(of: &[&str], what: &str) -> Option<Value> {
    let (kind, why) = what.split_once(' ')?;
    let why = why.trim();
    if ["NOTHING", "NOTE", "ESTIMATE", "OUT", "STAYS", "PROPOSE"].contains(&kind) {
        return (!why.is_empty()).then(|| json!({"of": of, "kind": kind, "why": why}));
    }
    let mut parts = why.split(" | ").map(str::trim);
    let title = parts.next().filter(|t| !t.is_empty() && kind == "TASK")?;
    let mut out = json!({"of": of, "kind": kind, "title": title});
    for (word, part) in ["NOW", "SHOULD", "BY", "WHY"]
        .into_iter()
        .zip(parts.by_ref())
    {
        out[word.to_lowercase()] = json!(part.strip_prefix(word)?.trim());
    }
    out["why"].is_string().then_some(out)
}

// The rows of a reply of `cells` cells each, apart by ` | `, the first of them a step of `steps`.
#[must_use]
pub fn rows(said: &str, steps: &[String], cells: usize) -> Vec<Vec<String>> {
    let row = |l: &str| -> Vec<String> {
        let l = l.trim_start_matches(['-', ' ']);
        l.splitn(cells, " | ")
            .map(|c| c.trim().to_owned())
            .collect()
    };
    let mut all: Vec<Vec<String>> = said.lines().map(row).collect();
    for r in &mut all {
        r[0] = r[0].trim_matches('`').to_owned();
    }
    all.retain(|r| r.len() == cells && steps.contains(&r[0]) && r.iter().all(|c| !c.is_empty()));
    all
}

// Whether a sentence on what a step accomplishes holds a time: a number with a unit of time, or a unit by itself.
// PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind
#[must_use]
pub fn holds_time(sentence: &str) -> bool {
    let units = [
        "ms",
        "millisecond",
        "milliseconds",
        "second",
        "seconds",
        "sec",
        "minute",
        "minutes",
        "min",
        "hour",
        "hours",
    ];
    let short = ["s", "m", "h"];
    let mut after_number = false;
    for w in sentence.split(|c: char| !c.is_alphanumeric() && c != '.') {
        let w = w.trim_matches('.').to_lowercase();
        let unit = w.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        // `3 s` and `3s`, but not the s of `page's`
        let counted = after_number || unit.len() < w.len();
        if units.contains(&unit) || counted && short.contains(&unit) {
            return true;
        }
        after_number = !w.is_empty() && unit.is_empty();
    }
    false
}

// The sizes an estimate may have, the first cells of the table in the estimator's checklist whose second is a number of seconds.
#[must_use]
pub fn sizes(checklist: &str) -> Vec<String> {
    let rows = checklist.lines().filter_map(|l| {
        let mut cells = l.trim().strip_prefix('|')?.split('|').map(str::trim);
        let (size, top) = (cells.next()?, cells.next()?);
        let top = top.strip_suffix(" s")?.parse::<f64>().ok();
        top.map(|_| size.to_owned())
    });
    rows.collect()
}
