// `karo-gate measure task-origins [--age DAYS]`, `make task-origins`: what follows the tasks we finish. It answers whether bugs are filed
// faster than they are fixed, and how many new bugs, and tasks left half done, came of every ten tasks.
//
// EQUAL AGE. A task finished this morning has had no time to show a fault, so a week of them beside an older one looks better than it is. A
// finished task is judged once it is `--age` days old, and by the follow-ups filed up to that age alone; the younger ones are told as a number. An
// early look at [`EARLY`] days stands beside it. What is filed later still is told too, as the share that the age catches.
//
// WHERE A TASK COMES FROM is its field `origin`, and of a bug filed without it, what `make bug-origins` kept: a recent fault where a task that
// brought it was finished within [`read::RECENT`] days, and else one of long standing. That is another thing than the age a task is judged at.
// One that neither tells is counted as not told. A standard raised, a seam between parts and what fits no grouping are counted as themselves,
// apart from the faults a change brought in: no cause is read for them, so no follow-up figure holds them.
//
// THE PILE OF OPEN BUGS stands by day and by kind: filed against fixed says something of bugs alone, which nobody files to plan work. The daily
// review goes through this text (`docs/process/question-lists/review-bugs.md`).
// PROCESS: PROCESS_REVIEWED_DAILY.bugs_against_fixes
//
// Filed and finished of all tasks stand with the origins beside them and are no verdict: ten tasks an assessment was asked to file are work.
// PROCESS: NEW_TASKS_COUNTED_BY_KIND.kinds_apart

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::origin::Origin;
use karo_gate_core::record::args::{parse, Spec};

use super::reply;
use crate::Reply;

mod read;

use read::{End, From, Record, Task};

// PROCESS: NONE
const DAY: i64 = 86_400;
// The days after which a finished task is judged: of 32 bugs filed within two weeks of what brought them, 29 came in the first 7 days and 23 in
// the first 2 (2027-01-01).
// PROCESS: GUESS
const AGE: &str = "7";
// The days of the early look.
// PROCESS: GUESS
const EARLY: i64 = 2;
// How many weeks back the table by week goes, and how many rows a list has at most.
// PROCESS: GUESS
const WEEKS: i64 = 4;
// PROCESS: GUESS
const ROWS: usize = 10;

#[must_use]
pub fn cli(args: &[String], root: &Path, now: u64) -> Reply {
    let asked = parse(args, &[Spec::value("--age")]);
    let age = asked.and_then(|a| {
        let given = a.text("--age", AGE).to_owned();
        let days = given.parse::<i64>().ok().filter(|d| (3..=14).contains(d));
        days.ok_or_else(|| format!("AGE={given}: give whole days, 3 to 14"))
    });
    let now = i64::try_from(now).unwrap_or(i64::MAX);
    let read = age.and_then(|age| Ok((age, Record::read(root)?)));
    match read {
        Ok((age, record)) => reply(report(&record, (now, age)), String::new(), 0),
        Err(why) => reply(String::new(), format!("task-origins: {why}\n"), 2),
    }
}

// From the one time, left out, to the other.
type Span = (i64, i64);

fn within(at: Option<i64>, (lo, hi): Span) -> bool {
    at.is_some_and(|at| at > lo && at <= hi)
}

// The tasks of a span that were finished, and what came of those old enough to judge.
#[derive(Debug, Default, PartialEq, Eq)]
struct Came {
    judged: usize,
    young: usize,
    bugs: usize,
    halves: usize,
}

impl Came {
    fn all(&self) -> usize {
        self.bugs + self.halves
    }
}

// `n` for every ten of `of`, to one place.
fn per_ten(n: usize, of: usize) -> String {
    if of == 0 {
        return "-".to_owned();
    }
    let tenths = (n * 100 + of / 2) / of;
    format!("{}.{}", tenths / 10, tenths % 10)
}

// What came of `tasks`, judged at `now` once they are `age` days old; with no age, what came so far of every one.
fn came<'a>(
    record: &Record,
    tasks: impl Iterator<Item = &'a Task>,
    (now, age): (i64, Option<i64>),
) -> Came {
    let mut out = Came::default();
    for task in tasks {
        let Some(ended) = task.ended else { continue };
        let until = age.map_or(i64::MAX, |age| ended + age * DAY);
        if age.is_some() && until > now {
            out.young += 1;
            continue;
        }
        out.judged += 1;
        for (_, half) in record.followed(task, until) {
            if half {
                out.halves += 1;
            } else {
                out.bugs += 1;
            }
        }
    }
    out
}

// A row of the table: its name, and a figure for each span.
fn row(out: &mut String, name: &str, figures: impl Iterator<Item = String>) {
    let _ = write!(out, "  {name:<44}");
    for figure in figures {
        let _ = write!(out, "{figure:>10}");
    }
    out.push('\n');
}

fn report(record: &Record, at: (i64, i64)) -> String {
    let (now, age) = at;
    let spans: [Span; 4] = [
        (now - DAY, now),
        (now - 3 * DAY, now),
        (now - 7 * DAY, now),
        (now - 14 * DAY, now - 7 * DAY),
    ];
    let mut out = format!("task-origins: the task files of {}\n", record.rev);
    let _ = writeln!(
        out,
        "the causes of bugs are read up to {} (make bug-origins reads on from there)",
        record.read_to
    );
    let _ = writeln!(
        out,
        "left out: {} tasks whose filing is not known, the lists turned into files or a task moved; a repair of a batch is no task\n",
        record.tasks.iter().filter(|t| t.filed.is_none()).count()
    );
    if record.splits > 0 {
        let _ = writeln!(out, "no bug in any figure: {} tasks filed as bugs that only split a file past the line bar, which is asked at validation (line-bar-at)\n", record.splits);
    }
    row(
        &mut out,
        "",
        ["1 day", "3 days", "7 days", "7 before"]
            .map(str::to_owned)
            .into_iter(),
    );
    table(&mut out, record, &spans, at);
    days(&mut out, record, now);
    piles(&mut out, record, now);
    origins(&mut out, record, &spans);
    let _ = writeln!(out, "\nEqual age: a task is judged once finished for {EARLY} or {age} days, by what was filed up to then. The aim is 1 follow-up for every ten, and near 10 is trouble.");
    caught(&mut out, record, age);
    weeks(&mut out, record, at);
    let last = (now - 14 * DAY, now);
    let recent: Vec<&Task> = record.done().filter(|t| within(t.ended, last)).collect();
    let by_kind = |t: &Task| BTreeSet::from([t.kind.clone()]);
    parts(&mut out, record, &recent, ("kind", &by_kind));
    parts(
        &mut out,
        record,
        &recent,
        ("crate, a task of several counted in each", &|t| {
            record.crates_of(t)
        }),
    );
    several(&mut out, record, &recent);
    shares(&mut out, record, spans[2]);
    out
}

// Bugs, then what came of every ten tasks, in `spans`.
fn table(out: &mut String, record: &Record, spans: &[Span], at: (i64, i64)) {
    let count = |of: &dyn Fn(&Task, Span) -> bool| {
        let n = |s: &Span| record.tasks.iter().filter(|t| of(t, *s)).count();
        spans.iter().map(|s| n(s).to_string()).collect::<Vec<_>>()
    };
    let ended = |t: &Task, s: Span, end: End| t.end == end && within(t.ended, s);
    let rows = [
        ("bugs filed", count(&|t, s| t.bug && within(t.filed, s))),
        ("bugs fixed", count(&|t, s| t.bug && ended(t, s, End::Done))),
        (
            "bugs withdrawn or built in another task",
            count(&|t, s| t.bug && ended(t, s, End::Apart)),
        ),
        (
            "bugs open at the end",
            count(&|t, s| t.bug && t.open_at(s.1)),
        ),
    ];
    for (name, figures) in rows {
        row(out, name, figures.into_iter());
    }
    let bugs = |s: &Span| {
        let all = || record.tasks.iter().filter(|t| t.bug);
        let fixed = all().filter(|t| ended(t, *s, End::Done)).count();
        per_ten(all().filter(|t| within(t.filed, *s)).count(), fixed)
    };
    row(
        out,
        "bugs filed for every ten fixed",
        spans.iter().map(bugs),
    );
    for (of, bugs_alone) in [("bugs fixed", true), ("tasks finished, of any kind", false)] {
        for age in [EARLY, at.1] {
            let all: Vec<Came> = spans
                .iter()
                .map(|s| {
                    let tasks = record
                        .done()
                        .filter(|t| (t.bug || !bugs_alone) && within(t.ended, *s));
                    came(record, tasks, (at.0, Some(age)))
                })
                .collect();
            let _ = writeln!(out, "\n  what came of the {of}, at {age} days");
            row(out, "  judged", all.iter().map(|c| c.judged.to_string()));
            row(
                out,
                "  too young to judge",
                all.iter().map(|c| c.young.to_string()),
            );
            row(
                out,
                "  new bugs, for every ten judged",
                all.iter().map(|c| per_ten(c.bugs, c.judged)),
            );
            row(
                out,
                "  left half done, for every ten judged",
                all.iter().map(|c| per_ten(c.halves, c.judged)),
            );
        }
    }
}

// The bugs filed, fixed and left open on each of the last seven days, the newest first.
fn days(out: &mut String, record: &Record, now: i64) {
    let _ = writeln!(
        out,
        "\n  bugs by day, the 24 hours to     filed  fixed  open at its end"
    );
    for back in 0..7 {
        let hi = now - back * DAY;
        let day = super::bug_origins::day(u64::try_from(hi).unwrap_or(0));
        let n = |of: &dyn Fn(&Task) -> bool| {
            let bugs = record.tasks.iter().filter(|t| t.bug);
            bugs.filter(|t| of(t)).count()
        };
        let span = (hi - DAY, hi);
        let (filed, open) = (n(&|t| within(t.filed, span)), n(&|t| t.open_at(hi)));
        let fixed = n(&|t| t.end == End::Done && within(t.ended, span));
        let _ = writeln!(out, "  {day:<30}{filed:>8}{fixed:>7}{open:>16}");
    }
}

// By how much the pile of open bugs grew in the last seven days and the last three, since a week that fell may have turned, and which kind of work
// grew it over the seven, the most first.
fn piles(out: &mut String, record: &Record, now: i64) {
    let then = now - 7 * DAY;
    let mut by: BTreeMap<&str, [i64; 4]> = BTreeMap::new();
    for t in record.tasks.iter().filter(|t| t.bug) {
        let is = [
            within(t.filed, (then, now)),
            within(t.ended, (then, now)),
            t.open_at(then),
            t.open_at(now),
        ];
        let sums = by.entry(&t.kind).or_default();
        for (sum, one) in sums.iter_mut().zip(is) {
            *sum += i64::from(one);
        }
    }
    let all = |n: usize| by.values().map(|k| k[n]).sum::<i64>();
    let (was, is) = (all(2), all(3));
    let bugs = record.tasks.iter().filter(|t| t.bug);
    let late = bugs
        .map(|t| i64::from(t.open_at(now - 3 * DAY)))
        .sum::<i64>();
    let _ = writeln!(
        out,
        "\n  open bugs: {was} seven days ago, {late} three days ago, {is} now: {:+} and {:+}",
        is - was,
        is - late
    );
    out.push_str(
        "  by kind, those that grew most first    filed  closed  open then  open now  grew by\n",
    );
    let mut rows: Vec<_> = by
        .iter()
        .filter(|(_, k)| k.iter().any(|n| *n > 0))
        .collect();
    rows.sort_by_key(|(_, k)| (k[2] - k[3], -k[3]));
    for (kind, [filed, closed, was, is]) in rows.iter().take(ROWS) {
        let grew = is - was;
        let _ = writeln!(
            out,
            "  {kind:<34}{filed:>8}{closed:>8}{was:>11}{is:>10}{grew:>+9}"
        );
    }
    if rows.len() > ROWS {
        let left = &rows[ROWS..];
        let grew: i64 = left.iter().map(|(_, k)| k[3] - k[2]).sum();
        let _ = writeln!(out, "  and {} more kinds, {grew:+} together", left.len());
    }
}

// All tasks filed and finished, with where they came from beside them.
fn origins(out: &mut String, record: &Record, spans: &[Span]) {
    let words = From::ALL;
    out.push_str("\n  all tasks, for information: filed against finished is no verdict\n");
    let by = |of: &dyn Fn(&Task) -> Option<i64>, done: bool| {
        let here = |t: &&Task, s: Span| within(of(t), s) && (!done || t.end == End::Done);
        let all = spans
            .iter()
            .map(|s| record.tasks.iter().filter(|t| here(t, *s)).count());
        let each = words.map(|(from, word)| {
            let n = |s: &Span| {
                record
                    .tasks
                    .iter()
                    .filter(|t| here(t, *s) && record.from(t) == from)
                    .count()
            };
            (word, spans.iter().map(n).collect::<Vec<_>>())
        });
        (all.collect::<Vec<_>>(), each)
    };
    let (filed, finished) = (by(&|t| t.filed, false), by(&|t| t.ended, true));
    for (name, (all, each)) in [("filed", filed), ("finished", finished)] {
        row(out, name, all.iter().map(ToString::to_string));
        for (word, figures) in each {
            row(
                out,
                &format!("  {word}"),
                figures.iter().map(ToString::to_string),
            );
        }
    }
}

// How many of the follow-ups whose task is finished came within each age, so that what the ages leave out is seen.
fn caught(out: &mut String, record: &Record, age: i64) {
    let by = |days: i64| -> usize {
        let until = |t: &Task| t.ended.map(|e| e.saturating_add(days.saturating_mul(DAY)));
        record
            .done()
            .filter_map(|t| Some(record.followed(t, until(t)?).len()))
            .sum()
    };
    let _ = writeln!(out, "Of {} follow-ups whose task is known, {} were filed by {EARLY} days and {} by {age}; the rest came later and no figure above holds them.", by(i64::MAX), by(EARLY), by(age));
}

fn weeks(out: &mut String, record: &Record, (now, age): (i64, i64)) {
    let _ = writeln!(
        out,
        "\n  for every ten, by week of finishing  judged  at {EARLY} days  judged  at {age} days"
    );
    for back in 0..WEEKS {
        let hi = now - 7 * back * DAY;
        let of = |age: i64| {
            came(
                record,
                record
                    .done()
                    .filter(|t| within(t.ended, (hi - 7 * DAY, hi))),
                (now, Some(age)),
            )
        };
        let (early, late) = (of(EARLY), of(age));
        if early.judged > 0 {
            let day = super::bug_origins::day(u64::try_from(hi).unwrap_or(0));
            let _ = writeln!(
                out,
                "  the 7 days to {day:<21}{:>8}{:>11}{:>8}{:>11}",
                early.judged,
                per_ten(early.all(), early.judged),
                late.judged,
                per_ten(late.all(), late.judged)
            );
        }
    }
}

// The tasks of the last two weeks parted by `of`, with what came of them so far, those with the most follow-ups first.
fn parts(
    out: &mut String,
    record: &Record,
    judged: &[&Task],
    (name, of): (&str, &dyn Fn(&Task) -> BTreeSet<String>),
) {
    let mut by: BTreeMap<String, Vec<&Task>> = BTreeMap::new();
    for task in judged {
        for part in of(task) {
            by.entry(part).or_default().push(task);
        }
    }
    let mut rows: Vec<(String, Came)> = by
        .into_iter()
        .map(|(part, tasks)| (part, came(record, tasks.into_iter(), (0, None))))
        .collect();
    rows.sort_by_key(|(_, c)| (std::cmp::Reverse(c.all()), std::cmp::Reverse(c.judged)));
    let _ = writeln!(out, "\n  finished in the last 14 days, what came so far: tasks, new bugs, half done, for every ten, by {name}");
    for (part, c) in rows.iter().take(ROWS) {
        let _ = writeln!(
            out,
            "  {part:<30}{:>8}{:>10}{:>11}{:>15}",
            c.judged,
            c.bugs,
            c.halves,
            per_ten(c.all(), c.judged)
        );
    }
    if rows.len() > ROWS {
        let left = &rows[ROWS..];
        let of: usize = left.iter().map(|(_, c)| c.all()).sum();
        let _ = writeln!(out, "  and {} more with {of} follow-ups", left.len());
    }
}

// Of those tasks, the ones that brought more than one follow-up.
fn several(out: &mut String, record: &Record, judged: &[&Task]) {
    let mut rows: Vec<(&Task, Vec<&str>)> = Vec::new();
    for task in judged {
        let of = record.followed(task, i64::MAX);
        rows.push((task, of.into_iter().map(|(id, _)| id).collect()));
    }
    rows.retain(|(_, of)| of.len() > 1);
    rows.sort_by_key(|(_, of)| std::cmp::Reverse(of.len()));
    let _ = writeln!(
        out,
        "\n  finished tasks that brought several: {}",
        rows.len()
    );
    for (task, of) in rows.iter().take(ROWS) {
        let _ = writeln!(
            out,
            "  {}{}: {} - {} ({})",
            task.id,
            if task.bug { ", a bug's fix" } else { "" },
            of.len(),
            of.join(", "),
            task.title
        );
    }
}

// How far the origins can be believed, over the tasks filed in `span`. The share not told is of those filed since the field began, since none could say
// it before.
fn shares(out: &mut String, record: &Record, span: Span) {
    let began = record
        .tasks
        .iter()
        .filter(|t| t.asked)
        .filter_map(|t| t.filed)
        .min();
    let asked = |t: &&Task| within(t.filed, span) && began.is_some_and(|b| t.filed >= Some(b));
    let since: Vec<&Task> = record.tasks.iter().filter(asked).collect();
    let untold = since
        .iter()
        .filter(|t| record.from(t) == From::Untold)
        .count();
    let named: BTreeSet<&str> = since
        .iter()
        .filter(|t| !t.follows.is_empty())
        .map(|t| t.id.as_str())
        .collect();
    let share = (untold * 100).checked_div(since.len()).unwrap_or(0);
    let _ = writeln!(out, "\norigin not told: {share} in 100 of the {} tasks filed in the last 7 days, since the first that says it", since.len());
    let _ = writeln!(out, "follow-ups that name their task: {}", named.len());
    let wrong: Vec<&str> = since
        .iter()
        .filter(|t| record.said_old_and_is_not(t))
        .map(|t| t.id.as_str())
        .collect();
    let _ = writeln!(
        out,
        "filed as old and laid by blame to a recent task: {}{}",
        wrong.len(),
        wrong.iter().fold(String::new(), |s, id| s + " " + id)
    );
    other_words(out, record);
}

// What was said of the tasks that fit no grouping, the latest filed first, so that a missing one shows itself.
fn other_words(out: &mut String, record: &Record) {
    let mut other: Vec<(&Task, &str)> = record
        .tasks
        .iter()
        .filter_map(|t| match record.origin_of(t) {
            Some(Origin::Other(words)) => Some((t, words.as_str())),
            _ => None,
        })
        .collect();
    other.sort_by_key(|(t, _)| std::cmp::Reverse(t.filed));
    let _ = writeln!(
        out,
        "\nof no grouping here, in their words: {}",
        other.len()
    );
    for (task, words) in other.iter().take(ROWS) {
        let _ = writeln!(out, "  {}: {words}", task.id);
    }
}

#[cfg(test)]
mod tests;
