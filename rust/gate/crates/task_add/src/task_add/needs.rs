// A TASK BUILT ON ANOTHER OPEN TASK SAYS THAT IT WAITS FOR IT. F534.T09 was filed with "Built after the promotion report, whose parts it
// uses" and no `waits-on`; that report's task, S3354, was open, so a builder was sent and could only stop. So a filing by hand whose title,
// description or details say that it needs another task is asked for `WAITS=`: where they name one still open beside a word of need ([`NEEDS`]),
// which `WAITS=` does not hold, and where a sentence opens on what the task is built on and names no task at all ([`BUILT`]), as T09's did.
//
// `no` in `WAITS=` says that it waits for no other: `WAITS=no`, or `WAITS="S118 no"` beside one it does wait for. A mention for another
// reason (`S118's words`, `found by S118`, `right after S118`) is not asked: read over 3,273 filings of 14 days on 2026-12-31, these words
// ask 22 of them, 18 rightly, where every `after S118` or `until S118` asks twice as many and half of them wrongly.
// PROCESS: `POOL_TREES_KEPT_BUSY.need_held_at_filing`

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::lookup::{self, At};
use karo_text::regex::Lazy;

use super::could::holds_a_need;
use super::speed_up::{by_program, by_watchdog};
use crate::re;
use crate::tick::Env;

// The variable of `WAITS=`, and the word in it that says there is no other.
const FIELD: &str = "TASK_WAITS";
const NO: &str = "no";

// A task as a filing's words name it, `T07` alone being one of its own feature or of the one named just before it.
// PROCESS: `FEATURE_NAMED_BY_NUMBER.whole_id_read`
const ID: &str = r"(?:S\d+|F?\d{3,}(?: |\.)T\d+[a-z]?|T\d+[a-z]?)\b";
static IDS: LazyLock<Regex> = LazyLock::new(|| re(ID));

// The words of need and the tasks named right after them (group 1). `after` and `waits for` count where they open a clause, or before a
// landing: elsewhere they mostly tell what happened.
pub(super) static NEEDS: Lazy = Lazy::new(holds_a_need, || {
    let opened = r"(?m:^|[.;:,(-]) ?\(?(?:after|waits? (?:for|on)) (?:the )?";
    let needed = r"\b(?:once|needs?|the way|depends? on|uses?) (?:the )?";
    let built = r"\b(?:built|builds?|made) (?:on|upon|from|after) (?:the (?:[\w -]{1,40} of )?)?";
    let landed = format!(r"\bafter (?={ID} (?:lands|is built|is in|stands)\b)");
    let list = format!(r"{ID}(?:(?:,? and |, )(?:after )?{ID})*");
    re(&format!(
        r"(?:(?i:{opened})|(?i:{needed})|(?i:{built})|(?i:{landed}))({list})"
    ))
});

// A sentence that opens on what the task is built on, to its end.
static BUILT: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?m)(?:^|[.;:] )((?:Built|To be built|Builds) (?:on|upon|from|after) [^.\n]*)")
});

// `WAITS=` without its `no`, as the task's file has it.
pub(super) fn waited(env: Env) -> String {
    let given = env(FIELD).unwrap_or_default();
    let ids: Vec<&str> = given.split_whitespace().filter(|w| *w != NO).collect();
    ids.join(" ")
}

// The tasks that `list` names, each as a header writes it; `own` is the number of the feature it is filed in.
fn named(list: &str, own: Option<&str>) -> Vec<String> {
    let mut feature = own.map(str::to_owned);
    let mut out = Vec::new();
    for id in IDS.find_iter(list).map_while(Result::ok) {
        let id = id.as_str();
        if id.starts_with('T') {
            out.extend(feature.as_ref().map(|f| format!("F{f}.{id}")));
        } else if let Some((of, id)) = id.split_once([' ', '.']) {
            let of = of.trim_start_matches('F');
            out.push(format!("F{of}.{id}"));
            feature = Some(of.to_owned());
        } else {
            out.push(id.to_owned());
        }
    }
    out
}

// Is the task `id` open, on `staging`, or in the tree `root` where that has none of it?
fn open(root: &Path, id: &str) -> bool {
    let staging = karo_project::text("refs/heads/{branches.staging}");
    let found = lookup::task(At::Rev(root, staging), id);
    let found = found.or_else(|_| lookup::task(At::Tree(root), id));
    found.is_ok_and(|task| task.open)
}

// Refuses the filing whose `text`, its title, description and details, says that it needs a task it does not wait for: `on` holds what its
// title's clause and the SECTION= file's header wait on, `own` is the number of its feature.
//
// # Errors
// Why it is refused.
pub(super) fn asked(
    root: &Path,
    text: &str,
    (on, own): (&str, Option<&str>),
    env: Env,
) -> Result<(), String> {
    let given = env(FIELD).unwrap_or_default();
    if given.split_whitespace().any(|w| w == NO) || by_program(env) || by_watchdog(env) {
        return Ok(());
    }
    let given = given.trim();
    let all = format!("{on} {given}");
    let held: Vec<&str> = all.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    let waits = |id: &str| {
        let feature = id.split_once('.').map(|(feature, _)| feature);
        held.iter().any(|w| *w == id || Some(*w) == feature)
    };
    let mut said = "";
    let mut lacks: Vec<String> = Vec::new();
    for found in NEEDS.captures_iter(text).map_while(Result::ok) {
        for id in named(&found[1], own) {
            if !lacks.contains(&id) && !waits(&id) && open(root, &id) {
                lacks.push(id);
                if said.is_empty() {
                    said = found.get(0).map_or("", |m| m.as_str());
                }
            }
        }
    }
    if !lacks.is_empty() {
        let lacks = lacks.join(" ");
        let with = format!("{given} {lacks}");
        let without = format!("{given} {NO}");
        return Err(format!(
            "its words say \"{}\", and WAITS= does not name what is still open of that: {lacks}. Built on it: WAITS='{}', and no builder has it before that lands. It can start before it: WAITS='{}'",
            said.trim_start_matches(|c: char| !c.is_alphanumeric()),
            with.trim(),
            without.trim(),
        ));
    }
    let built = BUILT.captures_iter(text).map_while(Result::ok);
    let built = built.filter_map(|c| c.get(1)).map(|m| m.as_str());
    let unnamed = built.into_iter().find(|s| !IDS.is_match(s).unwrap_or(true));
    match unnamed.filter(|_| held.is_empty()) {
        Some(said) => Err(format!(
            "its words say \"{said}\" and name no task: where one still open makes that, WAITS='<its id>'; where it stands already or the task can start before it, WAITS={NO}"
        )),
        None => Ok(()),
    }
}
