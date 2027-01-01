// WHAT IS PRINTED: a table for a person, the lines that the daily run reads (`TEXT=1`: `FLAG <json>`, `UNESTIMATED <step>`, `TOTAL <seconds of a day>`), one
// step's days with its figure (`STEP=`), and the flags that came and went (`DAYS=`).
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use std::fmt::Write as _;

use karo_lane_facts::machine_load::{Kind as Spends, LOW_W};
use serde_json::{json, Value};

use super::day::{self, count, fine, round, Row};
use super::flags::{last, of_one, Flag, Kind};
use super::settings::fits;
use super::{Place, Steps};

// The days over which a figure's change from day to day is told, and those a step's own page shows.
// PROCESS: GUESS
const SHOWN: usize = 14;
// How many times as long a low power cap may still have made the time of a step that computes once the speed is taken out of it: the processor takes
// 2.1 times as long, a median of 0.65 GHz at 17.5 W beside 1.38 at 25 under like load, and `machine_load` takes out the root of that, 1.45 (docs/process/
// DECISION_REMEASURED_AT_TRIGGER/measurements/2027-01-01, s3486-power-caps and s3520-speed-in-the-factor).
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
const LOW_TIMES: f64 = 1.45;
// As [`LOW_TIMES`] for a step of unknown kind, out of whose time no speed is taken: the whole 2.1.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
const LOW_TIMES_WHOLE: f64 = LOW_TIMES * LOW_TIMES;
// The landings that a slower step names.
// PROCESS: NONE - how much a page prints
const LANDED: usize = 3;

fn judged<'a>(steps: &'a Steps, rows: &'a [Row]) -> impl DoubleEndedIterator<Item = &'a Row> {
    rows.iter().filter(|r| r.judged >= steps.set.runs)
}

// Whether the step of `rows` still runs.
fn runs_on(steps: &Steps, rows: &[Row], days: i64) -> bool {
    let ran = rows.last().and_then(|r| day::named(&r.day));
    ran.is_some_and(|d| d > steps.day - days)
}

// Every flag of a step that still runs, those that lose most first and those too quick last.
fn standing(steps: &Steps) -> Vec<(&String, &Flag)> {
    let all = steps
        .told
        .iter()
        .filter(|(step, _)| runs_on(steps, &steps.rows[*step], steps.set.gone_days));
    let mut all: Vec<_> = all
        .flat_map(|(step, t)| t.flags.iter().map(move |f| (step, f)))
        .collect();
    all.sort_by(|a, b| b.1.loss.total_cmp(&a.1.loss));
    all
}

// The share of `rows`' judged runs that ran at a low power cap; none where no line of them says.
fn low_share(rows: &[&Row]) -> Option<f64> {
    let known = rows.iter().filter_map(|r| Some((r.low?, r.judged)));
    let (low, all) = known.fold((0, 0), |(a, b), (low, all)| (a + low, b + all));
    (all > 0).then(|| count(low) / count(all))
}

// What the step spent its time on, on the day its flags rest on last.
fn spends(steps: &Steps, step: &str) -> Spends {
    let rows = &steps.rows[step];
    let now = judged(steps, rows).next_back().or(rows.last());
    now.and_then(|r| r.kind).unwrap_or_default()
}

// The mark of the flag `f` where the power cap may be all that is behind it: that of a step that computes, or that it is not known whether this
// one does. A step that waits has none, a slow processor being no excuse for it.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
fn cap_mark(steps: &Steps, step: &str, f: &Flag) -> Option<&'static str> {
    let (mark, times) = match spends(steps, step) {
        Spends::Computes => ("low_cap", LOW_TIMES),
        Spends::Unknown => ("kind_unknown", LOW_TIMES_WHOLE),
        Spends::Waits => return None,
    };
    low_cap(steps, step, f, times).then_some(mark)
}

// Whether the flag `f` is one that a low power cap, which makes a time up to `times` as long, could raise: half or more of the runs it rests on ran at a low one, and what they are held
// against did not. A step slower than its own week, or a run slower than the day's usual one, is held against runs that may have had the same cap,
// and then the cap explains nothing. One past its estimate is marked only as far as the cap could have put it there. Too quick, none is.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged
fn low_cap(steps: &Steps, step: &str, f: &Flag, times: f64) -> bool {
    let rows = &steps.rows[step];
    let now = || judged(steps, rows).next_back();
    let most = |share: Option<f64>| share.is_some_and(|s| s >= 0.5);
    let other = |share: Option<f64>| share.is_some_and(|s| s < 0.5);
    match f.kind {
        Kind::Below => false,
        Kind::Tail => {
            let of = last(rows, steps.day, steps.set.tail.days);
            let low: usize = of.iter().filter_map(|r| r.low_slow).sum();
            let slow: usize = of.iter().map(|r| r.slow).sum();
            low > 0 && low * 2 >= slow && other(low_share(&of.iter().collect::<Vec<_>>()))
        }
        Kind::Slower => {
            let week = judged(steps, rows).filter(|r| {
                let day = day::named(&r.day).unwrap_or_default();
                (f.since - steps.set.slower.week..f.since).contains(&day)
            });
            let week: Vec<&Row> = week.collect();
            now().is_some_and(|r| most(low_share(&[r]))) && other(low_share(&week))
        }
        Kind::Above => now().is_some_and(|r| {
            let estimate = steps.estimates.get(step);
            let takes = of_one(r, estimate).unwrap_or_default() / times;
            let top = estimate.map_or(0.0, |e| steps.set.sizes[e.size].1);
            most(low_share(&[r])) && takes < steps.set.above.ended * top
        }),
    }
}

// One flag as the daily run takes it.
pub(super) fn told(steps: &Steps, place: &Place<'_>, tasks: &str, step: &str, f: &Flag) -> Value {
    let rows = &steps.rows[step];
    let estimate = steps.estimates.get(step);
    let now = judged(steps, rows).next_back().or(rows.last());
    let mut out = json!({"step": step, "flag": f.kind.word(), "since": day::name(f.since), "loss_s": round(f.loss)});
    if let Some(mark) = cap_mark(steps, step, f) {
        out[mark] = json!(true);
    }
    if let Some(now) = now {
        out["runs"] = json!(now.runs);
        out["figure"] = json!(now.median);
        out["longest"] = json!(now.longest);
        out["waited"] = json!(now.waited >= 0.5);
        out["load"] = json!(now.load);
        if let Some(one) = estimate
            .filter(|e| e.amount.as_ref().is_some_and(|a| now.per.contains_key(a)))
            .and_then(|e| of_one(now, Some(e)))
        {
            out["figure_for_one"] = json!(one);
        }
    }
    if let Some(e) = estimate {
        let per = if ["", "run"].contains(&e.per.as_str()) {
            String::new()
        } else {
            format!(", for {}", e.per)
        };
        out["should"] = json!(format!("{}{per}", steps.set.sizes[e.size].0));
    }
    if let Some(past) = f.past {
        out["past"] = json!(past);
        out["landed"] = landed(place, step, f.since);
    }
    if f.kind == Kind::Tail {
        let of = last(rows, steps.day, steps.set.tail.days);
        out["slow"] = json!(of.iter().map(|r| r.slow).sum::<usize>());
        out["slow_of"] = json!(of.iter().map(|r| r.runs).sum::<usize>());
        out["slowest"] = json!(of.iter().flat_map(|r| &r.slowest).collect::<Vec<_>>());
        out["common"] = json!(of.iter().flat_map(|r| &r.common).collect::<Vec<_>>());
        // the median of such a step says nothing of a mend
        out["by"] = json!(format!("make step-times STEP={step} OF=tail"));
    }
    if let Some(task) = holder(tasks, step) {
        out["task"] = json!(task);
    }
    out
}

// What landed on the day a step began to be slower: how much, and what of it names the step.
fn landed(place: &Place<'_>, step: &str, since: i64) -> Value {
    let branch = branch();
    let (from, to) = (
        format!("--since={}T00:00:00Z", day::name(since)),
        format!("--until={}T00:00:00Z", day::name(since + 1)),
    );
    let Ok(said) = (place.git)(&[
        "log",
        "--first-parent",
        "--format=%h %s",
        &from,
        &to,
        branch,
    ]) else {
        return json!(format!("not known: git log of {branch} failed"));
    };
    let words: Vec<&str> = step.split([':', '/']).filter(|w| w.len() > 3).collect();
    let names = said.lines().filter(|l| words.iter().any(|w| l.contains(w)));
    let names: Vec<&str> = names.take(LANDED).collect();
    json!({"in_all": said.lines().count(), "naming_it": names})
}

pub(super) fn branch() -> &'static str {
    karo_project::text("{branches.develop}")
}

// The lines of the open tasks that name a step's figure.
fn tasks(steps: &Steps, place: &Place<'_>) -> String {
    let words = [
        "grep",
        "-F",
        "-e",
        "step-times ",
        branch(),
        "--",
        &steps.set.open_tasks,
    ];
    (place.git)(&words).unwrap_or_default()
}

// The open task whose file names the figure of `step`, `step-times <step>` or `step-times STEP=<step>`.
fn holder(tasks: &str, step: &str) -> Option<String> {
    let names = |l: &str| {
        l.split("step-times ").skip(1).any(|rest| {
            let rest = rest.strip_prefix("STEP=").unwrap_or(rest);
            let after = rest
                .strip_prefix(step)
                .map(|r| r.trim_end_matches(['.', ',']).chars().next());
            after.is_some_and(|c| c.is_none_or(|c| !(c.is_alphanumeric() || ":-_/.".contains(c))))
        })
    };
    tasks.lines().find(|l| names(l)).and_then(|l| {
        let path = l.split(':').nth(1)?;
        path.rsplit('/')
            .next()?
            .strip_suffix(".md")
            .map(str::to_owned)
    })
}

// The guard that a step `hook:<guard>` or `hook:<guard>:<event>` is of, by the name its estimate goes by; none for a step of a whole event or of no hook.
fn guard_of(steps: &Steps, step: &str) -> Option<String> {
    let guard = step.strip_prefix("hook:")?.split(':').next()?;
    let whole = steps.set.hooks.whole.iter().any(|e| e == guard);
    (!whole).then(|| format!("hook:{guard}"))
}

// The steps that an estimate is asked for: first every guard that still runs and has none, whatever its time, since the watchdog holds one without
// to a flat figure; then those that hold most of the time of the last days or run often. Each with the most time first.
// PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind
fn unestimated(steps: &Steps) -> Vec<String> {
    let u = &steps.set.unestimated;
    let of = steps
        .rows
        .iter()
        .filter(|(_, rows)| runs_on(steps, rows, u.days));
    let mut of: Vec<(&String, f64, usize)> = of
        .map(|(step, rows)| {
            let rows = last(rows, steps.day, u.days);
            (
                step,
                rows.iter().map(|r| r.total).sum(),
                rows.iter().map(|r| r.runs).sum(),
            )
        })
        .collect();
    of.sort_by(|a, b| b.1.total_cmp(&a.1));
    let whole: f64 = of.iter().map(|(_, s, _)| s).sum();
    let (mut had, mut guards, mut out) = (0.0, Vec::new(), Vec::new());
    let days = usize::try_from(u.days).unwrap_or(1);
    for (step, secs, runs) in of {
        if let Some(guard) = guard_of(steps, step) {
            if !steps.estimates.contains_key(&guard) && !guards.contains(&guard) {
                guards.push(guard);
            }
        } else if (had < u.share * whole || runs >= u.runs_a_day * days)
            && !steps.estimates.contains_key(step)
        {
            out.push(step.clone());
        }
        had += secs;
    }
    guards.append(&mut out);
    guards
}

// The seconds that all steps took on the last day, each second once.
fn total(steps: &Steps) -> f64 {
    let day = day::name(steps.day);
    let of = steps
        .rows
        .iter()
        .filter(|(step, _)| !steps.set.in_another.iter().any(|f| fits(f, step)));
    of.filter_map(|(_, rows)| rows.last())
        .filter(|r| r.day == day)
        .map(|r| r.total)
        .sum()
}

// How many flags came, went and came again in a week; how many steps got slower and lose little; how many ran and could not be judged.
fn counts(steps: &Steps) -> [usize; 3] {
    let live = || {
        steps
            .told
            .iter()
            .filter(|(step, _)| runs_on(steps, &steps.rows[*step], steps.set.gone_days))
    };
    let of_late = |rows: &[Row]| {
        last(rows, steps.day, steps.set.gone_days)
            .iter()
            .any(|r| r.judged >= steps.set.runs)
    };
    let often = |rows: &[Row]| {
        last(rows, steps.day, steps.set.gone_days)
            .iter()
            .any(|r| r.runs >= steps.set.runs)
    };
    [
        live().map(|(_, t)| t.flipped(steps.day - 6)).sum(),
        live().filter(|(_, t)| t.little).count(),
        live()
            .filter(|(step, _)| often(&steps.rows[*step]) && !of_late(&steps.rows[*step]))
            .count(),
    ]
}

#[must_use]
pub fn text(steps: &Steps, place: &Place<'_>) -> String {
    let tasks = tasks(steps, place);
    let mut out = String::new();
    for (step, f) in standing(steps) {
        let _ = writeln!(out, "FLAG {}", told(steps, place, &tasks, step, f));
    }
    for step in unestimated(steps) {
        let _ = writeln!(out, "UNESTIMATED {step}");
    }
    let [flipped, little, unjudged] = counts(steps);
    let _ = write!(
        out,
        "TOTAL {:.0}\nFLIPPED {flipped}\nLITTLE {little}\nUNJUDGED {unjudged}\n",
        total(steps)
    );
    for l in &steps.left {
        let _ = writeln!(out, "LEFT {l}");
    }
    out
}

#[must_use]
pub fn table(steps: &Steps, place: &Place<'_>) -> String {
    let tasks = tasks(steps, place);
    let flags = standing(steps);
    let mut out = format!("Steps that stand out, by the days to {}: {} flags. Times are the machine's load taken out.\n\n", day::name(steps.day), flags.len());
    out += "| step | flag | since | usual s | should be | week before | runs | longest s | lost s a day | waited for | task |\n|---|---|---|---|---|---|---|---|---|---|---|\n";
    let plain = |v: &Value| match v {
        Value::Null => "-".to_owned(),
        Value::String(s) => s.clone(),
        v => v.to_string(),
    };
    let mut more = String::new();
    // a sum for each kind of time: one that somebody sat through is not another that nobody did
    let mut lost = [0.0, 0.0];
    for (step, f) in flags {
        let v = told(steps, place, &tasks, step, f);
        lost[usize::from(v["waited"] == true)] += f.loss;
        let cells = [
            "step", "flag", "since", "figure", "should", "past", "runs", "longest", "loss_s",
            "waited", "task",
        ];
        let cells: Vec<String> = cells.iter().map(|k| plain(&v[*k])).collect();
        let _ = writeln!(out, "| {} |", cells.join(" | "));
        if v["low_cap"] == true {
            let _ = writeln!(
                more,
                "- {step}: LOW POWER CAP - half or more of the runs behind this flag ran at {LOW_W} W or less, where the processor is half as fast or slower, and what they are held against did not: no task for it alone"
            );
        }
        if v["kind_unknown"] == true {
            let _ = writeln!(
                more,
                "- {step}: UNKNOWN KIND - half or more of the runs behind this flag ran at {LOW_W} W or less, and the step logs no processor time: if it computes, the cap alone may have slowed it"
            );
        }
        if f.kind == Kind::Tail {
            let _ = writeln!(
                more,
                "- {step}: {} of {} runs were slow; {}; in common: {}",
                v["slow"], v["slow_of"], v["slowest"], v["common"]
            );
        } else if f.past.is_some() {
            let _ = writeln!(
                more,
                "- {step}: landed on {}: {}",
                plain(&v["since"]),
                v["landed"]
            );
        }
    }
    if !more.is_empty() {
        out += &format!("\n{more}");
    }
    let [flipped, little, unjudged] = counts(steps);
    let _ = write!(
        out,
        "\nLost a day where somebody waited: {:.0} s, where nobody did: {:.0} s; one step may bear several flags, and one may hold another.\nAll steps took {:.0} s on the last day. FLIPPED {flipped} (flags that came, went and came again in 7 days). Slower but losing little: {little}. Not judged in {} days, by the load or too few runs: {unjudged}.\nWithout an estimate: {}.\n",
        lost[1], lost[0], total(steps), steps.set.gone_days, unestimated(steps).len(),
    );
    for l in &steps.left {
        let _ = writeln!(out, "Left out: {l}");
    }
    out
}

// The days that a slow tail's loss is taken over.
fn stretch(steps: &Steps) -> usize {
    usize::try_from(steps.set.tail.days).unwrap_or(1)
}

// The seconds a day that the slow runs of `rows` lost, at the end of each of the last days: the loss that their flag tells, over the same days, so that
// a task is judged by the figure it was filed with. A day's own loss would not do: slow runs are rare, and a day with none is no mend.
// None where the last days hold too few runs to show that the slow ones are gone, as the flag then stands too.
// PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks
fn lost(steps: &Steps, rows: &[Row]) -> Vec<f64> {
    let days = steps.set.tail.days;
    let at = |day: i64| {
        let until = rows.partition_point(|r| day::named(&r.day).is_some_and(|d| d <= day));
        last(&rows[..until], day, days)
    };
    let now = at(steps.day);
    if now.iter().all(|r| r.slow == 0)
        && now.iter().map(|r| r.judged).sum::<usize>() < steps.set.runs
    {
        return Vec::new();
    }
    let first = rows.first().and_then(|r| day::named(&r.day));
    let first = first.unwrap_or(steps.day);
    (first..=steps.day)
        .map(|day| round(at(day).iter().fold(0.0, |all, r| all + r.slow_s) / count(stretch(steps))))
        .collect()
}

// One step's last days and its figure, `NUMBER <s> VARIES <s>`: its usual time, or by `tail` the seconds a day that its slow runs took over it.
//
// # Errors
// No such step, or no day of it that could be judged.
pub fn one(steps: &Steps, step: &str, tail: bool) -> Result<String, String> {
    let Some(rows) = steps.rows.get(step) else {
        let near = steps
            .rows
            .keys()
            .filter(|k| k.contains(step))
            .take(8)
            .cloned()
            .collect::<Vec<_>>();
        return Err(format!(
            "step-times: no step `{step}`; near it: {}\n",
            near.join(", ")
        ));
    };
    let mut out = "| day | runs | judged | usual s | 90th s | longest s | slow runs | load |\n|---|---|---|---|---|---|---|---|\n".to_owned();
    let dash = |n: Option<f64>| n.map_or("-".to_owned(), |n| n.to_string());
    for r in &rows[rows.len().saturating_sub(SHOWN)..] {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            r.day,
            r.runs,
            r.judged,
            dash(r.median),
            dash(r.p90),
            r.longest,
            r.slow,
            dash(r.load)
        );
    }
    let figures: Vec<f64> = if tail {
        lost(steps, rows)
    } else {
        judged(steps, rows).filter_map(|r| r.median).collect()
    };
    // two stretches of a tail are compared only where they share no day
    let apart = if tail { stretch(steps) } else { 1 };
    let figures = &figures[figures.len().saturating_sub(SHOWN)..];
    let Some(now) = figures.last() else {
        return Err(format!("{out}step-times: no day of `{step}` could be judged: too few runs, or too heavy a load\n"));
    };
    let moved = figures.windows(apart + 1).map(|w| (w[apart] - w[0]).abs());
    // from 0: an empty `sum` is -0
    let moved = moved.fold(0.0, |all, by| all + by);
    let varies = fine(moved / count(figures.len().saturating_sub(apart)).max(1.0));
    let _ = writeln!(out, "NUMBER {now} VARIES {varies}");
    Ok(out)
}

// Each flag raised and ended in the last `days` days.
#[must_use]
pub fn moves(steps: &Steps, days: i64) -> String {
    let all = steps
        .told
        .iter()
        .flat_map(|(step, t)| t.moves.iter().map(move |m| (m, step)));
    let mut all: Vec<_> = all
        .filter(|((day, ..), _)| *day > steps.day - days)
        .collect();
    all.sort_by_key(|((day, ..), _)| *day);
    let mut out = String::new();
    for ((day, kind, up), step) in all {
        let _ = writeln!(
            out,
            "{} {} {} {step}",
            day::name(*day),
            if *up { "raised" } else { "ended" },
            kind.word()
        );
    }
    let _ = writeln!(
        out,
        "FLIPPED {}",
        steps
            .told
            .values()
            .map(|t| t.flipped(steps.day - days + 1))
            .sum::<usize>()
    );
    out
}
