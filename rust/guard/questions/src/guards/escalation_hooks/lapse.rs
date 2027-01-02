// The session's message to the GM read by a model for four things (S2916, S3100): a question or an offer that says not why the session could not
// decide it, a promise of a lasting change that nothing holds, a fault named with nothing that mends it, and a lapse of the session's memory or
// attention with nothing that does it the next time, be this one case mended. The word patterns that held
// the first two at the Stop were right 17 times in 44 (2026-12-28T05Z to 12-29T19Z), and each wrong hold was a turn on the GM's screen.
//
// It is asked from the Stop's background check (`karo-guard --idle-check`), never at the Stop itself: a read takes some seconds, the
// Stop's guards together have one (`timing::STOP_BUDGET_SECS`), and the message is before the GM by then either way.
//
// Two steps, both by the small model at low effort, given the message alone. The first (`lapse/read.txt`) lists what the message says of each of the
// four with the words that answer it. A question or an offer with none wakes the session. A promise, a fault or a lapse with none is put to the second
// (`lapse/confirm.txt`), which rules on that one flag, and what it passes wakes nobody and goes to the guard log. A question is not asked about
// twice: the second read passed 2 of 10 of the fainter ones that the first had rightly listed. A sentence held that points back to an earlier
// message is ruled on once more with those messages at hand (`lapse/earlier.rs`). The prompts, the model and the effort are
// the measured ones, so a change to any is measured again the same way
// (`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/`: `2026-12-29T20-00-00Z/` for the design, `2026-12-29T20-45-00Z/` for the first prompt,
// `2026-12-30T17-00-00Z/` for the lapse that can happen again; `measurements/2026-12-31/s3412-slips/` for a thing told as done that was not). The examples in `lapse/read.txt` are of real messages, but one passing twin, and none of them is of a message it is tried on.
//
// A message that answers the GM is read, and of the others those alone in which the word patterns see a question, an offer, a promise or a slip
// that the session owns (`lapse/slip.rs`, S3412); for a view on a setting (`setting.rs`) every one with its words is.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::promise::{self, CHANGE};
use super::{
    backward, complaint, filtered_since_gm, how, judge_ask, kept_ids, message_key, miss, setting,
    top_of,
};
use karo_base::state::field;
use karo_lane_facts::knobs::{clone_of, value};
use karo_lane_facts::short_reads::{self, Asker};
use karo_os::iso::now;
use karo_os::log;
use karo_os::session::Session;
use karo_records::gm_questions;

mod earlier;
mod slip;

const READ: &str = include_str!("lapse/read.txt");
const CONFIRM: &str = include_str!("lapse/confirm.txt");

// One of the four things a message is read for.
struct Kind {
    // its list in the first read's reply, and the field of a row that answers it
    list: &'static str,
    answer: &'static str,
    // what the second read is told the flag is; None for a kind held on the first read alone
    name: Option<&'static str>,
    // the rule a hold is logged under
    rule: &'static str,
    // what the session is told of the sentences held: before them, and after
    told: [&'static str; 2],
}

// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
// PROCESS: GM_ESCALATIONS_FILTERED.offer_significant
// PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_mended
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_not_repeated
const KINDS: [Kind; 4] = [
    Kind {
        list: "questions",
        answer: "why",
        name: None,
        rule: QUESTION,
        told: [
            "QUESTION WITHOUT ITS REASON: your last message leaves this to the GM and says not why you could not decide it",
            "Decide it if you can, and tell him it is decided. If you cannot, tell him why: the decision or rule you looked up (its name) that does not cover it, or what he authorized that does not reach it.",
        ],
    },
    Kind {
        list: "promises",
        answer: "held_by",
        name: Some("promise"),
        rule: "promise-unheld",
        told: [
            "PROMISE WITH NOTHING TO HOLD IT: your last message promises the GM a lasting change in how you work",
            "Tell him in a line what holds it: the task, the tool, the setting or the written rule. Nothing does: file one, or say that it is an intention and no guarantee.",
        ],
    },
    Kind {
        list: "problems",
        answer: "mended_by",
        name: Some("problem"),
        rule: LAPSE,
        told: [
            "NO FIX NAMED: your last message to the GM states this and says nothing that mends it",
            "Tell him now, in a line or two for each: the fix in hand, the task that holds it, or why nothing is owed.\nNo task yet: `make task-add F=<feature> KIND=<kind>/tooling PRIORITY=no TITLE=\"<what mends it>\" DESCRIPTION=\"<to know a duplicate>\"`.",
        ],
    },
    Kind {
        list: "repeats",
        answer: "next_time",
        name: Some("repeat"),
        rule: REPEAT,
        told: [
            "IT CAN HAPPEN AGAIN: your last message to the GM owns this, and names nothing that will do it for you next time",
            "This one case mended is no answer: the like will come again unseen. Tell him in a line what will do it: a task, a tool, a setting or a written rule, or why nothing is owed.\nNo task yet: `make task-add F=<feature> KIND=<kind>/tooling PRIORITY=no TITLE=\"<what will do it>\" DESCRIPTION=\"<to know a duplicate>\"`.",
        ],
    },
];

// The two sizes of reader, which a [`Reader`] is asked for; [`model_of`] says which model each is.
pub(super) const SMALL: &str = "small";
pub(super) const LARGE: &str = "large";

// The rules three of the kinds are logged under.
const QUESTION: &str = "question-unreasoned";
const LAPSE: &str = "lapse-unmended";
const REPEAT: &str = "lapse-can-recur";
// The rule of a correction of the GM's that no question is named for.
const UNNAMED: &str = "question-unnamed";
// The rule of a complaint of the GM's.
const COMPLAINT: &str = "complaint-open";

// The longest a read is waited for, about four times the longest of the trial's.
// PROCESS: GUESS
const LIMIT: Duration = Duration::from_secs(60);
// How much of the message (its start) a read is given, in characters.
// PROCESS: GUESS
const MESSAGE_CHARS: usize = 30_000;

// The model that reads at `size`, by the settings `lapse-small-model` and `lapse-large-model` of the clone holding `tree`; the
// measured model where the record does not read.
fn model_of(tree: &Path, size: &str) -> String {
    let (knob, measured) = if size == SMALL {
        ("lapse-small-model", "sonnet")
    } else {
        ("lapse-large-model", "opus")
    };
    let common = karo_text::layout::common_dir(tree);
    let set = common.and_then(|c| value(&clone_of(&c), knob).ok());
    set.unwrap_or_else(|| measured.to_owned())
}

// A model's answer, by its size, to a system prompt and a prompt; None where the read failed.
pub(super) type Reader<'a> = &'a dyn Fn(&str, &str, &str) -> Option<Value>;

// The words of a record's content: a string, or its blocks of text.
fn text_of(content: &Value) -> String {
    if let Value::String(s) = content {
        return s.clone();
    }
    let blocks = content.as_array().into_iter().flatten();
    let texts: Vec<&str> = blocks
        .filter(|b| field(b, "type") == "text")
        .map(|b| field(b, "text"))
        .collect();
    texts.join("\n")
}

// The words of a human's prompt in `rec`, typed or queued while the session worked; None for any other record.
pub(super) fn human(rec: &Value) -> Option<String> {
    let (from, words) = if field(rec, "type") == "user" {
        (rec, rec.pointer("/message/content")?)
    } else {
        let queued = rec.get("attachment")?;
        (queued, queued.get("prompt")?)
    };
    let kind = from.pointer("/origin/kind").and_then(Value::as_str);
    (kind == Some("human")).then(|| text_of(words))
}

// What the GM wrote in the turn that `said` ends, oldest first, each message with its time, and the message he was answering; None where he
// wrote nothing in it. The turn is read back from the
// transcript's end to the final message before `said`, so a message written again after a refused Stop is not read a second time.
pub(super) fn asked_by_gm(transcript: &str, said: &str) -> Option<(Vec<(String, String)>, String)> {
    let (mut words, mut before) = (Vec::new(), String::new());
    let _ = backward(transcript, &mut |rec| {
        let own = human(rec).filter(|w| !w.trim().is_empty());
        words.extend(own.map(|w| (complaint::moment::utc(rec), w)));
        let stop = rec.pointer("/message/stop_reason").and_then(Value::as_str);
        let text = rec
            .pointer("/message/content")
            .map(text_of)
            .unwrap_or_default();
        let ended =
            stop == Some("end_turn") && !text.trim().is_empty() && !said.contains(text.trim());
        if ended {
            before = text;
        }
        ended
    });
    words.reverse();
    (!words.is_empty()).then_some((words, before))
}

// Whether `line` is an `..._OK` line, written for another check and not for the GM.
fn marker(line: &str) -> bool {
    let line = line.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
    let word = line.split(|c: char| !(c.is_ascii_uppercase() || c == '_'));
    word.into_iter().next().is_some_and(|w| w.ends_with("_OK"))
}

// The message as a read is given it.
fn shown(message: &str) -> String {
    let kept: Vec<&str> = message.lines().filter(|l| !marker(l)).collect();
    kept.join("\n").trim().chars().take(MESSAGE_CHARS).collect()
}

// The JSON object in a reply, which a model may set in a fence or in words.
fn object(reply: &str) -> Option<Value> {
    let (from, to) = (reply.find('{')?, reply.rfind('}')?);
    serde_json::from_str(reply.get(from..=to)?).ok()
}

// One read by `model`, its tokens kept for the clone holding `tree` ([`short_reads`]).
fn claude(tree: &Path, size: &str, system: &str, prompt: &str) -> Option<Value> {
    let by = Asker {
        name: short_reads::OF_MESSAGES,
        model: &model_of(tree, size),
        // no setting: the effort is the measured one of each size's readings, with their prompts, and no one moves it alone
        effort: Some(if size == SMALL { "low" } else { "medium" }),
        limit: LIMIT,
    };
    object(&short_reads::ask(tree, &by, system, prompt)?)
}

// The sentences of a first read's list of `kind` that nothing in the message answers, in its order, each once.
fn unanswered(read: &Value, kind: &Kind) -> Vec<String> {
    let mut bare: Vec<String> = Vec::new();
    let listed = read.get(kind.list).and_then(Value::as_array);
    for row in listed.into_iter().flatten() {
        let answer = field(row, kind.answer).trim().trim_end_matches('.');
        let sentence = field(row, "sentence").trim();
        let open = answer.is_empty() || answer.eq_ignore_ascii_case("none");
        if open && !sentence.is_empty() && !bare.iter().any(|b| b == sentence) {
            bare.push(sentence.to_owned());
        }
    }
    bare
}

pub(super) const FAILED: &str = "a read failed or gave no JSON";

// A sentence the first read flagged: its kind, and whether it is held.
struct Flag {
    kind: &'static Kind,
    sentence: String,
    held: bool,
}

// Puts in `flags` each sentence of `message` flagged and ruled on, but the questions that `settled` names; an Err where a read failed, what
// was ruled on before it kept.
fn judge(
    message: &str,
    read: Reader,
    settled: &dyn Fn(&str) -> bool,
    flags: &mut Vec<Flag>,
) -> Result<(), &'static str> {
    let given = format!("THE MESSAGE:\n{message}");
    let first = read(SMALL, READ, &given).ok_or(FAILED)?;
    for kind in &KINDS {
        for sentence in unanswered(&first, kind) {
            if kind.rule == QUESTION && settled(&sentence) {
                continue;
            }
            // a lapse with nothing that mends it is told once, as that
            if flags.iter().any(|f| f.held && f.sentence == sentence) {
                continue;
            }
            let held = match kind.name {
                None => true,
                Some(name) => {
                    let about = format!("{given}\n\nTHE FLAG: a {name}\nTHE SENTENCE:\n{sentence}");
                    let said = read(SMALL, CONFIRM, &about).ok_or(FAILED)?;
                    field(&said, "verdict") == "HOLD"
                }
            };
            flags.push(Flag {
                kind,
                sentence,
                held,
            });
        }
    }
    Ok(())
}

// What the session is told of `flags`, a kind at a time; none where none was held.
fn told(flags: &[Flag], views: &[setting::View]) -> Option<String> {
    let of = |kind: &Kind| {
        let mine = flags.iter().filter(|f| f.held && f.kind.rule == kind.rule);
        let lines: Vec<String> = mine.map(|f| format!("  {}", f.sentence)).collect();
        let [before, after] = kind.told;
        (!lines.is_empty()).then(|| format!("{before}:\n{}\n{after}", lines.join("\n")))
    };
    let mut parts: Vec<String> = KINDS.iter().filter_map(of).collect();
    parts.extend(setting::told(views));
    if parts.is_empty() {
        return None;
    }
    parts.push(
        "A model read the message. Where it is wrong, do nothing and say nothing of this to him."
            .to_owned(),
    );
    parts.push(how::HOW.to_owned());
    Some(parts.join("\n\n"))
}

// Whether the sentence asked about has been put to the filter: every one where it read this turn's questions, else one that names a
// question of `kept`.
fn settling(filtered: bool, kept: &[String]) -> impl Fn(&str) -> bool + '_ {
    move |s| filtered || kept.iter().any(|k| gm_questions::holds(s, k))
}

// Whether the session's message `key` is taken to be read now, once each: the last is kept in `<git common dir>/lapse-read/<session>`.
// Where it cannot be kept the message is not read, since it could then be held at every Stop.
fn taken(clone: &Path, session: &str, key: &str) -> bool {
    let Some(common) = karo_text::layout::common_dir(clone) else {
        return false;
    };
    let dir = common.join("lapse-read");
    let file = dir.join(session);
    if std::fs::read_to_string(&file).is_ok_and(|k| k == key) {
        return false;
    }
    let _ = std::fs::create_dir_all(&dir);
    karo_os::file_swap::put(&file, key.as_bytes()).is_ok()
}

// The block for the Stop `input`, or None. Its caller, the idle check, has passed over a sub-agent's Stop and a headless session's.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
// PROCESS: GM_ESCALATIONS_FILTERED.offer_significant
// PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_mended
// PROCESS: GM_ESCALATIONS_FILTERED.lapse_not_repeated
// PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.view_from_the_page
#[must_use]
pub fn unmended(input: &Value) -> Option<String> {
    let id = field(input, "session_id");
    let said = field(input, "last_assistant_message");
    let message = shown(said);
    if id.is_empty() || message.is_empty() {
        return None;
    }
    let clone = top_of(Path::new(field(input, "cwd")))?;
    let by_gm = asked_by_gm(field(input, "transcript_path"), said);
    let promises = || promise::detect(&message).iter().any(|h| h.rule == CHANGE);
    let asked = by_gm.is_some()
        || judge_ask(input, &clone).is_some()
        || promises()
        || slip::owned(&message);
    // a view on a setting is looked for in every message, whoever started the turn: the one it was built for came in none of the GM's
    if !asked && !setting::speaks(&message) {
        return None;
    }
    if !taken(&clone, id, &message_key(input)) {
        return None;
    }
    let session = Session::from_input(input);
    let fire = |event, detail: &str, rule| {
        log::fire("escalation", event, detail, rule, input, &session);
    };
    let read = |size: &str, system: &str, prompt: &str| claude(&clone, size, system, prompt);
    // `escalation-check` has read this turn's questions, or kept the one a sentence names
    let filtered = filtered_since_gm(field(input, "transcript_path"));
    let kept = kept_ids(input, &clone);
    let settled = settling(filtered, &kept);
    let mut flags = Vec::new();
    if asked {
        if let Err(why) = judge(&message, &read, &settled, &mut flags) {
            fire("failed-open", why, LAPSE);
        }
    }
    // one that points back is ruled on again with what was said before it; a read that fails leaves it held
    let back = |f: &&mut Flag| f.held && earlier::points_back(&f.sentence);
    for f in flags.iter_mut().filter(back) {
        let at = (field(input, "transcript_path"), said);
        match earlier::answered(at, (f.kind.list, &f.sentence), &read) {
            Ok(answered) => f.held = !answered,
            Err(why) => fire("failed-open", why, f.kind.rule),
        }
    }
    for f in &flags {
        let event = if f.held { "blocked" } else { "permitted" };
        fire(event, &f.sentence, f.kind.rule);
    }
    // a view on a setting, told with the setting's page unread
    let mut views = Vec::new();
    let from = (&*clone, field(input, "transcript_path"), now());
    if let Err(why) = setting::judge(&message, from, &read, &mut views) {
        fire("failed-open", why, setting::RULE);
    }
    for v in &views {
        let event = if v.held { "blocked" } else { "permitted" };
        fire(
            event,
            &format!("{}: {}", v.setting, v.sentence),
            setting::RULE,
        );
    }
    // the GM's own words, read beside the session's: a row in a record, or in two, and no wake
    if let Some((wrote, before)) = by_gm {
        let texts: Vec<&str> = wrote.iter().map(|(_, w)| w.as_str()).collect();
        if let Err(why) = miss::heard(&clone, &texts.join("\n"), &before, &read) {
            fire("failed-open", why, UNNAMED);
        }
        if let Err(why) = complaint::heard::heard(&clone, &wrote, &before, &read) {
            fire("failed-open", why, COMPLAINT);
        }
    }
    told(&flags, &views)
}

#[cfg(test)]
mod tests;
