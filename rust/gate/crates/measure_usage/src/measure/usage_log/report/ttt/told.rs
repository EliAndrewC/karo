// A task told on the full report: its stretches in order, what each was made of, what ran side by side, and what its tests came to.

use std::fmt::Write as _;

use super::super::super::read::Call;
use super::script::brief;
use super::steps::Made;
use super::story::{Answers, Rows, Side, Stretch};
use super::*;

// Seconds of a row, one too short for a figure said to be so.
pub(super) fn short_clock(s: f64) -> String {
    if s < REST {
        "under 0.1 s".to_owned()
    } else {
        clock(s)
    }
}

// What the piece of work `s` was made of, `deep` in the list and longest first: a bullet for each of its `rows`, however short, and
// for each group of what ran side by side, whose own part of the rows stands in it alone. The seconds
// unaccounted for are one bullet, those of a gap over [`GAP`] a bullet of their own.
pub(super) fn rows(out: &mut String, deep: usize, (own, sides): (&Rows, &[Side]), s: &Stretch) {
    let mut alone = own.clone();
    for (row, secs) in sides.iter().flat_map(|s| &s.rows) {
        *alone.entry(row.clone()).or_default() -= secs;
    }
    let of_row = alone.iter().map(|(row, secs)| (*secs, Ok(row)));
    let of_side = sides.iter().map(|s| (s.secs, Err(s)));
    let mut each: Vec<(f64, Result<&String, &Side>)> = of_row.chain(of_side).collect();
    // what a subtraction of the same seconds leaves is none
    each.retain(|e| e.0 > 1e-6);
    let short = |e: &(f64, Result<&String, &Side>)| {
        e.0 <= GAP && matches!(e.1, Ok(row) if story::is_gap(row))
    };
    let gaps: Vec<f64> = each.iter().filter(|e| short(e)).map(|e| e.0).collect();
    let gaps_told = format!("{}, in {} places", story::UNKNOWN, gaps.len());
    if gaps.len() > 1 {
        each.retain(|e| !short(e));
        each.push((gaps.iter().sum(), Ok(&gaps_told)));
    }
    each.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (secs, one) in each {
        match one {
            Ok(row) => {
                let line = format!("{}: {}", short_clock(secs), s.shown(row));
                bullet(out, deep, &line);
            }
            Err(side) => group(out, deep, side, s),
        }
    }
}

pub(super) fn bullet(out: &mut String, deep: usize, text: &str) {
    let _ = writeln!(out, "{}* {text}", "  ".repeat(deep));
}

// What ran side by side: how long by the clock, and each a level deeper, all at one level. A piece of several rows is one of them, whole.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
pub(super) fn group(out: &mut String, deep: usize, side: &Side, s: &Stretch) {
    let took = short_clock(side.secs);
    bullet(out, deep, &format!("{took}, side by side:"));
    let mut each = side.each.clone();
    if side.outside && side.rows.len() > 1 {
        bullet(
            out,
            deep + 1,
            &format!("{took}: the builder's own steps, one after another, at the same time as what stands below them:"),
        );
        rows(out, deep + 2, (&side.rows, &side.sides), s);
    } else if side.outside {
        // the one row, or what it was a group of
        let own = side.sides.first().map_or(&side.rows, |s| &s.each);
        for (row, secs) in own {
            *each.entry(row.clone()).or_default() += secs;
        }
    }
    let mut each: Vec<(String, f64)> = each.into_iter().collect();
    each.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (row, secs) in each {
        let line = format!("{}: {}", short_clock(secs), s.shown(&row));
        bullet(out, deep + 1, &line);
    }
}

// How many tests the runs of a check said they ran: `40 ran, 50 filtered out`, `12 passed`.
pub(super) fn ran(text: &str) -> usize {
    let words: Vec<&str> = text.split_whitespace().collect();
    let pairs = words
        .windows(2)
        .filter(|w| ["ran", "ran,", "passed", "passed;"].contains(&w[1]));
    pairs.filter_map(|w| w[0].parse::<usize>().ok()).sum()
}

// What a check's answer says where it ran no test.
pub(super) const NONE_RAN: [&str; 6] = [
    "no test",
    "nothing was compiled",
    "nothing to test",
    "kept output",
    "already green",
    UNMOVED,
];
// What `rust-checks` says of crates whose tests all passed on this very code.
const UNMOVED: &str = "read has moved since";
pub(super) const KEPT: &str = "no test ran, this code was tested before";
pub(super) const NONE_REACH: &str = "no test ran, none reaches the change";
const BROKE: &str = "no test ran, as the code or its tests did not compile";
const STOPPED: &str = "no test ran, a check before the tests found a fault";
pub(super) const NOT_SAID: &str = "tests ran, how many is not said";
pub(super) const NO_REASON: &str = "no test ran, why is not said";

// What the answer to one check says of tests: how many ran, why none did, and whether it came back red.
pub(super) struct Tested {
    pub(super) ran: usize,
    pub(super) why: Option<&'static str>,
    pub(super) red: bool,
}

// None where `call` is no check, its answer is not kept, or it was cut off and a later call tells its end.
pub(super) fn tested(call: &Call, s: &Stretch, answers: &Answers) -> Option<Tested> {
    let (text, red) = answers.get(&call.id)?;
    if calls::kind(call) != Kind::Check || cut_off(text) {
        return None;
    }
    let says = |words: &[&str]| words.iter().any(|w| text.contains(w));
    let ran = ran(text);
    let why = match () {
        () if ran > 0 || *red => None,
        () if says(&["could not compile"]) => Some(BROKE),
        () if says(&["kept output", "already green", UNMOVED]) => Some(KEPT),
        () if says(&NONE_RAN) => Some(NONE_REACH),
        () if s.rows.contains_key("running the tests") => Some(NOT_SAID),
        () => Some(NO_REASON),
    };
    Some(Tested {
        ran,
        why,
        red: *red,
    })
}

// Whether the answer `text` is of a call that ended before its run did.
pub(super) fn cut_off(text: &str) -> bool {
    let words = [
        "was stopped, its check goes on",
        "and was moved to the background",
    ];
    words.iter().any(|w| text.contains(w))
}

// `n` of a thing, one or several.
pub(super) fn several<N: PartialEq<N> + From<u8> + std::fmt::Display>(n: N, what: &str) -> String {
    if n == N::from(1) {
        return format!("{n} {what}");
    }
    // `turn of the model`: turns of the model
    match what.split_once(" of ") {
        Some((one, of)) => format!("{n} {one}s of {of}"),
        None => format!("{n} {what}s"),
    }
}

// What the answers of a stretch's calls say: a refusal's first words, a run cut off at its time limit, the tests run or why none was.
pub(super) fn notes(out: &mut String, deep: usize, s: &Stretch, answers: &Answers) {
    for call in &s.calls {
        let Some((text, red)) = answers.get(&call.id) else {
            continue;
        };
        let asked = calls::targets(&call.command);
        // of several, the one that `make` says failed, else the check, whose answer it is
        let failed = |t: &&String| text.contains(&format!(": {t}] Error"));
        let check = |t: &&String| calls::CHECKS.contains(&t.as_str());
        let which = asked.iter().rfind(failed);
        let Some(first) = which.or(asked.iter().find(check)).or(asked.first()) else {
            continue;
        };
        let says = |words: &[&str]| {
            let mut lines = text.lines();
            lines.find(|l| words.iter().any(|w| l.contains(w)))
        };
        let took = clock(call.t1.unwrap_or(call.t0) - call.t0);
        if cut_off(text) {
            bullet(
                out,
                deep,
                &format!(
                    "`make {first}` was cut off at its time limit after {took}; its check went on"
                ),
            );
            continue;
        }
        // a guard's refusal is no red run: the command never began
        let refused = text.lines().filter(|l| l.starts_with("PreToolUse:"));
        let refused = refused.filter_map(|l| l.split_once("BLOCKED (")?.1.split_once("): "));
        if let Some((guard, why)) = refused.last().filter(|_| *red) {
            let why = whole::first(why, 160);
            let line = format!("`make {first}` never ran, the guard `{guard}` refused it: {why}");
            bullet(out, deep, &line);
            continue;
        }
        if *red {
            let why = says(&["refused", "BLOCKED", "FAILED", "error", "stopped before"]);
            // the harness's own first line says only the code
            let why = why
                .or_else(|| text.lines().find(|l| !l.starts_with("Exit code")))
                .unwrap_or_default();
            bullet(
                out,
                deep,
                &format!(
                    "`make {first}` came back red after {took}: {}",
                    whole::first(why, 160)
                ),
            );
            continue;
        }
        if let Some(tested) = tested(call, s, answers) {
            let said = match (tested.ran, tested.why) {
                (0, Some(NOT_SAID)) => "tests ran; its output does not say how many".to_owned(),
                (0, Some(NO_REASON)) => "no test ran; its output does not say why".to_owned(),
                (0, why) => {
                    let said = match why {
                        _ if text.contains("stopped before compiling") => STOPPED,
                        Some(KEPT) => KEPT,
                        Some(BROKE) => BROKE,
                        _ => NONE_REACH,
                    };
                    let behind = says(&["could not compile"]).or_else(|| says(&NONE_RAN));
                    whole::kept(said, behind.unwrap_or_default())
                }
                (n, _) => format!("{} ran", several(n, "test")),
            };
            bullet(out, deep, &format!("`make {first}`: {said}"));
        }
    }
}

// The small steps that ran alone in the commands of `builders`, with their seconds: those that waited for nothing, and the others.
type Alone<'a> = Vec<(&'a str, (f64, Waits))>;
pub(super) fn alone(builders: &[Builder]) -> (Alone<'_>, Alone<'_>) {
    let mut all: BTreeMap<&str, (f64, Waits)> = BTreeMap::new();
    let told = builders.iter().flat_map(|b| &b.told);
    for (step, (took, waits)) in told.flat_map(|s| &s.alone) {
        all.entry(step).or_insert((0.0, *waits)).0 += took;
    }
    all.retain(|_, a| a.0 >= REST);
    all.into_iter().partition(|a| a.1 .1 == Waits::Nothing)
}

// Question 13's two lists for `builder`: the turns, and the steps, each a bullet that says what it was, and what it waited for where it did.
pub(super) fn together(out: &mut String, builder: &Builder, answers: &Answers) {
    let turns = story::turns(&builder.agent, answers, &builder.scripts);
    let free = turns.iter().filter(|t| t.2.is_none()).count();
    let _ = writeln!(
        out,
        "\n{} {free} of {} (by rule: they use nothing that its answer first showed)\n",
        text::TURNS,
        turns.len()
    );
    for (n, what, _) in turns.iter().filter(|t| t.2.is_none()) {
        let line = format!("turn {n}: {what}; it could have gone with the turn before");
        bullet(out, 0, &line);
    }
    if free < turns.len() {
        bullet(
            out,
            0,
            &format!("{} go with the turn before:", text::WAITED),
        );
    }
    for (n, what, why) in &turns {
        if let Some(why) = why {
            bullet(out, 1, &format!("turn {n}: {what}; it waited for {why}"));
        }
    }
    let (free, bound) = alone(std::slice::from_ref(builder));
    if free.is_empty() && bound.is_empty() {
        return;
    }
    let _ = write!(out, "\n{}\n\n", text::ALONE);
    for (step, (took, _)) in &free {
        bullet(out, 0, &format!("{}: {step}", clock(*took)));
    }
    if free.is_empty() {
        bullet(out, 0, "none of them");
    }
    if !bound.is_empty() {
        bullet(
            out,
            0,
            &format!("{}, for each needs what comes before it:", text::WAITED),
        );
    }
    for (step, (took, waits)) in &bound {
        let what = match waits {
            Waits::For(names::FIRST) => "first in its command".to_owned(),
            Waits::For(what) => format!("waits for {what}"),
            _ => "what it waits for is not known".to_owned(),
        };
        bullet(out, 1, &format!("{}, {what}: {step}", clock(*took)));
    }
}

// The heading of the stretch `s`, whose steps are `parts`: what each was for, in the words that the screen has for it; a wait that is told by
// its run says that it waited.
pub(super) fn heading(s: &Stretch, parts: &[parts::Part]) -> String {
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        let mut words = part.words();
        if s.kind == Kind::Wait && !words.starts_with("waiting") {
            words = format!("waiting for an earlier command to end: {words}");
        }
        if !out.contains(&words) {
            out.push(words);
        }
    }
    if out.len() > 1 {
        out = out.iter().map(|w| brief(w)).collect();
    }
    out.join(", then ")
}

// The things of `all` that one turn of the model did, together: one that began in no turn of its own goes with the one before it, whose turn made
// it too, or what went on past it. A step of 0 turns read as a fault (the GM, 2026-12-30, S3108: "how would it be 0 turns?").
// PROCESS: TASK_USAGE_LOGGED.ttt_nothing_reads_wrong
pub(super) fn by_turn<T>(all: Vec<T>, turns: impl Fn(&T) -> usize) -> Vec<Vec<T>> {
    let mut out: Vec<Vec<T>> = Vec::new();
    for one in all {
        match out.last_mut() {
            Some(last) if turns(&one) == 0 || last.iter().all(|t| turns(t) == 0) => last.push(one),
            _ => out.push(vec![one]),
        }
    }
    out
}

// What began in a step: its turns, and its compiles and test runs where it has any, as `1 turn, 2 compiles, 1 test run`. They come to the task's.
pub(super) fn began(each: impl Iterator<Item = (usize, Made)>) -> String {
    let (mut turns, mut made) = (0, Made::default());
    for (n, more) in each {
        turns += n;
        made += more;
    }
    let mut out = several(turns, "turn");
    if made.compiles > 0 {
        let _ = write!(out, ", {}", made.compiled());
    }
    if made.tests > 0 {
        let _ = write!(out, ", {}", several(made.tests, "test run"));
    }
    out
}

// The heading of the task `w`, the `rank` one, no rank where every task is told: its time, its number and its size; under it its titles, whole.
pub(super) fn headed(rank: &str, w: &Whole, took: &str) -> String {
    let rank = if rank.is_empty() {
        String::new()
    } else {
        format!(", {rank}")
    };
    let mut out = format!("\n## {took}: {}{rank} ({})\n", w.name, w.sized());
    if !w.titles.is_empty() {
        out.push_str("\nThe task, as it was filed:\n");
    }
    for title in &w.titles {
        let _ = write!(out, "\n> {title}\n");
    }
    if w.measures {
        out.push_str("\nThis task is itself a measurement, so the scripts that its builder wrote and ran are its work.\n");
    }
    out + &format!("\n{}\n\n", short::TOOK)
}

pub(super) fn tell(
    out: &mut String,
    (name, w): (&str, &Whole),
    totals: &[String],
    answers: &Answers,
) {
    out.push_str(&headed(name, w, &clock(w.secs())));
    for total in totals {
        bullet(out, 0, total);
    }
    if w.builders.is_empty() {
        out.push_str("\nNo transcript of its builder is found, so it cannot be told.\n");
        return;
    }
    if let Some(lost) = w.lost() {
        let _ = writeln!(
            out,
            "\nNOT ALL OF IT IS IN THE USAGE LOG: its builders' own clocks, told below, come to {}, {} more than the log has builders at \
             work, so the tokens and points above are too low.",
            clock(w.clocks()),
            clock(lost)
        );
    }
    let _ = writeln!(out, "\n{}", short::HAPPENED);
    let mut end = None;
    let mut teller = parts::Teller::of(w, answers);
    for (n, b) in w.builders.iter().enumerate() {
        teller.next(n + 1 < w.builders.len());
        if w.builders.len() > 1 {
            let gap = end.map_or(0.0, |e| b.span.0 - e);
            let full = n > 0 && short::filled(&w.builders[n - 1], answers);
            let full = if full {
                ", which had filled its context"
            } else {
                ""
            };
            let after = if gap > 0.0 {
                let gap = clock(gap);
                format!(", taking over from builder {n}{full}, {gap} after it ended (time that no figure counts)")
            } else {
                String::new()
            };
            let _ = writeln!(
                out,
                "\nBuilder {}, {}{after}:",
                n + 1,
                clock(b.span.1 - b.span.0)
            );
        }
        out.push('\n');
        end = Some(b.span.1);
        let told = b.told.iter();
        let told: Vec<_> = told.map(|s| (s, heading(s, &teller.steps(s)))).collect();
        for step in by_turn(told, |t| t.0.turns) {
            let mut titles: Vec<String> = step.iter().map(|t| t.1.clone()).collect();
            if titles.len() > 1 {
                titles = titles.iter().map(|t| brief(t)).collect();
            }
            titles.dedup();
            let _ = writeln!(
                out,
                "* **{}: {}** ({})",
                clock(step.iter().map(|t| t.0.secs()).sum()),
                titles.join(", then "),
                began(step.iter().map(|t| (t.0.turns, t.0.made))),
            );
            let deep = if step.len() > 1 { 2 } else { 1 };
            for (s, title) in &step {
                // the row of a wait names the command that it waited for, as its title does
                let mut s = (*s).clone();
                s.waited = Some(title.clone())
                    .filter(|t| t.starts_with("waiting") && !t.contains(", then "));
                let s = &s;
                if step.len() > 1 {
                    bullet(out, 1, &format!("{}: {title}", short_clock(s.secs())));
                }
                rows(out, deep, (&s.rows, &s.sides), s);
                notes(out, deep, s, answers);
            }
        }
        together(out, b, answers);
    }
}
