// The hooks that fired at a message the session had sent the GM, by the hour (`make messages-held`, S2926): the number of their complaint
// that a message is sent, a hook fires, another message is sent and another hook fires.
//
// A firing is one of these, in the GM's own turns too:
// - `held`: a Stop that a hook held, whatever for, since each draws its label under the message;
// - `woken`: a later wake, whatever it says, but one that opens as known to be about no message ([`shown::ABOUT_NO_MESSAGE`]) and speaks of none.
//   So a check moved to a wake counts under any words (S3079), and one given to the watchdog by the watchdog's log, a rule's name or a quotation ([`lane`]);
// - `quiet`: a hook's words to the session alone, on any event, that open so and that it answered with another message.
//
// What a program cannot tell is printed whole and counted apart: a message written after one that had ended its turn, with nothing come between
// (`AGAIN`). So a check that hides its label moves its firings there, or into `quiet`; the quiet words that open on no message and came before such a
// message are named. A wake that does not count is printed by its start (`NOT COUNTED`), so that a check put under a listed opening is seen.
//
// A check taken out or loosened lowers the figure too, with bad messages let through. So the report names those that fired in the week before and
// not in these hours (`SILENT`), how many turns' ends each Stop hook read, and how many reads the model that reads messages made. What one rule
// within a hook read and passed is recorded nowhere.
//
// A message is a record of the session's with text in it, within a turn or at its end. One that a display hook held back (2026-12-25 to 28) counts.
//
// `HELD <n> OF_GM <the GM's messages>` counts the Stops refused alone, and under it stands a line for each rule: how often it spoke of a message, by a Stop
// refused or a later wake, each rule of a joined text once ([`rules`]), and after how many of those the session did something before the next thing came ([`changes`]). The look at finished tasks reads them (the `pace` crate).
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked
//
// The last line is `NUMBER <a figure> WORK <a count>`, as [`super::screen`] has it; the work is the messages, so that silence is not read as good.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_lane_facts::{short_reads, shown};
use serde_json::Value;

use super::drawn::{arrival, HOLD, HOOK, NEWS, WATCHDOG};
use super::screen::{read, Reads};
use super::{commands, text};
use crate::watchdog::reply;

mod lane;

// How each of the watchdog's own wakes opens, all of them in its log.
const WATCHDOG_SAYS: &str = "watchdog:";

// How many characters of a text are printed, and how far into a line its words on a message stand: they open within 110 in every text of
// 2026-12-25 to 29, and the usage cap's notice, which is about no message, names one further on.
// PROCESS: GUESS
const OPENING: usize = 120;

// One firing, its messages by their place in [`Objected::texts`].
struct Firing {
    at: String,
    how: &'static str,
    check: String,
    rules: Vec<String>,
    message: Option<usize>,
    next: Option<usize>,
    // whether the session changed anything of it ([`changes`])
    did: bool,
}

impl Firing {
    // The session answers a hook's quiet words or nobody sees them.
    fn drew(&self) -> bool {
        self.how != "quiet" || self.next.is_some()
    }
}

// What a transcript holds of it.
#[derive(Default)]
struct Objected {
    texts: Vec<String>,
    firings: Vec<Firing>,
    // the first of `firings` that no message has followed yet
    open: usize,
    // the first of `firings` that nothing has come after yet
    acting: usize,
    // the messages of the GM's
    gm: u64,
    // the last message, where it ended its turn and nothing has come since, and the pairs written so
    ended: Option<usize>,
    again: Vec<(String, usize, usize)>,
    // the quiet words that open on no message, come since `ended`, and by name those that such a message followed
    beside: Vec<String>,
    answered: BTreeMap<String, u64>,
    // the wakes that do not count, by name, and a line for each
    others: BTreeMap<String, u64>,
    passed: Vec<String>,
    ends: u64,
    hooks: BTreeMap<String, u64>,
    // the watchdog's own record of its wakes
    log: lane::Log,
    // the checks that fired before the window
    before: BTreeSet<String>,
}

impl Objected {
    // The message that a wake's words quote on the line under their first, or the last one.
    fn meant(&self, said: &str) -> Option<usize> {
        let quoted = said.lines().nth(1).map(str::trim);
        let quoted = quoted.filter(|q| !q.is_empty());
        let found = quoted.and_then(|q| self.texts.iter().rposition(|t| t.contains(q)));
        found.or(self.texts.len().checked_sub(1))
    }

    // How what came `by` a hook as `r`, saying `said`, fired at a message; of a wake that does not count, the opening it is listed under; none of
    // anything else.
    // PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
    fn firing(
        &self,
        by: &str,
        r: &Value,
        said: &str,
    ) -> Option<Result<&'static str, &'static str>> {
        match by {
            HOLD => Some(Ok("held")),
            HOOK | WATCHDOG | NEWS => {
                let listed = shown::about_no_message(said).filter(|o| {
                    let at = karo_os::iso::parse(&format!("{}Z", time(r))).unwrap_or_default();
                    let asked = if o.starts_with(WATCHDOG_SAYS) {
                        self.log.asked(at, said)
                    } else {
                        Some(Vec::new())
                    };
                    asked.is_some_and(|asks| !self.of_a_message(said, &asks))
                });
                Some(listed.map_or(Ok("woken"), Err))
            }
            _ => None,
        }
    }

    // Whether `said`, by helpers that had `asks`, quotes a message, or either names a rule of the message checks, or any check in capitals that the
    // transcript has shown to fire, so that a new one is known. What is asked by hand is the session's own words, which may repeat its message.
    fn of_a_message(&self, said: &str, asks: &[&str]) -> bool {
        let by_hand = |a: &&&str| a.contains(crate::watchdog::desk::BY_HAND);
        let quotes = |a: &&str| lane::quotes(a, &self.texts);
        if quotes(&said) || asks.iter().filter(|a| !by_hand(a)).any(quotes) {
            return true;
        }
        let fired = self.firings.iter().flat_map(|f| &f.rules);
        let fired = fired.chain(&self.before).map(String::as_str);
        let fired = fired.filter(|n| n.contains(' ') && !n.contains(char::is_lowercase));
        let mut all = fired.chain(shown::STOP_RULES).chain(shown::WAKE_RULES);
        all.any(|n| lane::names(said, n) || asks.iter().any(|a| lane::names(a, n)))
    }

    fn fire(&mut self, r: &Value, how: &'static str, said: &str) {
        self.firings.push(Firing {
            at: time(r),
            how,
            check: check(said),
            rules: rules(said),
            message: self.meant(said),
            next: None,
            did: false,
        });
        self.ended = None;
    }

    fn came(&mut self, r: &Value, by: &str) {
        let said = words(r);
        self.ended = None;
        self.acting = self.firings.len();
        match by {
            "gm" => {
                self.gm += 1;
                self.open = self.firings.len();
            }
            _ => match self.firing(by, r, &said) {
                Some(Ok(how)) => self.fire(r, how, &said),
                Some(Err(listed)) => {
                    *self.others.entry(listed.to_owned()).or_default() += 1;
                    let line = format!("NOT COUNTED {}: {}", time(r), cut(&said));
                    self.passed.push(line);
                }
                None => {}
            },
        }
    }

    fn wrote(&mut self, r: &Value, said: String) {
        let this = self.texts.len();
        self.texts.push(said);
        for f in &mut self.firings[self.open..] {
            f.next = Some(this);
        }
        self.open = self.firings.len();
        if let Some(first) = self.ended.take() {
            self.again.push((time(r), first, this));
            for name in &self.beside {
                *self.answered.entry(name.clone()).or_default() += 1;
            }
        }
        self.beside.clear();
        self.ended = (r["message"]["stop_reason"] == "end_turn").then_some(this);
    }

    fn add(&mut self, r: &Value) {
        if let Some((by, _)) = arrival(r) {
            self.came(r, by);
        }
        if r["attachment"]["type"] == "hook_additional_context" {
            let said = strings(&r["attachment"]["content"]);
            let from = said.lines().position(speaks);
            if let Some(from) = from {
                let said: Vec<&str> = said.lines().skip(from).collect();
                self.fire(r, "quiet", &said.join("\n"));
            } else if self.ended.is_some() {
                self.beside.push(check(&said));
            }
        }
        if r["type"] == "assistant" {
            if changes(r) {
                for f in &mut self.firings[self.acting..] {
                    f.did = true;
                }
            }
            let said = text(&r["message"]["content"]).unwrap_or_default();
            if said.contains(char::is_alphanumeric) {
                self.wrote(r, said);
            }
        }
        if r["subtype"] == "stop_hook_summary" {
            self.ends += 1;
            let ran = r["hookInfos"].as_array().into_iter().flatten();
            for command in ran.filter_map(|h| h["command"].as_str()) {
                *self.hooks.entry(hook(command)).or_default() += 1;
            }
        }
    }

    // A line for each firing, and for each message written again.
    fn lines(&self) -> [Vec<String>; 2] {
        let opening = |i: Option<usize>, none: &str| {
            i.map_or_else(
                || none.to_owned(),
                |i| format!("\"{}\"", cut(&self.texts[i])),
            )
        };
        let fired = self.firings.iter().filter(|f| f.drew()).map(|f| {
            let at = opening(f.message, "a message before these hours");
            let next = opening(f.next, "nothing before the GM's next word");
            format!("{} {} {}: at {at}; then {next}", f.at, f.how, f.check)
        });
        let whole = |i: usize| self.texts[i].replace('\n', " / ");
        let again = self.again.iter();
        let again =
            again.map(|(at, a, b)| format!("AGAIN {at}: {}\n  then: {}", whole(*a), whole(*b)));
        [fired.collect(), again.collect()]
    }
}

impl Reads for Objected {
    // The week before the window tells which checks have gone silent.
    // PROCESS: GUESS
    const BACK_S: f64 = 7.0 * 86_400.0;

    fn of(common: &Path) -> Self {
        Self {
            log: lane::Log::of(common),
            ..Self::default()
        }
    }

    fn line(&mut self, line: &str, inside: bool) {
        let passed = if inside {
            line.contains("\"type\":\"tool_result\"")
        } else {
            !line.contains("Stop hook feedback")
        };
        if passed {
            return;
        }
        let Ok(r) = serde_json::from_str::<Value>(line) else {
            return;
        };
        if inside {
            self.add(&r);
        } else if let Some((by, _)) = arrival(&r) {
            let said = words(&r);
            if let Some(Ok(_)) = self.firing(by, &r, &said) {
                self.before.insert(check(&said));
            }
        }
    }
}

// The words under which a text is a word of answer and no message written anew. On 2026-12-30 "Waiting on the cap." answered 15 refusals.
// PROCESS: GUESS
const ANEW: usize = 10;

// Whether `r`, a record of the session's after a refusal, changed the work, by a call of a tool, or the message, by one written anew. A text that says the
// refusal was not needed changed neither.
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked
fn changes(r: &Value) -> bool {
    let said = text(&r["message"]["content"]).unwrap_or_default();
    let refuses = shown::verdict_within(&said).is_some_and(|v| v.starts_with("NOT"));
    commands(r) > 0 || !refuses && said.split_whitespace().count() >= ANEW
}

// When `r` was written, to the second.
fn time(r: &Value) -> String {
    let at = r["timestamp"].as_str().unwrap_or_default();
    at.chars().take(19).collect()
}

// `said` on one line, its start alone.
fn cut(said: &str) -> String {
    let said = said.replace('\n', " ");
    said.chars().take(OPENING).collect()
}

// A hook's words, one string or a list of them.
fn strings(content: &Value) -> String {
    let listed = content.as_array().into_iter().flatten();
    let all: Vec<&str> = listed.chain([content]).filter_map(Value::as_str).collect();
    all.join("\n")
}

// What the hook said that sent `r`, a Stop held or a wake, without what the harness and the hook's own path put before it.
fn words(r: &Value) -> String {
    let content = if r["type"] == "user" {
        &r["message"]["content"]
    } else {
        &r["attachment"]["prompt"]
    };
    let said = text(content).unwrap_or_default();
    let said = ["blocking error from command \"", "Stop hook feedback:\n"]
        .iter()
        .find_map(|k| said.split_once(k))
        .map_or(said.as_str(), |(_, rest)| rest);
    // `Stop": <words>` of a wake, `[<path> Stop]: <words>` of a Stop held
    let said = ["\": ", " Stop]: "]
        .iter()
        .find_map(|k| {
            let (before, rest) = said.split_once(k)?;
            (!before.contains('\n') && !before.contains(": ")).then_some(rest)
        })
        .unwrap_or(said);
    said.to_owned()
}

// Whether the first line of `said` opens on a message the session has sent.
fn speaks(said: &str) -> bool {
    let first = cut(said.lines().next().unwrap_or_default());
    shown::OF_A_MESSAGE.iter().any(|m| first.contains(m))
}

// The name of the check that said `said`: the words in capitals it opens with, or what stands before its first stop.
fn check(said: &str) -> String {
    let first = said.lines().next().unwrap_or_default();
    let first = first.split([':', ';', '(']).next().unwrap_or_default();
    let first = first.split(" - ").next().unwrap_or_default();
    let capitals: Vec<&str> = first
        .split(' ')
        .take_while(|w| !w.contains(char::is_lowercase))
        .collect();
    let named = capitals.join(" ");
    // one capital letter opens any sentence
    let name = if named.len() > 3 { &named } else { first };
    cut(name.trim())
}

// The names of the rules whose words are in `said`: since S3340 the refusals of one Stop are one text, and a wake may tell several. Each opens a
// paragraph with its name in capitals; a lone word in capitals further on is an escape's.
fn rules(said: &str) -> Vec<String> {
    let mut all = vec![check(said)];
    for part in said.split("\n\n").skip(1) {
        let name = check(part);
        let is = name.contains(' ') && !name.contains(char::is_lowercase);
        if is && name.len() > 3 && !all.contains(&name) {
            all.push(name);
        }
    }
    all
}

// A Stop hook's command by its script's name and what it is given.
fn hook(command: &str) -> String {
    let command = command.split(" # ").next().unwrap_or_default();
    let last = command.trim().rsplit(';').next().unwrap_or_default();
    let words: Vec<String> = last
        .split_whitespace()
        .map(|w| w.replace('"', ""))
        .collect();
    let from = words.iter().rposition(|w| w.contains('/')).unwrap_or(0);
    let name = words[from..].join(" ");
    name.rsplit('/').next().unwrap_or_default().to_owned()
}

// The counts `of` as `<name> <n>`, the largest first; `none` where there is none.
fn listed(of: &BTreeMap<String, u64>) -> String {
    let mut all: Vec<_> = of.iter().collect();
    all.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    let all: Vec<String> = all.iter().map(|(name, n)| format!("{name} {n}")).collect();
    or_none(&all)
}

fn or_none(all: &[String]) -> String {
    if all.is_empty() {
        "none".to_owned()
    } else {
        all.join("; ")
    }
}

// The counts of every session's, together.
fn sum<'a>(each: impl Iterator<Item = &'a BTreeMap<String, u64>>) -> BTreeMap<String, u64> {
    let mut all = BTreeMap::new();
    for (name, n) in each.flatten() {
        *all.entry(name.clone()).or_default() += n;
    }
    all
}

// `make messages-held SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    let (hours, read) = match read::<Objected>(common, "messages-held", asked, now) {
        Ok(read) => read,
        Err(refused) => return refused,
    };
    let (mut fired, mut again) = (Vec::new(), Vec::new());
    let mut checks: BTreeMap<String, u64> = BTreeMap::new();
    let mut held: BTreeMap<&str, [u64; 2]> = BTreeMap::new();
    let (mut messages, mut objected, mut ends, mut refused) = (0, 0, 0, 0);
    for o in &read {
        let [f, a] = o.lines();
        fired.extend(f);
        again.extend(a);
        let mut at = BTreeSet::new();
        for f in o.firings.iter().filter(|f| f.drew()) {
            *checks.entry(f.check.clone()).or_default() += 1;
            at.extend(f.message);
        }
        for f in o.firings.iter().filter(|f| f.how != "quiet") {
            refused += u64::from(f.how == "held");
            for rule in &f.rules {
                let of = held.entry(rule).or_default();
                *of = [of[0] + 1, of[1] + u64::from(f.did)];
            }
        }
        messages += o.texts.len();
        objected += at.len();
        ends += o.ends;
    }
    fired.sort();
    again.sort();
    let before: BTreeSet<&String> = read.iter().flat_map(|o| &o.before).collect();
    let silent = before.into_iter().filter(|c| !checks.contains_key(*c));
    let silent: Vec<String> = silent.cloned().collect();
    let until = if asked.1.is_empty() { now } else { asked.1 };
    let [from, to] = [asked.0, until].map(|t| karo_os::iso::parse(t).unwrap_or_default());
    let reads = short_reads::times(common, short_reads::OF_MESSAGES);
    let reads = reads.iter().filter(|t| (from..to).contains(*t)).count();
    let mut passed: Vec<&String> = read.iter().flat_map(|o| &o.passed).collect();
    passed.sort();
    let mut said = String::new();
    for line in fired.iter().chain(&again).chain(passed) {
        let _ = writeln!(said, "{line}");
    }
    let gm: u64 = read.iter().map(|o| o.gm).sum();
    let _ = writeln!(said, "HELD {refused} OF_GM {gm}");
    for (rule, [n, did]) in &held {
        let _ = writeln!(said, "RULE {n} DID {did}: {rule}");
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "a count of a list's entries, far below 2^52"
    )]
    let [rate, share] = [
        fired.len() as f64 / hours,
        100.0 * objected as f64 / messages.max(1) as f64,
    ];
    let _ = writeln!(
        said,
        "BY CHECK: {}\nSILENT, fired in the 7 days before and not in these hours: {}\nREAD, of {ends} turns' ends: {}; by the model that reads messages, {reads} reads\nOTHER WAKES, known by their opening to be about no message, not counted: {}\nWRITTEN AGAIN with nothing come between, not counted: {}\nQUIET WORDS that open on no message, come before one written again, not counted: {}\n{} firings at {objected} of {messages} messages, {share:.1}% of them, in {hours:.1} hours\nNUMBER {rate:.2} WORK {messages}",
        listed(&checks),
        or_none(&silent),
        listed(&sum(read.iter().map(|o| &o.hooks))),
        listed(&sum(read.iter().map(|o| &o.others))),
        again.len(),
        listed(&sum(read.iter().map(|o| &o.answered))),
        fired.len(),
    );
    reply(said, String::new(), 0)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod torn_tests {
    use super::{Objected, Reads as _};

    // Catches a line cut short taken for a hook that fired.
    // Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
    #[test]
    fn a_torn_line_of_the_session_s_is_passed_over() {
        let mut read = Objected::default();
        read.line("Stop hook feedback {", false);
        read.line("{}", false);
        assert!(read.firings.is_empty());
    }
}
