// WHAT A TASK WILL SAVE, asked of a filing that names a cost. The queue ranks a task by its benefit in proportion, whatever its kind, and a
// task that says none is started as if its size were nothing: S2277 and S2278, 653 and 790 builders' minutes in two days, were filed with
// the minutes in their titles and no benefit, and nobody was asked. [`super::benefit`] asks performance work; this asks the rest.
//
// Asked where its words give a cost in minutes, hours or tokens, or name a step of the builders that a reader refused, or its types name
// Speed-up or Token-efficiency. A cost named is mostly what a fault or the work took and not what the task saves, so a no with its reason
// is an answer: `BENEFIT=no:"<why>"`. Work typed as saving has no such no, and says `BENEFIT_OK=` where its size is unknown.
//
// Where the refused step's row gives its minutes a day, the line to run again holds them, and the filer lets them stand or changes them.
//
// Not asked: a program's filing, which has nobody to ask and gives what it knows by itself (a refused step's row, `readers::saving` of the
// checks), and one that has its benefit.
//
// Each filing so refused is a row of the guard log (`make guard-log GUARD=task-add`), `benefit:asked`.
// PROCESS: BUILDER_SCHEDULING_POLICY.perf_by_benefit

use std::path::Path;

use karo_gate_plan::plan::questions::{SPEED, TOKEN};
use karo_queue::builder_queue::policy::benefit::UNKNOWN;
use karo_text::py_text::strip;
use karo_text::regex::Lazy;
use serde_json::Value;

use super::asks::Asks;
use super::could::{holds, holds_a_time};
use super::{own_file, record, speed_up};
use crate::re;
use crate::tick::Env;
use crate::Reply;

// The field of a task's header.
pub(super) const FIELD: &str = "benefit";
const STEPS: &str = "rust/gate/crates/checks/builder-steps.json";

// A figure in minutes or hours. One after `in`, `over`, `under` and the like is a stretch or a limit and no cost, and so is one that
// `or more` follows. `16h` is an hour of the clock.
pub(super) static MINUTES: Lazy = Lazy::new(holds_a_time, || {
    re(concat!(
        r"(?i)(?<![\w.,:-])(?<!\b(?:in|at|by|of) )(?<!\b(?:for|the) )(?<!\b(?:over|last|past|than|each|to a) )",
        r"(?<!\b(?:after|every|under|first) )(?<!\bspanning )(?<!\bwithin )",
        r"\d[\d,]*(?:\.\d+)?(?:[ -]?(?:(?:builders?|sessions?|agents?|processor|process|build|wall|clock)['’]?[ -])?(?:minutes?|min|hours?)| h)\b",
        r"(?! or (?:more|over))",
    ))
});

// A count of tokens, or a part of a week's spend.
pub(super) static TOKENS: Lazy = Lazy::new(
    |said| holds(said, &["token", "week"]),
    || {
        re(
            r"(?i)\d[\d,.]* ?(?:[km]|thousand|million)?(?: \w+)? tokens?\b|\d[\d.]* ?(?:%|percent) of (?:a|the|one) week",
        )
    },
);

// The step of the builders that `said` names, as its row writes it or with a dash or nothing for its colon, which no title holds, which its reader refused, and the minutes a day that it takes; `steps` is
// the text of the list. The dearest, where it names several.
fn refused_step(said: &str, steps: &str) -> Option<(String, f64)> {
    let read: Value = serde_json::from_str(steps).unwrap_or_default();
    let bare = |text: &str| text.replace(':', "").replace(" - ", " ");
    let said = bare(said);
    let rows = read["steps"].as_array()?.iter();
    let named = rows.filter(|row| row["judged"]["verdict"] == "refuse");
    let priced = named.filter_map(|row| {
        let step = row["step"]
            .as_str()
            .filter(|step| said.contains(&bare(step)))?;
        let minutes = row["minutes_day"].as_f64().filter(|n| *n > 0.0)?;
        Some((step.to_owned(), minutes))
    });
    priced.max_by(|a, b| a.1.total_cmp(&b.1))
}

// Does `types` name a type of work that is there to save?
fn saves(types: &str) -> bool {
    let is = |of: &str| types.split(',').any(|t| t.trim().eq_ignore_ascii_case(of));
    is(SPEED) || is(TOKEN)
}

// What the filing in `root` is told where it owes its saving, and what the line to run again has for `BENEFIT=`; none where it owes none.
// `said` is all its words and `types` its types.
fn owed(root: &Path, said: &str, types: &str, env: Env) -> Option<(String, String)> {
    let steps = std::fs::read_to_string(root.join(STEPS)).unwrap_or_default();
    let step = refused_step(said, &steps);
    let cost = || {
        [&MINUTES, &TOKENS]
            .into_iter()
            .find_map(|form| form.find_iter(said).next().and_then(Result::ok))
    };
    let why = if let Some((step, minutes)) = &step {
        format!("it names \"{step}\", a refused step that takes builders {minutes} min/day")
    } else if saves(types) {
        format!("it is filed as TYPE=\"{types}\"")
    } else {
        format!("its words name a cost, \"{}\"", cost()?.as_str().trim())
    };
    let given = env("TASK_BENEFIT").unwrap_or_default();
    let (no, place) = if !saves(types) {
        (
            "; where it saves nothing, BENEFIT=no:\"<why>\"",
            "<n min/day or n %/week, source; or no:why>",
        )
    } else if speed_up::said_no(strip(&given)) {
        (
            "; a no does not go with that type",
            "<n min/day or n %/week, source>",
        )
    } else {
        ("", "<n min/day or n %/week, source>")
    };
    let place = step.map_or(place.to_owned(), |(step, minutes)| {
        format!("{minutes} min/day, the row of {step}")
    });
    Some((
        format!("{why}: what will the task save, which ranks it? The saving, not the size of what it works on: BENEFIT=\"<n> min/day, <source>\", of tokens \"<n> %/week, <source>\" (1 is some 28 M tokens of price, S2860), both as \"<n> min/day + <n> %/week, <source>\", GUESS a source; a size nobody knows, BENEFIT_OK=\"<why>\"{no}"),
        place,
    ))
}

// The `benefit` field that the filing writes beside what its title carries, "" for none, its refusal kept in `asks`. `title` is the task's,
// `said` all its words, `types` its types, and `has` whether it carries a benefit or is performance work, which was asked.
pub(super) fn asked(
    root: &Path,
    (title, said): (&str, &str),
    (types, has): (&str, bool),
    asks: &mut Asks,
) -> String {
    let env = asks.env();
    let program = speed_up::by_program(env) || speed_up::by_watchdog(env);
    let no = speed_up::said_no(strip(&env("TASK_BENEFIT").unwrap_or_default()));
    // a benefit that is malformed is refused already, with its form
    let answered = !asks.lacks("BENEFIT") && !(no && saves(types));
    if has || answered {
        return String::new();
    }
    if program {
        let unknown = super::unknown(env).unwrap_or(false);
        return if unknown { UNKNOWN } else { "" }.to_owned();
    }
    let Some((why, place)) = owed(root, said, types, env) else {
        return String::new();
    };
    let unknown: Result<bool, Reply> = super::unknown(env);
    if matches!(unknown, Ok(true)) {
        return UNKNOWN.to_owned();
    }
    record("refused", title, "benefit:asked");
    asks.or(unknown.map(|_| ()), &[], || ());
    asks.or(Err(own_file::refusal(&why)), &[], || ());
    asks.part("BENEFIT", place);
    String::new()
}
