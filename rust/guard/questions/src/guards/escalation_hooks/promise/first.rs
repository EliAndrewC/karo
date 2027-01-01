// PROCESS: BUILDER_SCHEDULING_POLICY.priority_asked
//
// A TASK SAID TO GO FIRST THAT THE PRIORITY'S LIST LACKS: the coordinating session's Stop is held where its final message says that a task
// it names is first in line (`S12 is now at the front of the queue`), or where the GM asked in this turn for a filed task by its id (`please
// do S12`), and neither the list of `make prioritize` nor a run list holds it. On 2026-12-22 the session wrote six times that 502 T44 was
// first in line, and the list had not changed all day (RN-239): only a filing asks for a place, and the watchdog watches listed names alone.
//
// A CLAIM THAT NAMES NO TASK, in its sentence or before it on its line, is held too and asked which task it means, unless the list gained a
// name in this turn: no program can tell, and the session can.
//
// WHAT PASSES: a task with no open box, one a builder's tree holds, one that ranks ahead of the list by its own tag, and one that a run of the
// session's under way puts on the list ([`PUTS`]), the run naming it. Of a claim that names none, any run that lists a task passes it. A task that
// `make pool-hold` holds is said with that hold's reason, since a place lifts the hold. `make stop-pass RULE=first`, recorded, is the escape.
//
// NOT READ: a claim put as a condition or denied ([`MIGHT`], [`DENIED`]), what the session is filing, which `make task-add` asks a place for, and the GM's
// words that name their task by no id: of 17 such sentences in six days four meant a task to go first then, and each was listed.

use std::path::Path;

use karo_text::regex::Lazy;
use serde_json::Value;

use super::super::{backward_where, lapse, names};
use super::{blank, carried, holds, matches_any, re, said, short, words, Hit, Turn};
use super::{CODE, FENCE, QUOTED};
use karo_base::state::field;
use karo_hooks::protocol::Event;
use karo_lane::pool_hold::{self, run, Held};
use karo_lane::quiet_job;
use karo_os::log;
use karo_os::session::Session;
use karo_queue::builder_queue::policy::run::{ahead_of_list, mark, Mark};
use karo_text::names::{POOL_LOG, STANDALONE};
use karo_text::{builder_pool, layout};

// The make targets that put a task on the list.
const PUTS: [&str; 3] = ["prioritize", "pool-run", "task-add"];

// A task's id: `502 T44`, `F502.T44`, `535's T08`, `S3423`; one the words set aside (`S3423, not S3422`) is not named.
static ID: Lazy = Lazy::new(words::task, || {
    re(r"(?<!not )\b(?:F?(\d{3})(?:'s)?[ .](T\d+[a-z]?)|(S\d+[a-z]?))\b")
});
// The head of the queue.
const PLACE: &str = r"(?:first in (?:line|the queue)|(?:at|to) the (?:front|top|head) of (?:the|your|our) (?:queue|line|list))\b";
const FREE: &str = r"(?:gets?|goes? to) the next free (?:\w+ )?(?:builder|place|tree)\b";
fn could_place(text: &str) -> bool {
    said(
        text,
        &["first", "front of", "top of", "head of", "next free"],
    )
}
// Words that put the task of their own sentence there.
static CLAIM: Lazy = Lazy::new(could_place, || {
    re(&format!(
        r"(?i)\b(?:{PLACE}|(?:goes|go|going) first\b|{FREE})"
    ))
});
// Words that put there a task their sentence does not name: `I'm moving it to the front of the queue`.
static PUT: Lazy = Lazy::new(could_place, || {
    re(&format!(
        r"(?i)\b(?:I(?:'m|'ve| am| have)? (?:\w+ )?(?:moving|moved|putting|put)\b.*?\b{PLACE}|(?:it|they|that|both|tasks?|fix(?:es)?)(?:'s|'re| is| are) (?:\w+ )?{PLACE}|still {PLACE}|{FREE})"
    ))
});
// Words that put there a thing they name by no id: `The memory fix goes first`. `The features go first` speaks of a kind, and is left.
static THING: Lazy = Lazy::new(could_place, || {
    re(&format!(
        r"(?i)\b(?:the|this|that|your) (?:[\w'-]+ ){{0,4}}?(?:work|fix(?:es)?|tasks?|changes?|repairs?|slowdowns?|bugs?|faults?|feature|jobs?|mends?|measurements?|speed-?ups?|pieces?|ports?|leaks?|cleanup|rework|overhaul|issues?|problems?)(?:(?:'s| is| are| will be| has been| was| goes?)(?: \w+)? {PLACE}| {FREE}| (?:goes|will go) first\b)"
    ))
});
// Words that speak of a task named before: `it`, or a sentence with no subject, `still first in line`.
static BACK: Lazy = Lazy::new(
    |_| true,
    || re(r"(?i)^\W*(?:and )?still\b|\b(?:it|they|them|that|this|these|those|both)\b"),
);
// No claim: what might be, anywhere in the sentence; or a denial, in the claim's own clause.
static MIGHT: Lazy = Lazy::new(|_| true, || re(r"(?i)\b(?:would|could|might|if|should)\b"));
static DENIED: Lazy = Lazy::new(|_| true, || re(r"(?i)n't\b|\b(?:not|never|no longer)\b"));
static FILED: Lazy = Lazy::new(|t| said(t, &["filing"]), || re(r"(?i)\bfiling\b"));
// The GM's words that ask for a task by its id.
static ASK: Lazy = Lazy::new(words::task, || {
    re(
        r"(?i)\b(?:do|start|work|prioriti[sz]e) (?:the )?(?:task )?(?:F?\d{3} ?\.?T\d+|S\d+)[a-z]?\b(?:,? (?:and )?(?:F?\d{3} ?\.?T\d+|S\d+)[a-z]?\b)*",
    )
});
// Words that make each task of their clause one that must come first: `S12 must come first`, `S12 is urgent`, `bump S12 up`.
static URGE: Lazy = Lazy::new(
    |_| true,
    || {
        re(
            r"(?i)\b(?:(?:move|put|must|should|ha(?:s|ve) to|needs? to|want|like|crucial(?:ly)?)\b.*?\b(?:first|next|now|front|top|ahead|prioriti[sz]ed?|happen|done)|(?:comes?|goes?) first|[TS]\d+[a-z]? (?:is )?(?:first|next)|(?:top|highest|high|a|the) priority|(?:takes?|has|have|gets?) priority|urgent(?:ly)?|bump\b.*?\bup|(?:before|above|ahead of) (?:anything|everything|all|the rest)|can(?:'t|not) wait|asap|as soon as possible|right away)\b",
        )
    },
);
// A sentence that asks about a task, and words that put off the task of their own clause.
static WHY: Lazy = Lazy::new(
    |_| true,
    || re(r"(?i)^\W*(?:why|what|how|did|does|has|have|is|was)\b"),
);
static PUT_OFF: Lazy = Lazy::new(
    |_| true,
    || {
        re(
            r"(?i)(?<!ca)n't\b|\bcan(?:'t|not)\b(?! wait)|\b(?:not|never|later|last|less|off|back|behind|after|once|until|hold|held|bottom|end|pause|stop|lower)\b|(?<!can't )(?<!cannot )\bwait\b|\bno (?:\w+ )?(?:priority|rush|hurry)\b",
        )
    },
);
// Where a sentence is cut into clauses, and a piece that only goes on with a list of tasks: `S12, S13 and S14 must come first`.
static CUT: Lazy = Lazy::new(
    |_| true,
    || re(r"(?i)[,;:]\s+|\s-\s|\s(?=(?:but|so|because)\s)"),
);
static ONLY: Lazy = Lazy::new(words::task, || {
    re(
        r"(?i)^(?:(?:and|or|then|task|the|also|both)\b|\W|F?\d{3}(?:'s)?[ .]T\d+[a-z]?\b|S\d+[a-z]?\b)*$",
    )
});
static SENTENCE: Lazy = Lazy::new(|_| true, || re(r"\S.*?(?:[.!?](?=[\s*])|$)"));

// The sentences of `text` in its writer's own words, a list for each line.
fn lines(text: &str) -> Vec<Vec<String>> {
    let body = blank(&FENCE, text).replace('\u{2019}', "'");
    let own = body.lines().map(str::trim).filter(|l| !l.starts_with('>'));
    own.map(|l| {
        let line = blank(&QUOTED, &blank(&CODE, l));
        let each = SENTENCE.find_iter(&line).map_while(Result::ok);
        each.map(|m| m.as_str().to_owned()).collect()
    })
    .collect()
}

// The tasks `text` names, as the lists write them.
fn ids(text: &str) -> Vec<String> {
    let each = ID.captures_iter(text).map_while(Result::ok);
    each.filter_map(|c| {
        let part = |n: usize| c.get(n).map(|m| m.as_str());
        match part(3) {
            Some(id) => Some(format!("{STANDALONE} {id}")),
            None => Some(format!("{} {}", part(1)?, part(2)?)),
        }
    })
    .collect()
}

// The clauses of the sentence `s`; a piece of ids alone goes with the clause before it that names a task, else with the next.
fn clauses(s: &str) -> Vec<String> {
    let (mut pieces, mut at) = (Vec::new(), 0);
    for cut in CUT.find_iter(s).map_while(Result::ok) {
        pieces.push(&s[at..cut.start()]);
        at = cut.end();
    }
    pieces.push(&s[at..]);
    let (mut out, mut ahead): (Vec<String>, String) = (Vec::new(), String::new());
    for piece in pieces {
        let piece = format!("{ahead} {piece}").trim().to_owned();
        ahead.clear();
        if ids(&piece).is_empty() || !matches_any(&ONLY, &piece) {
            out.push(piece);
            continue;
        }
        match out.last_mut().filter(|last| !ids(last).is_empty()) {
            Some(last) => *last = format!("{last} {piece}"),
            None => ahead = piece,
        }
    }
    out.push(ahead);
    out
}

// Whether the sentence `s` claims a place for a task, `named` where it names one by its id.
fn claims(s: &str, named: bool) -> bool {
    let says = if named {
        matches_any(&CLAIM, s)
    } else {
        (matches_any(&PUT, s) || matches_any(&THING, s)) && !matches_any(&FILED, s)
    };
    says && !matches_any(&MIGHT, s) && {
        let mut saying = clauses(s);
        saying.retain(|c| matches_any(&CLAIM, c));
        saying.iter().any(|c| !matches_any(&DENIED, c))
    }
}

// The tasks the message `text` says go first, each with the sentence that says it; one that names none is given as "".
fn claimed(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if !could_place(text) {
        return out;
    }
    for line in lines(text) {
        let mut before: Vec<String> = Vec::new();
        for s in line {
            let named = ids(&s);
            let own = !named.is_empty();
            if own {
                before = named;
            }
            if !claims(&s, own) {
                continue;
            }
            if !before.is_empty() && (own || matches_any(&BACK, &s)) {
                out.extend(before.iter().map(|n| (n.clone(), s.clone())));
            } else {
                out.push((String::new(), s));
            }
        }
    }
    out
}

// The tasks the GM's message `text` asks for first by their ids, each with the sentence that asks.
fn asked(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if !words::task(text) {
        return out;
    }
    for s in lines(text).into_iter().flatten() {
        if matches_any(&WHY, &s) {
            continue;
        }
        let mut before: Vec<String> = Vec::new();
        for clause in clauses(&s) {
            let named = ids(&clause);
            let urged = matches_any(&URGE, &clause);
            if !named.is_empty() {
                before.clone_from(&named);
            }
            let asks: Vec<String> = if matches_any(&PUT_OFF, &clause) {
                Vec::new()
            } else if !urged {
                let asks = ASK.find_iter(&clause).map_while(Result::ok);
                asks.flat_map(|m| ids(m.as_str())).collect()
            } else if named.is_empty() && matches_any(&BACK, &clause) {
                before.clone()
            } else {
                named
            };
            out.extend(asks.into_iter().map(|n| (n, format!("the GM: {s}"))));
        }
    }
    out
}

// The texts of the session's runs under way that put a task on the list: a background shell's and its scripts', and a quiet job's.
fn puts(event: &Event, common: &Path) -> Vec<String> {
    let tasks = event
        .input
        .get("background_tasks")
        .and_then(Value::as_array);
    let shells = tasks.into_iter().flatten().map(|t| field(t, "command"));
    let mut texts = quiet_job::scripts(common, &carried::proc());
    for command in shells {
        texts.extend(carried::scripts(command));
        texts.push(command.to_owned());
    }
    texts.retain(|t| carried::runs(t, &PUTS));
    texts
}

// Whether one of the runs `texts` puts the task `id` on the list; a claim that names none may be of any task a run puts there, and a filing
// puts its own there only where it says so.
fn put_by(texts: &[String], id: &str) -> bool {
    let word = |t: &String| t.split(|c: char| !c.is_alphanumeric()).any(|w| w == id);
    let any = |t: &String| carried::runs(t, &PUTS[..2]) || t.contains("PRIORITY=first");
    texts
        .iter()
        .any(|t| if id.is_empty() { any(t) } else { word(t) })
}

// Whether the standing list `listed` has gained a name since `start`, by the pool's log, whose lines hold the list before each change.
fn gained(common: &Path, listed: &[String], start: &str) -> bool {
    let log = common.join(POOL_LOG);
    let mut was: Option<Value> = None;
    let keep = |raw: &[u8]| names(raw, "\"event\":\"priority\"");
    let _ = backward_where(&log.to_string_lossy(), &keep, &mut |row| {
        let past = field(row, "utc") < start;
        if !past && field(row, "list") == "standing" {
            was = Some(row["was"].clone());
        }
        past
    });
    let held = |n: &String, was: &Value| {
        let was = was.as_array().into_iter().flatten();
        was.into_iter().any(|w| w == n.as_str())
    };
    was.is_some_and(|was| listed.iter().any(|n| !held(n, &was)))
}

// Those of `named` that `listed` lacks and that wait for a place by `waits`, each once.
fn lacking(
    named: Vec<(String, String)>,
    listed: &[String],
    waits: &dyn Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (name, s) in named {
        if !listed.contains(&name) && out.iter().all(|(n, _)| *n != name) && waits(&name) {
            out.push((name, s));
        }
    }
    out
}

// Whether the task `name` is open, in no builder's tree, and ranks by the list.
fn waits(common: &Path, clone: &Path, name: &str) -> bool {
    let (key, id) = name.split_once(' ').unwrap_or_default();
    builder_pool::holding(common, key, id).is_none()
        && mark(clone, name) == Mark::Open
        && !ahead_of_list(clone, name)
}

// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the others).
pub(crate) fn rule(
    _: &[Hit],
    turn: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let input = &event.input;
    let message = field(input, "last_assistant_message");
    let mut named = claimed(message);
    let gm = lapse::asked_by_gm(field(input, "transcript_path"), message);
    let gm = gm.map(|(words, _)| words).unwrap_or_default();
    named.extend(gm.iter().flat_map(|(_, words)| asked(words)));
    if named.is_empty() {
        return None;
    }
    let common = layout::common_dir(clone)?;
    let standing = run::standing_priority(&common);
    let mut listed = standing.clone();
    listed.extend(run::read(&common).into_iter().flat_map(|r| r.tasks));
    let texts = puts(event, &common);
    let lacking = lacking(named, &listed, &|name| {
        let id = name.split_once(' ').map_or("", |(_, id)| id);
        let waits = if name.is_empty() {
            !gained(&common, &standing, &turn.start)
        } else {
            waits(&common, clone, name)
        };
        waits && !put_by(&texts, id)
    });
    if lacking.is_empty() {
        return None;
    }
    let hit = |(name, s): &(String, String)| Hit {
        rule: "said-first",
        phrase: String::new(),
        line: short(s),
        said: if name.is_empty() {
            short(s)
        } else {
            format!("{name}: {}", short(s))
        },
    };
    let hits: Vec<Hit> = lacking.iter().map(hit).collect();
    let mine: Vec<&Hit> = hits.iter().collect();
    if !holds("first", &mine, event, session, clone) {
        return None;
    }
    let shown = super::listed(&mine);
    log::fire("first", "blocked", &shown, "said-first", input, session);
    let off = pool_hold::read(&common);
    let commands: Vec<String> = lacking.iter().map(|(n, _)| answer(&off, n)).collect();
    Some(format!("SAID TO GO FIRST, NOT ON THE PRIORITY LIST: nothing gives this the next free place:\n{shown}\nDo each now:\n{}\nOr say where it really stands. On the list already, or not meant so? make stop-pass RULE=first WHY=\"<2+ words, under 100 characters>\", nothing of it in the message.", commands.join("\n")))
}

// What the session is to do about the lacking task `name`, "" where the claim names none, `off` what `make pool-hold` holds.
fn answer(off: &[Held], name: &str) -> String {
    let Some((key, id)) = name.split_once(' ') else {
        return "  find the task those words mean: make prioritize T=<task> F=<feature>".to_owned();
    };
    let put = format!("make prioritize T={id} F={key}");
    match pool_hold::holding(off, name) {
        Some(h) => format!("  {name} is on hold ({}): say so to the GM. Only where they want it started in spite of that: {put}, which lifts the hold", h.reason),
        None => format!("  {put}"),
    }
}

#[cfg(test)]
mod tests;
