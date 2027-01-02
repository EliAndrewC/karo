// `measure trials look`: each trial whose span has passed, judged by its sheet's figures over the hours before and after the set. Its line
// goes to the repository ([`record::kept`]) and to the trials' log; the runner tells the session what the log's line has under `tell`.

use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use karo_lane_facts::machine_load::{self, Load};
use karo_text::names::lane_dir;
use serde_json::{json, Map, Value};

use super::record::{self, append, at, look_at, said, text};
use super::sheet::{Lines, Sheet};
use super::{conditions, fixed, next, stood, Place};
use crate::measure::how_sure::known::{Figure, Period};
use crate::measure::how_sure::sums::Word;
use crate::measure::how_sure::{compared, held, stamp, too_short, week_before, Compared, Loss};

// The seconds past its look after which a trial that still cannot be read is closed, not judged, and the most that hours stood still put a
// look off. GUESS.
// PROCESS: GUESS
const GIVEN_UP_S: f64 = 86_400.0;

// The name of a figure in a trial's line, as `FIGURE=` takes it.
const fn name(figure: Figure) -> &'static str {
    match figure {
        Figure::All => "all",
        Figure::Compiled => "compiled",
        Figure::Documentation => "documentation",
        Figure::Research => "research",
        Figure::Minutes => "minutes",
        Figure::Price => "price",
        Figure::Reds => "reds",
    }
}

pub type Figures = Vec<(Figure, Result<Compared, String>)>;

// What the figures say of a value: the word, and whether the session is told.
#[derive(Debug, PartialEq, Eq)]
pub struct Verdict {
    pub word: String,
    pub tell: bool,
}

// The word of a figure; one with nothing to compare cannot tell.
fn word(figures: &Figures, figure: Figure) -> Word {
    figures
        .iter()
        .find(|(f, _)| *f == figure)
        .and_then(|(_, c)| c.as_ref().ok())
        .map_or(Word::CannotTell, |c| c.word)
}

// The worst that any of the figures `of` lost.
fn lost(figures: &Figures, of: &[Figure]) -> Loss {
    let each: Vec<Loss> = figures
        .iter()
        .filter(|(f, _)| of.contains(f))
        .filter_map(|(_, c)| c.as_ref().ok().map(|c| c.loss))
        .collect();
    [Loss::Sure, Loss::Possible]
        .into_iter()
        .find(|s| each.contains(s))
        .unwrap_or(Loss::No)
}

// The verdict of a sheet that asks no tasks landed, as that of a model or an effort: the price a finished task judges, whatever kind is put
// first, and a longer compiled task or more reds is written after it and told as a trade is.
// The verdict of any other, with the kinds `first` put first: compiled work's own figures where it is among them, else the total, beside which a squeeze
// is always written and told where no kind was put first. What must not get worse, the price a task and the reds, is written whichever kind was
// put first; it is told where it is sure, and a possible one beside a gain alone, since one evening in five shows one by chance.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.judged_by_kind, NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated
pub fn verdict(figures: &Figures, first: &[String]) -> Verdict {
    let by_price = !figures.iter().any(|(f, _)| *f == Figure::All);
    let squeeze = lost(figures, &[Figure::Compiled, Figure::Minutes]);
    let compiled = first.iter().any(|k| k == "compiled");
    let judged = if by_price {
        word(figures, Figure::Price)
    } else if compiled {
        let both = [Figure::Compiled, Figure::Minutes].map(|f| word(figures, f));
        [Word::Worse, Word::CannotTell, Word::Better]
            .into_iter()
            .find(|w| both.contains(w))
            .unwrap_or(Word::Same)
    } else {
        word(figures, Figure::All)
    };
    let mut said = judged.said().to_owned();
    // a total that fell too is a loss, not a squeeze
    let pressed = !by_price && squeeze != Loss::No && (compiled || judged != Word::Worse);
    if pressed {
        said += if squeeze == Loss::Sure {
            ", a squeeze of compiled work"
        } else {
            ", a possible squeeze of compiled work"
        };
    }
    let mut tell = judged == Word::Worse || pressed && (compiled || first.is_empty());
    let beside = if by_price {
        (Figure::Minutes, "longer minutes a compiled task")
    } else {
        (Figure::Price, "a higher price a task")
    };
    for (figure, what) in [beside, (Figure::Reds, "more failed promotions")] {
        match lost(figures, &[figure]) {
            Loss::Sure => {
                said += &format!(", {what}");
                tell = true;
            }
            Loss::Possible => {
                said += &format!(", possibly {what}");
                tell |= judged == Word::Better;
            }
            Loss::No => {}
        }
    }
    Verdict { word: said, tell }
}

fn shown(figures: &Figures) -> Value {
    let round = |v: f64| (v * 10.0).round() / 10.0;
    figures
        .iter()
        .map(|(f, c)| {
            let row = match c {
                Ok(c) => json!({"before": round(c.before), "after": round(c.after), "low": round(c.low), "high": round(c.high), "word": c.word.said()}),
                Err(why) => json!({"none": why}),
            };
            (name(*f).to_owned(), row)
        })
        .collect::<Map<_, _>>()
        .into()
}

// The page of a trial's commands over the hours before its set, or after it.
pub fn page(common: &Path, set: &Value, side: &str) -> PathBuf {
    let of = text(set, "trial").replace(':', "").replace('@', "-");
    lane_dir(common).join(format!("trials/{of}-{side}.md"))
}

pub fn hours(p: Period) -> String {
    format!("{}..{}", stamp(p.0), stamp(p.1))
}

// The hours a page's commands are run over.
pub enum Side {
    Before(Period),
    // With the hours before, for a command that takes both at once.
    After(Period, Period),
}

impl Side {
    const fn name(&self) -> &'static str {
        match self {
            Self::Before(_) => "before",
            Self::After(..) => "after",
        }
    }

    // `command` with its hours filled in; none where it takes both sides and the later is not over.
    fn line(&self, command: &str) -> Option<String> {
        let both = command.contains("<before>");
        let (over, command) = match self {
            Self::Before(_) if both => return None,
            Self::Before(p) => (p, command.to_owned()),
            Self::After(before, p) => {
                let filled = command
                    .replace("<before>", &hours(*before))
                    .replace("<after>", &hours(*p));
                (p, filled)
            }
        };
        let line = command.replace("<from>", &stamp(over.0));
        Some(line.replace("<to>", &stamp(over.1)))
    }
}

// The sheet's commands over a side's hours, each with its output, kept as its page; written once they have all ended. The commands that
// gave no figure.
pub fn kept(place: &Place, sheet: &Sheet, set: &Value, side: &Side) -> Result<Vec<String>, String> {
    let (mut all, mut lacks) = (format!("# {}, {}\n", said(set), side.name()), Vec::new());
    for line in sheet.commands.iter().filter_map(|c| side.line(c)) {
        let (out, ended_well) = place.output(&line);
        let _ = write!(all, "\n## `{line}`\n\n{out}");
        if !ended_well {
            lacks.push(line);
        }
    }
    let page = page(&place.common, set, side.name());
    std::fs::create_dir_all(page.parent().unwrap_or(&page))
        .and_then(|()| std::fs::write(&page, all))
        .map_err(|e| format!("{}: {e}", page.display()))?;
    Ok(lacks)
}

// The counts in force that the sampler moved by itself within `over`, by the lane's log: no set of anyone's, and so no trial.
fn steps(common: &Path, over: Period) -> Vec<Value> {
    let Ok(file) = std::fs::File::open(lane_dir(common).join("lane.jsonl")) else {
        return Vec::new();
    };
    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        // the log is large, so a line is parsed only where it can be one
        .filter(|l| l.contains("-auto\""))
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .filter(|l| l["event"] == "knob" && (over.0..over.1).contains(&at(l)))
        .map(|l| json!({"setting": l["knob"], "from": l["from"], "to": l["to"], "utc": l["utc"]}))
        .collect()
}

// Every other setting set within the trial's span, with what it does to the trial, who says so and why; and what spoils it.
fn changes(rows: &[Value], set: &Value, sheet: &Sheet) -> (Vec<Value>, Vec<String>) {
    let mut spoiled = Vec::new();
    let all = record::changes(rows, set)
        .map(|c| {
            let s = record::stand(rows, set, c, sheet);
            let by = if s.answered { "answered" } else { "the sheet: nobody answered" };
            if s.spoils {
                spoiled.push(format!("{}: {}", said(c), s.why));
            }
            json!({"setting": c["setting"], "from": c["from"], "to": c["to"], "utc": c["utc"], "is": if s.spoils { "spoils" } else { "goes-on" }, "why": s.why, "by": by})
        })
        .collect();
    (all, spoiled)
}

// What spoils a trial whose sheet names validation, by its `moves`: a hold of the lane turns it with nothing set, so no set tells of it.
pub fn validation_turned(
    sheet: &Sheet,
    moves: &[(f64, bool)],
    (before, after): (Period, Period),
) -> Option<String> {
    sheet.affected_by(conditions::VALIDATION)?;
    conditions::turned(
        conditions::ran(moves, before),
        conditions::ran(moves, after),
    )
    .then(|| "validation turned between the two sides".to_owned())
}

// What the session is told.
fn told(set: &Value, first: &[String], word: &str, figures: &Figures) -> String {
    let put = if first.is_empty() {
        "no kind put first".to_owned()
    } else {
        format!("{} put first", first.join(" and "))
    };
    let mut parts = Vec::new();
    for (f, c) in figures {
        if let Ok(c) = c {
            parts.push(format!("{} {:.1} to {:.1}", name(*f), c.before, c.after));
        }
    }
    format!(
        "the trial of {}, set {}: {word} ({put}; tasks an hour, a compiled task's minutes, a task's price in thousands of tokens and the reds of a hundred handed in, {}). Nothing is set back by itself: keep the value, or set it with its reason. All of it: make trials SET={}",
        said(set),
        text(set, "utc"),
        parts.join(", "),
        text(set, "setting")
    )
}

// The hours before a trial and after it, as they are worked on: without those that stood still, where its sheet leaves them out.
struct Sides {
    before: Vec<Period>,
    after: Vec<Period>,
    stood: Vec<Period>,
}

impl Sides {
    fn of(place: &Place, rows: &[Value], sheet: &Sheet, (before, after): (Period, Period)) -> Self {
        let stood = if sheet.leaves_out {
            stood::within(&place.common, rows, (before.0, after.1))
        } else {
            Vec::new()
        };
        if stood.is_empty() {
            return Self {
                before: vec![before],
                after: vec![after],
                stood,
            };
        }
        Self {
            before: stood::worked(before, &stood),
            after: stood::worked(after, &stood),
            stood,
        }
    }
}

// The figures of a sheet over two sides.
fn figures_of(place: &Place, sheet: &Sheet, first: f64, sides: &Sides) -> Result<Figures, String> {
    let mut asked = vec![week_before(first)];
    asked.extend(sides.before.iter().chain(&sides.after));
    let all = held(&place.tree, &asked)?;
    let of = |matters, f| compared(&all, f, matters, (&sides.before, &sides.after));
    Ok(sheet
        .judged
        .iter()
        .map(|(f, matters)| (*f, of(matters, *f)))
        .collect())
}

// That the two sides stood at two power caps, where tasks landed judge the sheet of `figures`: how many land goes with the processor's speed, and
// the price of one does not.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
pub(super) fn caps_spoil(
    figures: &Figures,
    then: Option<&Load>,
    since: Option<&Load>,
) -> Option<String> {
    let landed = figures.iter().any(|(f, _)| *f == Figure::All);
    machine_load::two_caps(then, since).filter(|_| landed)
}

// What is said in place of a next value from `now` on, where the two sides stood at two power caps.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
pub(super) fn cannot_say(now: f64, then: Option<&Load>, since: Option<&Load>) -> Option<String> {
    let caps = machine_load::two_caps(then, since)?;
    Some(format!("NEXT VALUE: CANNOT SAY from {now}, for {caps}."))
}

// The next value of a setting that stands at `now` and came there `from`, by its sheet's `lines`.
fn next_of(
    place: &Place,
    lines: &Lines,
    moved: (f64, f64),
    sides: &Sides,
    figures: &Figures,
) -> Value {
    let waits = next::waits(&place.common, [&sides.before, &sides.after]);
    let memory = next::memory(&place.common, &sides.after);
    next::value(lines, moved, waits, memory, figures)
}

// The next value of `setting` by any two spans of hours (`make place-waits`), and the hours left out of them.
pub fn asked(place: &Place, setting: &str, spans: (Period, Period)) -> Result<String, String> {
    let (page, sheet) = Sheet::of(&place.tree, setting)?;
    let lines = sheet
        .next
        .ok_or_else(|| format!("the sheet {page} names no next value"))?;
    let rows = record::rows(&place.common);
    let last = record::sets(&rows)
        .filter(|s| s["setting"] == setting)
        .last();
    let now = karo_lane_facts::knobs::value(&place.tree, setting)?;
    let now = next::number(&json!(now)).ok_or_else(|| format!("{setting} is no number"))?;
    let from = last.and_then(|s| next::number(&s["from"])).unwrap_or(now);
    let sides = Sides::of(place, &rows, &sheet, spans);
    let of = |side: &[Period]| machine_load::over(&place.common, side);
    let (then, since) = (of(&sides.before), of(&sides.after));
    let load = machine_load::compared(then.as_ref(), since.as_ref());
    let figures = figures_of(place, &sheet, spans.0 .0, &sides)?;
    let next = next_of(place, &lines, (from, now), &sides, &figures);
    Ok(format!(
        "{}\n{load}\n{}",
        cannot_say(now, then.as_ref(), since.as_ref())
            .unwrap_or_else(|| text(&next, "said").to_owned()),
        left_out(&sides.stood)
    ))
}

// The fixed compile over any two spans of hours (`make fixed-compile`), those that stood still left out as at a look.
pub fn fixed_compile(place: &Place, (before, after): (Period, Period)) -> Result<String, String> {
    let rows = record::rows(&place.common);
    let stood = stood::within(&place.common, &rows, (before.0, after.1));
    let [b, a] = [before, after].map(|p| stood::worked(p, &stood));
    let told = fixed::compared(&place.common, [&b, &a])
        .ok_or("under ten minutes of the sampler's lines on a side, hours stood still left out")?;
    Ok(format!("{}\n{}", text(&told, "said"), left_out(&stood)))
}

// The hours left out, in words.
fn left_out(stood: &[Period]) -> String {
    let each: Vec<String> = stood.iter().map(|p| hours(*p)).collect();
    if each.is_empty() {
        "No hours stood still.\n".to_owned()
    } else {
        format!(
            "Left out, for the runner or the builders stood still: {}.\n",
            each.join(", ")
        )
    }
}

// One trial judged: its line.
fn judged(place: &Place, rows: &[Value], set: &Value, now: f64) -> Result<Value, String> {
    let (_, sheet) = Sheet::of(&place.tree, text(set, "setting"))?;
    let (before, after) = (record::before(rows, set, &sheet), record::after(set));
    let first = record::first(rows, set);
    let sides = Sides::of(place, rows, &sheet, (before, after));
    let figures = figures_of(place, &sheet, before.0, &sides)?;
    let (changes, mut spoiled) = changes(rows, set, &sheet);
    let moves = conditions::validation(&place.common);
    spoiled.extend(validation_turned(&sheet, &moves, (before, after)));
    let of = |side: &[Period]| machine_load::over(&place.common, side);
    let (then, since) = (of(&sides.before), of(&sides.after));
    spoiled.extend(caps_spoil(&figures, then.as_ref(), since.as_ref()));
    let verdict = verdict(&figures, &first);
    let unread = (!spoiled.is_empty())
        .then(|| format!("spoiled by {}", spoiled.join("; ")))
        .or_else(|| too_short(&sides.before, &sides.after));
    let moved = next::number(&set["from"]).zip(next::number(&set["to"]));
    let next = sheet
        .next
        .filter(|_| unread.is_none())
        .zip(moved)
        .map(|(lines, moved)| next_of(place, &lines, moved, &sides, &figures));
    let (word, why, tell) = if let Some(why) = unread {
        ("NOT JUDGED".to_owned(), why, None)
    } else {
        let says = next.as_ref().map(|n| text(n, "said"));
        let tell = (verdict.tell || says.is_some()).then(|| {
            let said = told(set, &first, &verdict.word, &figures);
            says.map_or_else(|| said.clone(), |n| format!("{n} {said}"))
        });
        (verdict.word, String::new(), tell)
    };
    let mut lacks = Vec::new();
    if !page(&place.common, set, "before").is_file() {
        lacks = kept(place, &sheet, set, &Side::Before(before))?;
    }
    lacks.extend(kept(place, &sheet, set, &Side::After(before, after))?);
    // said and not judged by: the load a setting brings is part of what its trial is to show
    let load = machine_load::compared(then.as_ref(), since.as_ref());
    let stood: Vec<String> = sides.stood.iter().map(|p| hours(*p)).collect();
    let asks_fixed = sheet.commands.iter().any(|c| c.starts_with(fixed::COMMAND));
    let fixed = asks_fixed
        .then(|| fixed::compared(&place.common, [&sides.before, &sides.after]))
        .flatten();
    let tell = tell.map(|t| format!("{t} {load}"));
    let tell = tell.map(|t| match &fixed {
        Some(f) => format!("{t} {}", text(f, "said")),
        None => t,
    });
    Ok(json!({
        "trial": set["trial"], "setting": set["setting"], "from": set["from"], "to": set["to"], "set": set["utc"], "looked": stamp(now),
        "why_set": set["why"], "first": first, "others": set["others"], "before": hours(before), "after": hours(after),
        "figures": shown(&figures), "changes": changes, "steps": steps(&place.common, (before.0, after.1)), "stood": stood, "next": next, "asks_next": sheet.next.is_some(), "lacks": lacks, "load": load, "fixed_compile": fixed, "asks_fixed": asks_fixed, "rests_on": super::settled::rests_on(place, set, after), "word": word, "why": why, "tell": tell,
    }))
}

// The line of a trial put in the repository's log, once.
fn in_the_repository(place: &Place, line: &Value) -> Result<(), String> {
    let file = record::kept(&place.tree);
    if record::lines(&file)
        .iter()
        .any(|l| l["trial"] == line["trial"])
    {
        return Ok(());
    }
    append(&file, line)
}

// The time to which a look due at `now` is put off: by as much as stood still since the set, a day at most; none where it is not.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
fn put_off(place: &Place, rows: &[Value], set: &Value, now: f64) -> Option<f64> {
    let (_, sheet) = Sheet::of(&place.tree, text(set, "setting")).ok()?;
    if !sheet.leaves_out {
        return None;
    }
    let (from, planned) = (at(set), karo_os::iso::epoch(text(set, "planned")));
    let stood = stood::long(&stood::within(&place.common, rows, (from, now)));
    let later = (planned + stood).min(planned + GIVEN_UP_S);
    // a minute is no hour at work
    (later - now >= 60.0).then_some(later)
}

// Every trial due at `now` looked at, each by itself; what was found, and what could not be read. The log's line is written last, so a
// look cut short is taken again.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
pub fn look(place: &Place, now: f64) -> (String, String) {
    let log = record::log(&place.common);
    let rows = record::rows(&place.common);
    let (mut out, mut failed) = (String::new(), String::new());
    for set in record::open(&rows).filter(|s| look_at(s) <= now) {
        if let Some(later) = put_off(place, &rows, set, now) {
            let row = json!({"event": "later", "trial": set["trial"], "utc": stamp(now), "look_at": stamp(later), "why": "the runner or the builders stood still"});
            match append(&log, &row) {
                Ok(()) => {
                    let _ = writeln!(out, "{}: put off to {}", said(set), stamp(later));
                }
                Err(why) => failed += &format!("trials: {}: {why}\n", said(set)),
            }
            continue;
        }
        let line = judged(place, &rows, set, now).or_else(|why| {
            // one that no later look can read either is not asked for ever
            if now - look_at(set) < GIVEN_UP_S {
                return Err(why);
            }
            Ok(json!({"trial": set["trial"], "setting": set["setting"], "from": set["from"], "to": set["to"], "set": set["utc"], "looked": stamp(now), "first": set["first"], "word": "NOT JUDGED", "why": why}))
        });
        // the look takes minutes, and the trial may have been closed in them: by hand, or by a second set
        if record::closed(&record::rows(&place.common), set).is_some() {
            let _ = writeln!(out, "{}: closed while it was looked at", said(set));
            continue;
        }
        let done = line.and_then(|line| {
            in_the_repository(place, &line)?;
            let mut last = line.clone();
            last["event"] = json!("look");
            last["utc"] = json!(stamp(now));
            append(&log, &last)?;
            Ok(line)
        });
        match done {
            Ok(line) => {
                let _ = writeln!(out, "{}: {}", said(set), text(&line, "word"));
            }
            Err(why) => {
                let _ = writeln!(
                    failed,
                    "trials: {} set {} has no look: {why}",
                    said(set),
                    stamp(at(set))
                );
            }
        }
    }
    (out, failed)
}

#[cfg(test)]
mod reached_tests {
    use super::*;

    // Catches a judged trial told without the kinds put first.
    // Asserts SETTING_CHANGED_WITHOUT_TASK.trial_looked_at.
    #[test]
    fn the_kinds_put_first_are_told() {
        let set = json!({"setting": "builders", "from": "4", "to": "8"});
        let first = ["compiled".to_owned(), "research".to_owned()];
        let said = told(&set, &first, "KEPT", &Figures::new());
        assert!(said.contains("(compiled and research put first;"), "{said}");
    }
}
