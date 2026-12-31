// WHAT A LOOK'S READER ANSWERED, taken from its last message by `make pace-answered`: a line for each figure past its limit,
// `<figure>: <answer>`, the answer opening with one of [`KINDS`]; and one for each closed speed task it names, `<its id>: <answer>`. The answers are a row of their own, which the next look's page quotes.
//
// A figure with no such line, or a look whose reader never ran or said nothing, is left for promotion's runner to file
// (`karo_lane_facts::watch_filing`), so that nothing found is lost. While its task is open a later one is a note in it. A figure past its limit is
// left so only where the look before had no answer to it either: the next look asks of it again where it is still past, and a reader cut off says
// nothing of the figure. A closed speed task and a step are asked of once, so each is filed at once.
//
// Of a figure of the session's own ([`standing`]) the answer is `CAUSE <title>: <what mends it>`, filed from here as its one task, first and on the
// GM's list. The task that an answer names for any other figure is put there too, once ([`raised`]): a note alone left it to nobody.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked

use std::fmt::Write as _;
use std::path::Path;

use karo_lane_facts::watch_filing::{of_look, Filing};
use serde_json::{json, Map, Value};

use super::{keep, mends, page_of, refusals, rows, standing, turns, walk, whole};

// The answers there are, and whether each names a task: a note in an open task, a new task put first, a task that takes the landing out, chance
// with its why, and a task that sets a wrong limit right.
const KINDS: [(&str, bool); 5] = [
    ("NOTE", true),
    ("TASK", true),
    ("OUT", true),
    ("CHANCE", false),
    ("LIMIT", true),
];

// How the answer to a figure of the session's own opens.
pub const CAUSE: &str = "CAUSE ";

// Whether `word` is a task's id: `S12`, or `F529.T02`.
#[must_use]
pub fn is_id(word: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let after = |s: &str, c: char| s.strip_prefix(c).is_some_and(digits);
    after(word, 'S')
        || word
            .split_once('.')
            .is_some_and(|(f, t)| after(f, 'F') && after(t, 'T'))
}

// The answer to `figure` in `said`, where it has one that holds.
fn answer(said: &str, figure: &str) -> Option<String> {
    let opens = format!("{figure}:");
    let line = said.lines().rev().find_map(|l| {
        l.trim_start_matches(['-', ' ', '`', '*'])
            .strip_prefix(&opens)
    })?;
    let line = line.trim();
    if standing::FIGURES.contains(&figure) {
        let (title, mends) = line.strip_prefix(CAUSE)?.split_once(':')?;
        let holds = !title.trim().is_empty() && !mends.trim().is_empty();
        return holds.then(|| line.to_owned());
    }
    let mut words = line.split(|c: char| c.is_whitespace() || c == ',');
    let kind = words.next()?;
    let (_, names) = KINDS.iter().find(|(k, _)| *k == kind)?;
    let holds = if *names {
        is_id(words.next()?.trim_end_matches([':', '-', '.']))
    } else {
        // a chance says why
        words.filter(|w| w.len() > 1).count() > 2
    };
    holds.then(|| line.to_owned())
}

// How an answer that was not given opens, in the row kept.
const NONE: &str = "no answer";

// Whether `figure`, with no answer to `look`, waits for the next look to ask again: it is one held to a limit, and the look before, in `all`, was
// not left without an answer to it.
fn asked_again(all: &[Value], look: &Value, figure: &str) -> bool {
    if !mends::said(look, figure).is_empty() || walk::said(look, figure).is_some() {
        return false;
    }
    let looks = all.iter().filter(|r| r["utc"].is_string());
    let before = looks.take_while(|r| r["utc"] != look["utc"]).last();
    let unanswered = |r: &Value| {
        let given = r["answers"][figure].as_str();
        given.is_some_and(|a| a.starts_with(NONE))
    };
    !before.is_some_and(|b| {
        let of = |r: &&Value| r["answered"] == b["utc"];
        all.iter().filter(of).any(unanswered)
    })
}

fn filing(look: &Value, figure: &str, page: &Path) -> Filing {
    let utc = look["utc"].as_str().unwrap_or_default();
    // a figure of the whole look is past its limit in no task
    let of = match look["past"][figure].as_u64() {
        Some(n) if n > 0 => format!(" in {n} tasks"),
        _ => String::new(),
    };
    let page = page.display();
    let unmended = mends::said(look, figure);
    if !unmended.is_empty() {
        return Filing {
            key: format!("pace-{figure}-{utc}"),
            mark: format!("the look at finished tasks, {figure} and what it was to lower"),
            title: format!("no look shows {figure} lower, though the task that was to lower it is closed"),
            note: format!("{unmended}, unanswered: {page}"),
            asks: "Read the page as `.claude/agents/pace-look.md` says and do what the closed task was to. It is done when the figure has fallen.".to_owned(),
            ..Filing::default()
        };
    }
    if let Some(stands) = walk::said(look, figure) {
        let of = look["walk"]["task"].as_str().unwrap_or_default();
        return Filing {
            key: format!("pace-{figure}-{utc}"),
            mark: format!("the look at finished tasks, the step {figure}"),
            title: format!("the step {figure} is past what it should take, or nothing says what that is"),
            note: format!("{figure} took {of} {stands}, unanswered: {page}"),
            asks: "Read the page as `.claude/agents/pace-look.md` says and mend the cause. It is done when a look after it no longer asks of the step.".to_owned(),
            ..Filing::default()
        };
    }
    Filing {
        key: format!("pace-{figure}-{utc}"),
        mark: standing::mark(figure),
        title: format!("{figure} is past its limit in the look at finished tasks"),
        note: format!("{figure} past its limit{of} at {utc}, unanswered: {page}"),
        asks: "Read the page as `.claude/agents/pace-look.md` says and mend the cause. It is done when a look after it no longer names the figure.".to_owned(),
        first: standing::FIGURES.contains(&figure),
        listed: standing::FIGURES.contains(&figure),
        ..Filing::default()
    }
}

// The task for the largest cause of `figure`, as `given` names it, or as the count does where one rule refused in vain.
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked
fn cause((all, look): (&[Value], &Value), figure: &str, given: &str) -> Filing {
    let utc = look["utc"].as_str().unwrap_or_default();
    let said = given.strip_prefix(CAUSE).unwrap_or_default();
    let mut title = said.split(':').next().unwrap_or_default().trim().to_owned();
    let value = whole(look, figure).unwrap_or_default();
    let mut note = format!("{figure} is {value:.1} at the look of {utc}, past its limit. ");
    if let Some(named) = refusals::named(look).filter(|_| figure != turns::NAME) {
        title = named;
        if look["refusals"]["vain"].is_array() {
            note += &format!("By the count {}. ", refusals::in_vain(&look["refusals"]));
        }
    }
    if let Some(id) = standing::last(all, figure) {
        note += &format!("{id} was the last task for the figure. ");
    }
    Filing {
        key: format!("pace-{figure}-{utc}"),
        mark: standing::mark(figure),
        title,
        note: note + said,
        asks: "Take that cause away; never hold back a true finding or raise the limit. The look after this is on develop says whether the figure is back within its limit (make pace-report).".to_owned(),
        first: true,
        listed: true,
        ..Filing::default()
    }
}

// The open task that `given` names for `figure`, one of the look's limits, to be put first and on the GM's list; none where an answer in `all`, or one of
// `now`, did so already, and none for a feature's task, whose feature decides its place.
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked
fn raised(
    (all, now): (&[Value], &[String]),
    (look, figure): (&Value, &str),
    given: &str,
) -> Option<Filing> {
    if !mends::said(look, figure).is_empty() || walk::said(look, figure).is_some() {
        return None;
    }
    let mut words = given.split([' ', ',', ':']);
    words
        .next()
        .filter(|k| ["NOTE", "TASK", "OUT"].contains(k))?;
    let id = words.next().filter(|w| w.starts_with('S') && is_id(w))?;
    let has = |r: &Value| {
        r["raised"]
            .as_array()
            .is_some_and(|l| l.contains(&json!(id)))
    };
    if all.iter().any(has) || now.iter().any(|i| i == id) {
        return None;
    }
    let utc = look["utc"].as_str().unwrap_or_default();
    Some(Filing {
        key: format!("pace-raised-{id}"),
        mark: of_look(figure),
        title: format!("{figure} is past its limit, and this task is to mend it"),
        note: format!("put first and on the GM's list by the look of {utc}, for {figure}"),
        first: true,
        into: id.to_owned(),
        listed: true,
        ..Filing::default()
    })
}

// The answers to the look `utc` in its reader's log `at`, kept, and what has none filed or left to the next look ([`asked_again`]); what was done.
//
// # Errors
// There is no such look, or a file could not be written.
pub fn take(common: &Path, utc: &str, at: &Path) -> Result<String, String> {
    let all = rows(common);
    let look = all.iter().find(|r| r["utc"] == utc);
    let look = look.ok_or_else(|| format!("no look of {utc} in karo-lane/pace.jsonl"))?;
    let said = std::fs::read_to_string(at).unwrap_or_default();
    let mut answers = Map::new();
    let mut out = String::new();
    let unwritten = |e: std::io::Error| format!("its filing could not be written: {e}");
    let mut ids: Vec<String> = Vec::new();
    for figure in look["past"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
    {
        let given = if let Some(given) = answer(&said, figure) {
            if standing::FIGURES.contains(&&**figure) {
                let own = cause((&all, look), figure, &given);
                own.keep(common).map_err(unwritten)?;
            } else if let Some(task) = raised((&all, &ids), (look, figure), &given) {
                task.keep(common).map_err(unwritten)?;
                ids.push(task.into);
            }
            given
        } else if asked_again(&all, look, figure) {
            format!("{NONE}, asked again at the next look that has it past its limit")
        } else {
            let left = filing(look, figure, &page_of(common, utc)).keep(common);
            left.map_err(unwritten)?;
            format!("{NONE}, left to be filed")
        };
        let _ = writeln!(out, "{figure}: {given}");
        answers.insert(figure.clone(), json!(given));
    }
    keep(
        common,
        &json!({"answered": utc, "answers": answers, "raised": ids}),
    )?;
    Ok(out)
}
