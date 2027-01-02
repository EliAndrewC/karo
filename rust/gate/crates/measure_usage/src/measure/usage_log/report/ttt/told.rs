// A task told on the full report: its stretches in order, what each was made of, what ran side by side, and what its tests came to.

use std::fmt::{Display, Write as _};

use super::super::super::read::Call;
use super::script::brief;
use super::sides::Side;
use super::steps::Made;
use super::story::{Answers, Rows, Stretch};
use super::*;
use serde_json::json;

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
    let gaps_told = put("commands", "unknown-places", &[("n", &gaps.len())]);
    if gaps.len() > 1 {
        each.retain(|e| !short(e));
        each.push((gaps.iter().sum(), Ok(&gaps_told)));
    }
    each.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (secs, one) in each {
        match one {
            Ok(row) => {
                timed(out, deep, secs, &format!(": {}", s.shown(row)));
            }
            Err(side) => group(out, deep, side, s),
        }
    }
}

pub(super) fn bullet(out: &mut String, deep: usize, text: &str) {
    let _ = writeln!(out, "{}* {text}", "  ".repeat(deep));
}

// A bullet that opens with the time `secs`, its exact seconds kept at its end.
fn timed(out: &mut String, deep: usize, secs: f64, said: &str) {
    let line = format!("{}{said}{}", short_clock(secs), whole::took(secs));
    bullet(out, deep, &line);
}

// The step `title` of `secs` with what the one line `under` it alone says: that it was the model's own time, the command that ran, or what else
// its words do not hold. None where it has several pieces, or one that is a group or not all of it.
// PROCESS: TASK_USAGE_LOGGED.ttt_one_piece_one_line
pub(super) fn one_piece(title: &str, secs: f64, under: &str) -> Option<String> {
    let (line, took) = whole::taken(under.strip_suffix('\n')?);
    if line.contains('\n') || (took? - secs).abs() > REST {
        return None;
    }
    let piece = line.trim_start().strip_prefix("* ")?.split_once(": ")?.1;
    let plain = |text: &str| whole::shown(text).replace('`', "");
    let (own, said) = (plain(title), plain(piece));
    let did = said.strip_prefix(words::said("model", "who"));
    let edits = put(
        "model",
        "files",
        &[("files", &words::said("model", "the-edits"))],
    );
    Some(match did {
        _ if said.starts_with(&own) => piece.to_owned(),
        Some(did) if did == own || said == edits => put("model", "own-time", &[("step", &title)]),
        _ => format!("{title}: {piece}"),
    })
}

// The least seconds that times added up are more than the clock's, to be said: two runs that only touch are not several at once.
// PROCESS: GUESS (two of S3324 that touched came to 40.4 s in 40.3)
const ADDED_S: f64 = 1.0;

// What ran side by side: how long by the clock, and each a level deeper, all at one level. A piece of several rows is one of them, whole.
// PROCESS: TASK_USAGE_LOGGED.ttt_together_stands_together
pub(super) fn group(out: &mut String, deep: usize, side: &Side, s: &Stretch) {
    timed(out, deep, side.secs, words::said("commands", "side"));
    let (mut each, mut added) = (side.each.clone(), side.added.clone());
    if side.outside && side.rows.len() > 1 {
        timed(
            out,
            deep + 1,
            side.secs,
            words::said("commands", "side-own"),
        );
        rows(out, deep + 2, (&side.rows, &side.sides), s);
    } else if side.outside {
        // the one row, or what it was a group of
        let own = side.sides.first().map_or(&side.rows, |s| &s.each);
        for (row, secs) in own {
            // another run's of the same name went on at the same time
            if let Some(clock) = each.get(row) {
                *added.entry(row.clone()).or_insert(*clock) += secs;
            }
            let clock = each.entry(row.clone()).or_default();
            *clock = clock.max(*secs);
        }
    }
    let mut each: Vec<(String, f64)> = each.into_iter().collect();
    each.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (row, secs) in each {
        let mut said = s.shown(&row);
        if let Some(sum) = added.get(&row).filter(|sum| **sum > secs + ADDED_S) {
            let with: [(&str, &dyn Display); 2] = [("what", &said), ("took", &clock(*sum))];
            said = put("commands", "several", &with);
        }
        timed(out, deep + 1, secs, &format!(": {said}"));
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

// Why a check says no number of tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NoTest {
    Broke,
    // This very code was tested before.
    Kept,
    NoneReach,
    // Tests ran, and how many is not said.
    NotSaid,
    NoReason,
}

impl NoTest {
    fn said(self) -> &'static str {
        match self {
            Self::Broke => words::said("answers", "broke"),
            Self::Kept => words::said("answers", "kept"),
            Self::NoneReach => words::said("answers", "none-reach"),
            Self::NotSaid => words::said("answers", "not-said"),
            Self::NoReason => words::said("answers", "no-reason"),
        }
    }
}

// What the answer to one check says of tests: how many ran, why none did, and whether it came back red.
pub(super) struct Tested {
    pub(super) ran: usize,
    pub(super) why: Option<NoTest>,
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
        () if says(&["could not compile"]) => Some(NoTest::Broke),
        () if says(&["kept output", "already green", UNMOVED]) => Some(NoTest::Kept),
        () if says(&NONE_RAN) => Some(NoTest::NoneReach),
        () if s.rows.contains_key(words::said("steps", "test")) => Some(NoTest::NotSaid),
        () => Some(NoTest::NoReason),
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
                &put("answers", "cut-off", &[("make", first), ("took", &took)]),
            );
            continue;
        }
        // a guard's refusal is no red run: the command never began
        let refused = text.lines().filter(|l| l.starts_with("PreToolUse:"));
        let mut refused = refused.filter_map(|l| l.split_once("BLOCKED (")?.1.split_once("): "));
        if let Some((guard, why)) = refused.next_back().filter(|_| *red) {
            let why = whole::first(why, 160);
            let with: [(&str, &dyn Display); 3] =
                [("make", first), ("guard", &guard), ("why", &why)];
            let line = put("answers", "refused", &with);
            bullet(out, deep, &line);
            continue;
        }
        if *red {
            let why = says(&["refused", "BLOCKED", "FAILED", "error", "stopped before"]);
            // the harness's own first line says only the code
            let why = why
                .or_else(|| text.lines().find(|l| !l.starts_with("Exit code")))
                .unwrap_or_default();
            let why = whole::first(why, 160);
            let with: [(&str, &dyn Display); 3] = [("make", first), ("took", &took), ("why", &why)];
            bullet(out, deep, &put("answers", "red", &with));
            continue;
        }
        if let Some(tested) = tested(call, s, answers) {
            let said = match (tested.ran, tested.why) {
                (0, Some(why @ (NoTest::NotSaid | NoTest::NoReason))) => why.said().to_owned(),
                (0, why) => {
                    let said = if text.contains("stopped before compiling") {
                        words::said("answers", "stopped")
                    } else {
                        why.unwrap_or(NoTest::NoneReach).said()
                    };
                    let behind = says(&["could not compile"]).or_else(|| says(&NONE_RAN));
                    whole::kept(said, behind.unwrap_or_default())
                }
                (n, _) => put("answers", "ran", &[("tests", &several(n, "test"))]),
            };
            bullet(
                out,
                deep,
                &put("answers", "said", &[("make", first), ("said", &said)]),
            );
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

// Question 13's two lists for `builder`, as fields: the turns and the steps, each with what it waited for where it did.
fn together(builder: &Builder, answers: &Answers) -> Value {
    let turns = story::turns(&builder.agent, answers, &builder.scripts);
    let (free, bound): (Vec<_>, Vec<_>) = turns.iter().partition(|t| t.2.is_none());
    let turn = |t: &&(usize, String, Option<String>)| json!({"n": t.0, "what": t.1, "why": t.2});
    let of = |all: Vec<_>| all.iter().map(turn).collect::<Value>();
    let (alone, waited) = alone(std::slice::from_ref(builder));
    let step = |(step, (took, waits)): &(&str, (f64, Waits))| {
        let on = match waits {
            Waits::For(what) => Some(*what),
            _ => None,
        };
        json!({"took": clock(*took), "step": step, "on": on})
    };
    json!({"turns": turns.len(), "free": of(free), "bound": of(bound),
        "alone": alone.iter().map(step).collect::<Value>(), "waited": waited.iter().map(step).collect::<Value>()})
}

// The heading of the stretch `s`, whose steps are `parts`: what each was for, in the words that the screen has for it; a wait that is told by
// its run says that it waited.
pub(super) fn heading(s: &Stretch, parts: &[parts::Part]) -> String {
    let mut out: Vec<String> = Vec::new();
    for part in parts {
        let mut words = part.words();
        if s.kind == Kind::Wait {
            words = wait_for(words);
        }
        if !out.contains(&words) {
            out.push(words);
        }
    }
    if out.len() > 1 {
        out = out.iter().map(|w| brief(w)).collect();
    }
    out.join(words::said("joins", "then"))
}

// A wait told by its run's `words`.
fn wait_for(words: String) -> String {
    if waits_said(&words) {
        words
    } else {
        put("waits", "earlier-for", &[("what", &words)])
    }
}

// What the one row of a stretch's waits says: each thing that `parts` waited for, the unnamed left out where another is named.
pub(super) fn waited(parts: &[parts::Part]) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    for words in parts
        .iter()
        .filter(|p| p.waits)
        .map(|p| wait_for(p.words()))
    {
        if words != calls::earlier() && !out.contains(&words) {
            out.push(words);
        }
    }
    (!out.is_empty()).then(|| out.join(words::said("joins", "then")))
}

// Whether `words` say that something was waited for: one of our own waits, or a builder's own word for its command.
fn waits_said(words: &str) -> bool {
    words.starts_with("waiting") || words::any("waits", words)
}

// The things of `all` that one turn of the model did, together: one that began in no turn of its own goes with the one before it, whose turn made
// it too, or what went on past it. A step of 0 turns read as a fault (the GM, 2026-12-30, S3108: "how would it be 0 turns?").
// PROCESS: TASK_USAGE_LOGGED.ttt_nothing_reads_wrong
// What came before the model's first turn (`turns` none) is each a step of its own.
pub(super) fn by_turn<T>(all: Vec<T>, turns: impl Fn(&T) -> Option<usize>) -> Vec<Vec<T>> {
    let mut out: Vec<Vec<T>> = Vec::new();
    for one in all {
        match out.last_mut() {
            Some(last)
                if last.iter().chain([&one]).all(|t| turns(t).is_some())
                    && (turns(&one) == Some(0) || last.iter().all(|t| turns(t) == Some(0))) =>
            {
                last.push(one);
            }
            _ => out.push(vec![one]),
        }
    }
    out
}

// What began in a step: its turns, and its compiles and test runs where it has any, as `1 turn, 2 compiles, 1 test run`. They come to the task's.
// One before the model's first turn says that.
pub(super) fn began(each: impl Iterator<Item = (Option<usize>, Made)>) -> String {
    let (mut turns, mut made) = (None, Made::default());
    for (n, more) in each {
        turns = n.map(|n| n + turns.unwrap_or(0)).or(turns);
        made += more;
    }
    let Some(turns) = turns else {
        return words::said("counts", "before-turns").to_owned();
    };
    let mut out = several(turns, "turn");
    if made.compiles > 0 {
        let _ = write!(out, ", {}", made.compiled());
    }
    if made.tests > 0 {
        let _ = write!(out, ", {}", several(made.tests, "test-run"));
    }
    out
}

// The head of the task `w`, the `rank` one, as fields: no rank where every task is told.
pub(super) fn headed(rank: &str, w: &Whole, took: &str) -> Value {
    let size = w.size.map(|[crates, code, tests, other, code_files, test_files]| {
        json!({"crates": crates, "code": code, "tests": tests, "other": other, "code_files": code_files, "test_files": test_files})
    });
    json!({"rank": rank, "name": whole::named(&w.name), "took": took, "size": size, "titles": w.titles, "measures": w.measures})
}

// The task `w` whole, as fields.
pub(super) fn tell((rank, w): (&str, &Whole), totals: &Value, answers: &Answers) -> Value {
    let mut out = headed(rank, w, &clock(w.secs()));
    out["totals"] = totals.clone();
    let lost = w.lost();
    out["lost"] = json!(lost.map(|l| json!({"clocks": clock(w.worked()), "more": clock(l)})));
    let mut end = None;
    let mut teller = parts::Teller::of(w, answers);
    let mut builders = Vec::new();
    for (n, b) in w.builders.iter().enumerate() {
        teller.next(n + 1 < w.builders.len());
        let gap = end.map_or(0.0, |e| b.span.0 - e);
        end = Some(b.span.1);
        let mut one = together(b, answers);
        one["n"] = json!(n + 1);
        one["took"] = json!(clock(b.span.1 - b.span.0));
        one["after"] = json!(if gap > 0.0 { clock(gap) } else { String::new() });
        one["full"] = json!(n > 0 && short::filled(&w.builders[n - 1], answers));
        one["steps"] = json!(steps_of(b, &mut teller, answers));
        builders.push(one);
    }
    out["builders"] = json!(builders);
    out
}

// One step of a builder: its title, when it began, how long it took, what began in it, and as bullets what it was made of.
pub(super) struct Told {
    pub(super) title: String,
    pub(super) from: f64,
    pub(super) secs: f64,
    // None of what came before the model's first turn.
    pub(super) turns: Option<usize>,
    pub(super) made: Made,
    pub(super) under: String,
}

// The steps of the builder `b`, in the order that they happened.
pub(super) fn steps(b: &Builder, teller: &mut parts::Teller, answers: &Answers) -> Vec<Told> {
    let mut out = Vec::new();
    let told = b.told.iter();
    let told = told.map(|s| {
        let parts = teller.steps(s);
        (s, heading(s, &parts), waited(&parts))
    });
    let told: Vec<_> = told.collect();
    for step in by_turn(told, |t| t.0.kind.turns(t.0.turns)) {
        let mut titles: Vec<String> = step.iter().map(|t| t.1.clone()).collect();
        if titles.len() > 1 {
            titles = titles.iter().map(|t| brief(t)).collect();
        }
        titles.dedup();
        let secs: f64 = step.iter().map(|t| t.0.secs()).sum();
        let then = words::said("joins", "then");
        let mut title = titles.join(then);
        let deep = if step.len() > 1 { 2 } else { 1 };
        let mut parts = String::new();
        for (s, name, waited) in &step {
            // the row of a wait names the command that it waited for, as its title does
            let mut s = (*s).clone();
            s.waited.clone_from(waited);
            let s = &s;
            let mut under = String::new();
            rows(&mut under, deep, (&s.rows, &s.sides), s);
            notes(&mut under, deep, s, answers);
            let one = one_piece(name, s.secs(), &under);
            if one.is_some() {
                under.clear();
            }
            let one = one.unwrap_or_else(|| name.clone());
            if step.len() > 1 {
                timed(&mut parts, 1, s.secs(), &format!(": {one}"));
            } else {
                title = one;
            }
            parts += &under;
        }
        let mut made = Made::default();
        for (s, ..) in &step {
            made += s.made;
        }
        out.push(Told {
            title,
            from: step[0].0.span.0,
            secs,
            turns: step.iter().map(|t| t.0.kind.turns(t.0.turns)).sum(),
            made,
            under: parts,
        });
    }
    out
}

// The same, each a bullet with what it was made of under it.
fn steps_of(b: &Builder, teller: &mut parts::Teller, answers: &Answers) -> String {
    let mut out = String::new();
    for s in steps(b, teller, answers) {
        let (began, took) = (began([(s.turns, s.made)].into_iter()), whole::took(s.secs));
        let _ = writeln!(out, "* **{}: {}** ({began}){took}", clock(s.secs), s.title);
        out.push_str(&s.under);
    }
    out
}
