// The session's view on what a setting should be, told to the GM with the setting's page unread (S2892). On 2026-12-29 it told him that more
// compiler places would not help, on load and an old trial, and then offered a test of its own, where the page says: set it, and take the look.
//
// Asked from the Stop's background check beside `lapse.rs`, and held as that is: the session wakes, the Stop is never refused. Four steps, the cheap
// ones first. The message must hold a word of a setting and one of moving it (`NAMED`, `MOVED`). The small model lists the views in it
// (`setting/read.txt`). A view whose setting's page the session opened and whose past trials it
// asked for in the `HOURS` before is left. The large model rules on each that is left (`setting/confirm.txt`): on kept messages the small one alone was wrong in
// about half of its wakes. The prompts, the models and the words are the measured ones, so a change to any is measured again the same way
// (`docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2026-12-29/s2892-setting-views/`).

use std::path::Path;

use fancy_regex::Regex;
use serde_json::Value;

use super::lapse::{Reader, FAILED, LARGE, SMALL};
use super::{backward_where, is_gm_message, matches_any, may_be_gm, names, re};
use karo_base::state::field;
use karo_lane_facts::knobs::list::{Knobs, Place, SHEETS};
use karo_os::iso::parse;
use karo_text::regex::Lazy;

const READ: &str = include_str!("setting/read.txt");
const CONFIRM: &str = include_str!("setting/confirm.txt");

// The rule its firings are logged under.
pub(super) const RULE: &str = "setting-page-unread";

// How long a page opened, or past trials asked for, stand for what is said of the setting: about a day's work on one matter.
// PROCESS: GUESS
const HOURS: f64 = 12.0;
// How much of what a setting does the first read is given, in characters.
// PROCESS: GUESS
const SETS_CHARS: usize = 130;

static NAMED: Lazy = Lazy::new(
    |_| true,
    || {
        re(
            r"(?i)\b(builders?|slots?|places|compil\w+ at once|effort|trees|memory limit|restart|judged)\b|`[a-z]+-[a-z-]+`",
        )
    },
);
static MOVED: Lazy = Lazy::new(
    |_| true,
    || {
        re(
            r"(?i)\b(raise|raising|lower|lowering|more|fewer|higher|try|trial|test|replay|should|worth|keep|stay|move|set|go (up|down|back)|increase|help)\b",
        )
    },
);

// A view the message states on a setting.
#[derive(Debug, PartialEq)]
pub(super) struct View {
    pub(super) setting: String,
    // the page's name, and what the setting does
    page: String,
    sets: String,
    pub(super) sentence: String,
    pub(super) held: bool,
}

// The settings the first read is given, one a line: every one that is ever moved.
fn list(knobs: &Knobs) -> String {
    let rows = knobs.names().filter_map(|n| knobs.knob(n).ok());
    let moved = rows.filter(|k| !matches!(k.place, None | Some(Place::Never(_))));
    let line = |name: &str, sets: &str| {
        let sets: String = sets.chars().take(SETS_CHARS).collect();
        format!("- `{name}`: {sets}")
    };
    let lines: Vec<String> = moved.map(|k| line(&k.name, &k.sets)).collect();
    lines.join("\n")
}

// The views of a first read's reply, one a setting, each with the page it is judged by; one that is never moved has none.
fn views(read: &Value, knobs: &Knobs) -> Vec<View> {
    let mut found: Vec<View> = Vec::new();
    let listed = read.get("views").and_then(Value::as_array);
    for row in listed.into_iter().flatten() {
        let (setting, sentence) = (field(row, "setting"), field(row, "sentence").trim());
        let Ok(knob) = knobs.knob(setting) else {
            continue;
        };
        let page = match knob.place {
            Some(Place::Sheet(page)) => page,
            Some(Place::General) => "general".to_owned(),
            _ => continue,
        };
        if !sentence.is_empty() && !found.iter().any(|v| v.setting == setting) {
            found.push(View {
                setting: setting.to_owned(),
                page,
                sets: knob.sets,
                sentence: sentence.to_owned(),
                held: false,
            });
        }
    }
    found
}

// What the session's own calls of the `HOURS` before `now` were given, one text a call that names a page or a setting's command.
fn calls(transcript: &str, now: f64) -> Vec<String> {
    let mut found = Vec::new();
    let since = now - HOURS * 3600.0;
    let of_ours = |raw: &[u8]| {
        names(raw, r#""type":"tool_use""#)
            && [SHEETS, "settled", "SET="].iter().any(|w| names(raw, w))
    };
    // the GM's messages are read for their time alone, which ends the way back
    let _ = backward_where(
        transcript,
        &|raw| of_ours(raw) || may_be_gm(raw),
        &mut |rec| {
            if parse(field(rec, "timestamp")).is_some_and(|at| at < since) {
                return true;
            }
            if is_gm_message(rec) {
                return false;
            }
            let blocks = rec.pointer("/message/content").and_then(Value::as_array);
            let uses = blocks
                .into_iter()
                .flatten()
                .filter(|b| field(b, "type") == "tool_use");
            found.extend(uses.map(|b| b["input"].to_string()));
            false
        },
    );
    found
}

// Whether `calls` hold both of what a view rests on: the page opened and `make settled` asked of the setting. A set of it does both, since
// it opens the page's trial and prints what is settled.
fn looked_up(view: &View, calls: &[String]) -> bool {
    let name = fancy_regex::escape(&view.setting);
    let has = |pattern: &str| {
        let pattern: Regex = re(pattern);
        calls.iter().any(|c| pattern.is_match(c).unwrap_or(false))
    };
    let page = format!("{SHEETS}/{}.md", view.page);
    let read = calls.iter().any(|c| c.contains(&page));
    let asked = has(&format!(r"\bsettled\b[^|;]*\bSET={name}(?![\w-])"));
    has(&format!(r"\btiers\b[^|;]*\bSET={name}=")) || (read && asked)
}

// Whether `message` holds a word of a setting and one of moving it.
pub(super) fn speaks(message: &str) -> bool {
    matches_any(&NAMED, message) && matches_any(&MOVED, message)
}

// Puts in `views` each view of `message` that nothing was looked up for, ruled on; an Err where a read failed, what was ruled on before it kept.
pub(super) fn judge(
    message: &str,
    (clone, transcript, now): (&Path, &str, f64),
    read: Reader,
    out: &mut Vec<View>,
) -> Result<(), &'static str> {
    if !speaks(message) {
        return Ok(());
    }
    let Ok(knobs) = Knobs::of(clone) else {
        return Err("the list of the settings does not read");
    };
    let given = format!("THE SETTINGS:\n{}\n\nTHE MESSAGE:\n{message}", list(&knobs));
    let first = read(SMALL, READ, &given).ok_or(FAILED)?;
    let found = views(&first, &knobs);
    if found.is_empty() {
        return Ok(());
    }
    let calls = calls(transcript, now);
    for mut view in found.into_iter().filter(|v| !looked_up(v, &calls)) {
        let about = format!(
            "THE MESSAGE:\n{message}\n\nTHE SETTING: {}\n- `{}`: {}\nTHE SENTENCE:\n{}",
            view.setting, view.setting, view.sets, view.sentence
        );
        let said = read(LARGE, CONFIRM, &about).ok_or(FAILED)?;
        view.held = field(&said, "verdict") == "HOLD";
        out.push(view);
    }
    Ok(())
}

// What the session is told of the views held; none where none was.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.view_from_the_page
pub(super) fn told(views: &[View]) -> Option<String> {
    let held: Vec<&View> = views.iter().filter(|v| v.held).collect();
    if held.is_empty() {
        return None;
    }
    let said: Vec<String> = held.iter().map(|v| format!("  {}", v.sentence)).collect();
    let steps: Vec<String> = held
        .iter()
        .map(|v| {
            format!(
                "  cat {SHEETS}/{}.md; make settled SET={}",
                v.page, v.setting
            )
        })
        .collect();
    Some(format!(
        "SETTING'S PAGE UNREAD: your last message gives the GM your own view on a setting, or offers a trial of one:\n{}\nRead how it is judged and what past trials settled:\n{}\nThen do as the page says:\n  - SETTLED: set the value by that answer, with no trial.\n  - OWED AGAIN or NEVER TRIED: set it (`make tiers SET=<setting>=<value> REASON=\"<why>\"`), and the look is taken by itself. No test apart from the page.\nTell him only what that changes in what you said.",
        said.join("\n"),
        steps.join("\n")
    ))
}

#[cfg(test)]
mod tests;
