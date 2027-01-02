// THE REPORT AS THE SCREEN GETS IT (S3043, S3083), in the form that the GM asked for on 2026-12-30: "that bulleted list format where things are
// broken down chronologically". A told task is its heading, then a bullet a step in the order that they happened: a time, the model's
// turns it took (S3101: what a run of short steps cost) and one plain purpose of some dozen words ([`super::parts`]). What a step was made of
// stands under it, one thing a line, where it is worth knowing; what ran beside it stands with it in a group, a level deeper (S3105). What the
// task took stands in a list of its own before them, a figure a bullet, and what could have gone together in one after them (S3123).
//
// NO STEP IS LEFT OUT OR LAID INTO ITS NEIGHBOR, however short, and there is no bound on their number: the GM, 2026-12-30: "I actually do want to
// see steps under 10 seconds!" and of the joined ones "It puts too much on each individual bullet point". Two in a row are one bullet only
// where the second goes on with the first ([`super::parts::Part::add`]).
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{json, Value};

use super::super::super::super::events::fixed;
use super::super::super::read::Call;
use super::calls::{self, each_made, short, Kind, Scripts};
use super::covers;
use super::names::Helps;
use super::parts::{Part, Teller};
use super::script::{self, brief as titled};
use super::story::{is_gap, turns, Answers, Rows};
use super::told::alone;
use super::why::{both, cut, glance, why};
use super::words::{held, is, pair, put, said, Files};
use super::{began, by_turn, headed, Builder, Whole};

// The least that a line under a bullet takes, in seconds and as a share of the bullet, and the most lines under one.
// PROCESS: GUESS (the form the GM read on 2026-12-30: 6 s of a check of 1m 55s has a line)
const PART_S: f64 = 5.0;
// PROCESS: GUESS (the same form)
const PART: f64 = 0.05;
// PROCESS: GUESS (the same form)
const PARTS: usize = 3;
// The letters of one name, and of a task's title beside it.
// PROCESS: GUESS (one line each)
pub const NAME: usize = 60;
// PROCESS: GUESS (the same)
const TITLE: usize = 90;

// Seconds as the short report says them.
pub fn brief(secs: f64) -> String {
    let whole = fixed(secs, 0).parse::<u64>().unwrap_or(0);
    match (whole / 3600, whole % 3600 / 60, whole % 60) {
        (0, 0, s) => format!("{s}s"),
        (0, m, 0) => format!("{m}m"),
        (0, m, s) => format!("{m}m {s}s"),
        (h, m, _) => format!("{h}h {m}m"),
    }
}

// The same, a time too short for a figure said to be so.
fn least(secs: f64) -> String {
    if secs < 1.0 {
        "under 1s".to_owned()
    } else {
        brief(secs)
    }
}

// A look at what a project command does, in the words that `make help` has.
pub fn looked_up() -> &'static str {
    said("makes", "help")
}

// What the make target `target` is asked for, where the words have it.
pub fn known(target: &str) -> Option<&'static str> {
    pair("makes", target).map(|a| a.0)
}

// What the make target `target` is asked for; one that the words lack, by its own help line.
pub fn asked(target: &str, helps: &Helps) -> String {
    // which report it was tells a reader more than that it was one
    if let Some(what) = known(target).filter(|k| *k == said("makes", "ttt")) {
        return put(
            "commands",
            "one-report",
            &[("what", &what), ("make", &target)],
        );
    }
    known(target).map_or_else(
        || {
            let Some(help) = helps.get(target) else {
                return put("commands", "unknown-make", &[("make", &target)]);
            };
            let help = short(help, NAME);
            put(
                "commands",
                "unknown-make-help",
                &[("make", &target), ("help", &help)],
            )
        },
        str::to_owned,
    )
}

// What `call` was for.
pub fn called(call: &Call, words: (&Scripts, &Helps)) -> String {
    called_as(call, words.1, || why(call, words))
}

// The same where the caller has what it was for.
pub fn called_as(call: &Call, helps: &Helps, was_for: impl FnOnce() -> String) -> String {
    let mut each = each_made(&call.command, |t| asked(t, helps));
    each.sort();
    each.dedup();
    if each.len() > 1 {
        each.retain(|e| e != looked_up());
    }
    if let Some(said) = both(each) {
        return said;
    }
    if calls::by_program(call) {
        return was_for();
    }
    plain(&calls::told(call))
}

// A row of the full telling in words that hold no command, where a stretch has none of its own for it ([`Stretch::plain`]).
pub fn plain(row: &str) -> String {
    let thinks = [
        "looking", "wait", "check", "own", "hand-in", "commit", "onto",
    ];
    let edits = held("model", "files", "files", row) == Some(said("model", "the-edits"));
    let said = match () {
        () if is("commands", "by-hand", row) => said("purposes", "tool"),
        () if thinks.iter().any(|k| is("model", k, row)) => said("screen", "thinking"),
        () if edits || is("commands", "saving", row) => said("screen", "edits"),
        () => row,
    };
    said.to_owned()
}

// What a line under a step calls the row `row`; none where it tells a reader no more than the step's own words do.
fn under(row: &str) -> Option<String> {
    if let Some(agent) = held("commands", "agent", "agent", row) {
        return Some(match agent {
            "plan-review" => Kind::Review.title().to_owned(),
            _ => put("screen", "agent", &[("agent", &agent)]),
        });
    }
    match () {
        () if is("commands", "read", row) => return Some(said("screen", "reading").to_owned()),
        () if is("model", "looking", row) => return Some(said("screen", "looking").to_owned()),
        // without when it began, so that the gaps of one step are one line
        () if is_gap(row) => return Some(said("commands", "unknown").to_owned()),
        // a step of its own, whose title says it whole
        () if script::tells(row) => return None,
        () => {}
    }
    // what stands in brackets says more than a line here has room for
    let what = plain(row.split(" (").next().unwrap_or(row));
    let none = ["thinking", "edits"].iter().any(|k| is("screen", k, &what));
    (!none).then(|| glance(&what).unwrap_or_else(|| cut(&what, NAME)))
}

// The lines under the step `p`, told as `took`: what it was made of, the longest first, then it and what ran beside it as a group.
pub fn parts(p: &Part, took: &str) -> Vec<String> {
    let title = p.words();
    let least = f64::max(PART_S, PART * p.secs);
    // that its tests ran a check's own title says, and how long it compiled no title does
    let told = |said: &str| match p.kind {
        Kind::Check => said == self::said("steps", "test"),
        _ => title.contains(said.trim_start_matches("the ")),
    };
    let of = |rows: &Rows| {
        let mut each: BTreeMap<String, f64> = BTreeMap::new();
        for (row, secs) in rows {
            if let Some(said) = under(row).filter(|s| !told(s)) {
                *each.entry(said).or_default() += secs;
            }
        }
        let mut each: Vec<(String, f64)> = each.into_iter().filter(|e| e.1 >= least).collect();
        each.sort_by(|a, b| b.1.total_cmp(&a.1));
        each.truncate(PARTS);
        each
    };
    let mut own = of(&p.rows);
    // of writing, only the reading for it: the rest is its title
    if ![Kind::Check, Kind::HandIn, Kind::Onto, Kind::Own].contains(&p.kind) {
        own.retain(|e| ["reading", "looking"].iter().any(|k| is("screen", k, &e.0)));
    }
    let own = own
        .into_iter()
        .map(|(said, secs)| format!("- {}: {said}", brief(secs)));
    let mut out: Vec<String> = own.collect();
    let beside = of(&p.beside);
    if !beside.is_empty() {
        out.push(format!("- {took}{}", said("commands", "side")));
        out.push(format!("  - {took}: {title}"));
        let beside = beside.into_iter();
        out.extend(beside.map(|(said, secs)| format!("  - {}: {said}", brief(secs))));
    }
    out
}

// The steps of each builder of the task `w`, in the order that they happened.
fn steps(w: &Whole, answers: &Answers) -> Vec<Vec<Part>> {
    let mut teller = Teller::of(w, answers);
    let each = w.builders.iter().enumerate().map(|(n, b)| {
        teller.next(n + 1 < w.builders.len());
        let mut out = Vec::new();
        for step in b.told.iter().flat_map(|s| teller.steps(s)) {
            Part::add(&mut out, step);
        }
        out
    });
    each.collect()
}

// The line between two builders, the later one the `n`th from 0, `gap` seconds after the one before, which had `filled` its context.
pub fn handover(n: usize, gap: f64, filled: bool, files: &mut Files) -> String {
    let gap = json!({"n": n + 1, "after": brief(gap), "full": filled});
    format!("\n{}\n", files.report("handover", json!({"gap": gap})))
}

// Whether `builder` ended with its context full.
pub fn filled(builder: &Builder, answers: &Answers) -> bool {
    let mut calls = builder.agent.calls.iter();
    calls.any(|c| {
        let answer = answers.get(&c.id);
        answer.is_some_and(|a| a.0.contains("this builder's context is"))
    })
}

// The steps as lines.
fn lines(w: &Whole, answers: &Answers, files: &mut Files) -> String {
    let (mut out, mut at) = (String::new(), 0.0);
    for (n, all) in steps(w, answers).iter().enumerate() {
        if let Some(last) = n.checked_sub(1).map(|l| &w.builders[l]) {
            let filled = filled(last, answers);
            let gap = f64::max(w.builders[n].span.0 - last.span.1, 0.0);
            out.push_str(&handover(n, gap, filled, files));
        }
        for step in by_turn(all.iter().collect(), |p| p.kind.turns(p.turns)) {
            // each ends at a whole second of the task's clock, so that what is shown adds up
            let mut clocked = |secs: f64| {
                let from = f64::round(at);
                at += secs;
                let took = f64::round(at) - from;
                (took, least(took))
            };
            let each: Vec<(f64, String)> = step.iter().map(|p| clocked(p.secs)).collect();
            let turns = began(step.iter().map(|p| (p.kind.turns(p.turns), p.made)));
            if let ([p], [(_, took)]) = (&step[..], &each[..]) {
                let _ = writeln!(out, "- **{took}, {turns}: {}**", p.words());
                for line in parts(p, took) {
                    let _ = writeln!(out, "  {line}");
                }
                continue;
            }
            let took = brief(each.iter().map(|e| e.0).sum());
            let mut words: Vec<String> = step.iter().map(|p| p.words()).collect();
            words = words.iter().map(|w| titled(w)).collect();
            words.dedup();
            let _ = writeln!(
                out,
                "- **{took}, {turns}: {}**",
                words.join(said("joins", "then"))
            );
            for (p, (_, took)) in step.iter().zip(&each) {
                let _ = writeln!(out, "  - {took}: {}", p.words());
                for line in parts(p, took) {
                    let _ = writeln!(out, "    {line}");
                }
            }
        }
    }
    out
}

// The task `w` by its number, and the first words of its title.
pub fn numbered(w: &Whole) -> (String, String) {
    let title = w.titles.first().map_or("", String::as_str);
    let words = [": ", ". ", "; ", ", ", " (", " - "];
    let end = words.iter().filter_map(|e| title.find(e)).min();
    let what = cut(&title[..end.unwrap_or(title.len())], TITLE);
    (short(&w.name, NAME), what)
}

// The task `w`, the `rank` one, no rank where every task is told: its heading, what it took, `totals`, and its bullets.
pub fn task(
    (rank, w): (&str, &Whole),
    totals: &Value,
    answers: &Answers,
    files: &mut Files,
) -> String {
    let mut task = headed(rank, w, &brief(w.secs()));
    task["totals"] = totals.clone();
    let found = !w.builders.is_empty();
    let out = format!(
        "\n{}",
        files.report("task", json!({"task": task, "found": found}))
    );
    if !found {
        return out;
    }
    out + "\n" + &lines(w, answers, files) + &together(w, answers, files)
}

// The answers to question 13 of `speed-ups.md` for the task `w`, all its builders' in one: each turn and each small step that could have gone
// with another, by name. These lists are what gets pasted to the GM, so an answer that stood on the page alone was not in the report he
// read (S3123). What the others waited for is long, and is the page's.
// PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered
fn together(w: &Whole, answers: &Answers, files: &mut Files) -> String {
    let each = w.builders.iter();
    let turns: Vec<_> = each
        .flat_map(|b| turns(&b.agent, answers, &b.scripts))
        .collect();
    let mut free: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, what, _) in turns.iter().filter(|t| t.2.is_none()) {
        *free.entry(what).or_default() += 1;
    }
    let (steps, bound) = alone(&w.builders);
    let free = free.iter().map(|(what, n)| json!({"n": n, "what": what}));
    let own = steps.iter();
    let own = own.map(|(step, (took, _))| json!({"took": least(*took), "step": step}));
    let data = json!({"turns": {"all": turns.len(), "free": free.collect::<Value>()},
        "steps": {"all": steps.len() + bound.len(), "free": own.collect::<Value>()},
        "covers": w.covers, "owed": covers::OWED});
    format!("\n{}", files.report("together", data))
}

// The longest step of the tasks `told`, as fields.
pub fn longest(told: &[&Whole], answers: &Answers) -> Value {
    let each = told.iter().flat_map(|w| {
        let steps = steps(w, answers).into_iter().flatten();
        steps.map(|p| (p.secs, p.words(), &w.name))
    });
    let longest = each.max_by(|a, b| a.0.total_cmp(&b.0));
    longest.map_or(
        Value::Null,
        |(secs, title, task)| json!({"took": brief(secs), "task": task, "step": title}),
    )
}

#[cfg(test)]
mod tests {
    // Catches a time under a second said as no time at all.
    // Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
    #[test]
    fn a_time_too_short_for_a_figure_is_said_to_be_so() {
        assert_eq!(super::least(0.2), "under 1s");
        assert_eq!(super::least(2.0), "2s");
    }
}
