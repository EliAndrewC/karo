// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit
// A TASK'S EXPECTED BENEFIT: a field on the task's line, [`FORM`], in time, in tokens as a percent of a week's spend, or in both. The
// number that orders the queue takes it in proportion ([`super::place`]); a class line of the record orders `[perf]` work by its minutes,
// the larger first and an unestimated task after every estimated one. `make task-add` asks a performance task for it (`BENEFIT=`, the
// task crate's `task_add`), and writes it after the line's leading tags ([`tagged`]).
//
// Without it every performance task ranks level, and the features' names and the boxes' order decide among them: a cut of under a
// minute a day can then be handed out before a fix for lane stalls that cost half an hour each.

// The field's opening, as written on a task's line.
pub const OPEN: &str = "[benefit: ";
// The field's form, as a refusal names it.
pub const FORM: &str = "[benefit: <n> min/day, <source>] or [benefit: <n> turns/day, <source>] or, of tokens, [benefit: <n> %/week, <source>], 1 for one percent of a week's spend; both as <n> min/day + <n> %/week - <n> a number, <source> the record of a measured figure (a measurements/ path, a task) or GUESS";
// The value an unknown benefit is written with (`BENEFIT_OK=`'s filing): the field present, read as unestimated.
pub const UNKNOWN: &str = "unknown, GUESS";
// Minutes of the session's wall clock one turn costs, to rank `turns/day` beside `min/day`. A GUESS, a knob: a turn of the
// coordinating session is a notice read and a few calls. Changing it reorders only work estimated in turns against work estimated
// in minutes.
pub const MINUTES_PER_TURN: f64 = 1.0;

// THE LINE A PERFORMANCE TASK MUST CLEAR TO RANK ABOVE A BUGFIX, in minutes a day: a `[perf]` task whose estimate is under it
// ranks after the bugfix class, before work of no class; at or over it, and unestimated, it stays in its class. A GUESS, a knob
// (`docs/process/audits/perf-over-bugfix-line.md`), set well above the cuts of under a minute a day it is meant to hold back and
// well under the 30 to 60 minutes a stalled landing costs.
pub const PERF_OVER_BUGFIX_MIN: f64 = 5.0;

// Is `benefit` (a [`Benefit::milli`] value) under [`PERF_OVER_BUGFIX_MIN`]?
#[must_use]
pub fn under_line(milli: u64) -> bool {
    // the line is a small whole number of minutes, well inside u64's thousandths
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive constant of a few minutes"
    )]
    let line = (PERF_OVER_BUGFIX_MIN * 1000.0).round() as u64;
    milli < line
}

// An estimate as read.
#[derive(Debug, Clone, PartialEq)]
pub struct Benefit {
    // The time as written and whether it is `turns/day`, else `min/day`; none where it says tokens alone, which is no time of 0.
    pub time: Option<(f64, bool)>,
    // Percent of a week's spend, never a share of 1; none where it says time alone.
    pub week: Option<f64>,
    // The record it comes from, or `GUESS`.
    pub source: String,
}

impl Benefit {
    // Minutes a day, turns at [`MINUTES_PER_TURN`]; none where no time is said.
    #[must_use]
    pub fn said_minutes(&self) -> Option<f64> {
        let (n, turns) = self.time?;
        Some(if turns { n * MINUTES_PER_TURN } else { n })
    }

    // [`Benefit::said_minutes`], 0 where none are said.
    #[must_use]
    pub fn minutes(&self) -> f64 {
        self.said_minutes().unwrap_or(0.0)
    }

    // Its rank's value: thousandths of a minute a day, so work compares as whole numbers.
    #[must_use]
    pub fn milli(&self) -> u64 {
        // a negative or non-finite estimate is refused by `value`, so the cast never truncates a sign
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0..=1e15 just above, well inside u64"
        )]
        let milli = (self.minutes() * 1000.0).round().clamp(0.0, 1e15) as u64;
        milli
    }

    // As a reader is told it: `45 min/day`, `0.5 %/week`, `45 min/day + 0.5 %/week`.
    #[must_use]
    pub fn said(&self) -> String {
        let time = self
            .time
            .map(|(n, turns)| format!("{n} {}/day", if turns { "turns" } else { "min" }));
        let week = self.week.map(|n| format!("{n} %/week"));
        time.into_iter().chain(week).collect::<Vec<_>>().join(" + ")
    }
}

// The field's inside, `<n> min/day, <source>`, `<n> turns/day, <source>`, `<n> %/week, <source>` or a time and a percent joined by `+`, as an estimate; `unknown, ...` is none, and so is
// any other text, with why.
//
// # Errors
// What is wrong with it, naming [`FORM`].
pub fn value(inside: &str) -> Result<Benefit, String> {
    let bad = |why: &str| Err(format!("`{inside}`: {why}; the form is {FORM}"));
    let Some((figure, source)) = inside.split_once(',') else {
        return bad("no `, <source>` after the figure");
    };
    let source = source.trim();
    if source.is_empty() {
        return bad("its source is empty");
    }
    let (mut time, mut week) = (None, None);
    for one in figure.split('+') {
        let Some((n, unit)) = one.trim().split_once(' ') else {
            return bad("no unit after the number");
        };
        let Some(n) = n.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0) else {
            return bad("its figure is no number of 0 or more");
        };
        let twice = match unit.trim() {
            "min/day" => time.replace((n, false)).is_some(),
            "turns/day" => time.replace((n, true)).is_some(),
            "%/week" if n > 100.0 => return bad("no work saves more than 100 percent of a week"),
            "%/week" => week.replace(n).is_some(),
            _ => return bad("its unit is neither min/day nor turns/day nor %/week"),
        };
        if twice {
            return bad("it gives one unit twice");
        }
    }
    Ok(Benefit {
        time,
        week,
        source: source.to_owned(),
    })
}

// The estimate a task's line carries: its first [`OPEN`] field, read by [`value`]; none where it has none or the field is
// `unknown` or malformed (a title that only quotes the form is unestimated, never ranked by it).
#[must_use]
pub fn of(title: &str) -> Option<Benefit> {
    let (_, rest) = title.split_once(OPEN)?;
    let (inside, _) = rest.split_once(']')?;
    value(inside).ok()
}

// `title` with the field `[benefit: <inside>]` written after its leading bracketed tags (`[perf] [bugfix] ...`); a title that
// carries a field already is returned as it is.
#[must_use]
pub fn tagged(title: &str, inside: &str) -> String {
    if title.contains(OPEN) {
        return title.to_owned();
    }
    let mut at = 0;
    let mut rest = title;
    while let Some(after) = rest
        .strip_prefix('[')
        .and_then(|r| r.split_once(']'))
        .map(|(_, a)| a)
    {
        if !(after.is_empty() || after.starts_with(' ')) {
            break;
        }
        let next = after.trim_start_matches(' ');
        at += rest.len() - next.len();
        rest = next;
    }
    let (head, tail) = title.split_at(at);
    let head = head.trim_end();
    let field = format!("{OPEN}{inside}]");
    match (head.is_empty(), tail.is_empty()) {
        (true, _) => format!("{field} {tail}").trim_end().to_owned(),
        (false, true) => format!("{head} {field}"),
        (false, false) => format!("{head} {field} {tail}"),
    }
}
