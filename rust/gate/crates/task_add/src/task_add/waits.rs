// PROCESS: `POOL_TREES_KEPT_BUSY.unread_wait_refused`
// A WAIT CLAUSE IS ONE THE TOOLS READ. A title whose `(waits: ...)` clause `karo_records::features::waits` cannot read is refused
// with the forms, nothing written: filed, it would be read as no wait by the queue and the policy, and nobody would be told.

use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::task_words;
use karo_records::features::waits::{landing, time, unread, until, FORMS};
use karo_text::py_text::strip;

use crate::tick::Env;
use crate::{reply, Reply};

// The words of a title that say its task waits for a day.
static SAYS: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r"(?i)\b(waits? till|not before)\b").unwrap());
// A day as a title writes it.
static DAY: LazyLock<Regex> =
    LazyLock::new(|| karo_text::regex::build(r"\b\d{4}-\d{2}-\d{2}").unwrap());

// A TASK THAT WAITS FOR A DAY IS HELD FROM ITS FILING: `NOT_BEFORE=<UTC time>` (`TASK_NOT_BEFORE`) is written at the title's end as the
// `(waits: <time>)` clause the queue reads. S2931 said its day in its words alone, and was handed to a builder that could only stop.
// So a filing by hand (`need`) whose words speak of such a wait, or name a day still to come, is asked for it; `NOT_BEFORE=no` says that it
// waits for none. A title that gives a time in a clause of its own has answered.
//
// `title` with its clause, or the refusal that asks for it, or of a value that is no such time.
// PROCESS: `POOL_TREES_KEPT_BUSY.day_held_at_filing`
pub(super) fn dated(title: &str, env: Env, need: bool) -> Result<String, Reply> {
    let no = |why: String| {
        let form = "NOT_BEFORE=<UTC time, as 2027-01-01T05:00Z>, or NOT_BEFORE=no where it waits for no day (a performance task: no, then make pool-hold TASKS= UNTIL= REASON=)";
        let why = format!("task-add: refused, nothing written - {why}: give {form}\n");
        Err(reply(String::new(), why, 2))
    };
    let given = env("TASK_NOT_BEFORE").unwrap_or_default();
    let given = strip(&given);
    if given == "no" {
        return Ok(title.to_owned());
    }
    if !given.is_empty() {
        if time(given).is_none() {
            return no(format!("NOT_BEFORE={given} is no UTC time"));
        }
        if until(title).is_some() || landing(title).is_some() {
            return no("NOT_BEFORE= given beside the title's own (waits: ...) clause, of which one alone is read".to_owned());
        }
        let (title, description) = task_words::parted(title);
        let title = format!("{title} (waits: {given})");
        return Ok(task_words::joined(&title, description));
    }
    let now = karo_os::iso::now();
    let coming = |day: &str| karo_os::iso::parse(&format!("{day}T00:00Z")).is_some_and(|t| t > now);
    let day = DAY
        .find_iter(title)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .find(|d| coming(d));
    let says = SAYS.find(title).ok().flatten().map(|m| m.as_str());
    match says.or(day).filter(|_| need && until(title).is_none()) {
        Some(words) => no(format!(
            "its title says `{words}`, and no builder is kept from it till then"
        )),
        None => Ok(title.to_owned()),
    }
}

// A `(waits: <UTC time>)` clause is refused besides where its time has come, or where the task is performance work by
// `PERF=1` (`performance`), its line bare as yet of the `[perf]` tag that makes the clause unread (451 T102's D7e).
//
// `title` as given, or the refusal of its unread clause.
pub(super) fn read(title: String, performance: bool) -> Result<String, Reply> {
    let no = |why: String| {
        Err(reply(
            String::new(),
            format!("task-add: refused, nothing written - {why}: give {FORMS}\n"),
            2,
        ))
    };
    if let Some(clause) = unread(&title) {
        return no(format!(
            "no tool reads `{clause}`, so the task would wait on nothing"
        ));
    }
    let Some(at) = until(&title) else {
        return Ok(title);
    };
    if performance {
        return no("a PERF=1 task's line waits on no time (451 T102)".to_owned());
    }
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    if at as f64 <= karo_os::iso::now() {
        let at = karo_os::iso::utc(at);
        return no(format!(
            "its wait until {at} is past, so the task would wait on nothing"
        ));
    }
    Ok(title)
}

// `title` without the wait it has a tool read, and that clause, "" for none: a clause holds a colon, which no title may, so it stands at the
// description's end, where a line is read for it as well.
// PROCESS: TASK_IS_ITS_OWN_FILE.form_refused
pub(super) fn apart(title: &str) -> (String, &str) {
    let read = until(title).is_some() || landing(title).is_some();
    let from = title.find("(waits: ").filter(|_| read);
    let whole = from.and_then(|from| Some((from, from + title[from..].find(')')? + 1)));
    let Some((from, to)) = whole else {
        return (title.to_owned(), "");
    };
    let left = format!("{} {}", title[..from].trim_end(), title[to..].trim_start());
    (left.trim().to_owned(), &title[from..to])
}
