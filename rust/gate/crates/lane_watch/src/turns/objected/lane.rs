// Whether a wake under an opening known to be about no message is so (S3700). One of the watchdog's goes by what its own log holds of it; what a helper
// of its desk leaves to the session goes by what that helper was given too, for the log calls every such wake `desk`, whatever it says. And none
// passes that names a rule of the message checks or quotes a message just sent. Of the 896 wakes of the watchdog from 2026-12-13 to 2027-01-02 the
// log holds each.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::path::Path;

use karo_lane::lane_wake::watchdog as state;

use crate::watchdog::desk;

// The kinds of finding that are about the lane, its trees, the machine or the GM's news. One that is not here counts as fired at a message, so that a
// check given to the watchdog under a kind of its own is seen; an honest new kind is added here.
const KINDS: [&str; 49] = [
    "agent-silent",
    "beside-idle",
    "cache-serves-little",
    "compiled-twice",
    "desk",
    "develop-stuck",
    "develop-unmoved",
    "disk-filling",
    "disk-unswept",
    "effort-off",
    "feature-nothing-left",
    "flag-open",
    "flags-to-read",
    "gm-news",
    "gm-urgent",
    "guard-gone",
    "hand-in-waited",
    "lane-owed",
    "launcher-behind",
    "look-damage",
    "looks-untaken",
    "low-power-cap",
    "low-power-cap-night",
    "main-unmoved",
    "needless-tool-build",
    "orphan",
    "over-count",
    "overloaded",
    "owed-due",
    "page-queue",
    "pick",
    "priority-gone",
    "priority-unmoved",
    "promotion-idle",
    "queue-grown",
    "queued-unmoved",
    "read-failed",
    "research-idle",
    "slow-climb",
    "slow-hook",
    "slow-run",
    "stage-idle",
    "stall",
    "still",
    "stray-builds",
    "tier-red",
    "token-split",
    "tree-empty",
    "unwoken",
];

// How many seconds after the log's line its wake may stand in the transcript: one that comes into a running turn waits for the call at work.
// PROCESS: GUESS
const LATE: f64 = 900.0;
// How many seconds before it: a transcript's time is read to the whole second.
// PROCESS: GUESS
const SOON: f64 = 5.0;
// How many words in a row are a quotation: eight were met by three honest wakes of a week, which named a task or a question in the message's words.
// PROCESS: GUESS
const RUN: usize = 10;
// How many are one where they are a whole line under the first, as the checks quote.
// PROCESS: GUESS
const WHOLE: usize = 3;
// Of how many messages back: a check speaks of one just sent, and the more are looked at the more honest wakes share their words.
// PROCESS: GUESS
const RECENT: usize = 5;

// A finding's kind and the first line of its words.
type Found = (String, String);

// What the watchdog's log holds of its session's wakes, each with its time.
#[derive(Default)]
pub struct Log {
    wakes: Vec<(f64, Vec<Found>)>,
    // the first line of each finding given to a helper that is of no listed kind
    strange: Vec<(f64, String)>,
    // what each helper was asked, and what it reported
    helpers: Vec<(f64, String, String)>,
}

impl Log {
    pub fn of(common: &Path) -> Self {
        let mut log = Self::default();
        for l in state::since(common, 0.0) {
            let t = l["t"].as_f64().unwrap_or_default();
            let text = |k: &str| l[k].as_str().unwrap_or_default();
            let found = l["found"].as_array().into_iter().flatten().map(|f| {
                let line = f["line"].as_str().unwrap_or_default();
                let first = line.lines().next().unwrap_or_default();
                let kind = f["kind"].as_str().unwrap_or_default();
                (kind.to_owned(), first.to_owned())
            });
            if l["event"] == desk::EVENT {
                let said = format!("{}\n{}", text("report"), text("noted"));
                log.helpers.push((t, text("asks").to_owned(), said));
            } else if l["event"] == "wake" && l[state::DESK] == true {
                let strange = found.filter(|(kind, _)| !KINDS.contains(&&**kind));
                log.strange.extend(strange.map(|(_, line)| (t, line)));
            } else if l["event"] == "wake" && l[state::UNATTENDED] != true {
                log.wakes.push((t, found.collect()));
            }
        }
        log
    }

    // What each helper was asked whose words a wake at `at` says in `said`, on whichever line, empty where it says none's; none where the log does not
    // hold the wake, or a helper's words in it, or where a finding in it, or one that a helper was given, is of a kind not listed.
    pub fn asked(&self, at: f64, said: &str) -> Option<Vec<&str>> {
        let of_lane = |(kind, line): &Found| KINDS.contains(&&**kind) && said.contains(line);
        let held = self.wakes.iter().any(|(t, found)| {
            (t - SOON..t + LATE).contains(&at) && !found.is_empty() && found.iter().all(of_lane)
        });
        let gave = |own: &str| {
            let mut back = self.helpers.iter().rev();
            let gave = back.find(|(t, _, said)| *t <= at + SOON && said.contains(own.trim()));
            gave.map(|(_, asks, _)| &**asks)
        };
        let own = said.lines().filter_map(|l| l.strip_prefix(desk::OWN));
        let asks: Vec<&str> = own.map(gave).collect::<Option<_>>()?;
        let given = |line: &str| said.contains(line) || asks.iter().any(|a| a.contains(line));
        let strange = self
            .strange
            .iter()
            .any(|(t, l)| *t <= at + SOON && given(l));
        (held && !strange).then_some(asks)
    }
}

// Whether `said` names the rule `name`. In a sentence that named a task before it, the name is of that task's title.
pub fn names(said: &str, name: &str) -> bool {
    said.match_indices(name).any(|(at, _)| {
        let before = &said[..at];
        let ends = [". ", "; ", "\n"].iter();
        let from = ends.filter_map(|e| before.rfind(e).map(|i| i + e.len()));
        let sentence = &before[from.max().unwrap_or(0)..];
        !sentence.split_whitespace().any(task)
    })
}

// Whether `word` is a task's or an owed item's number: `S12`, `T3`, `#45`.
fn task(word: &str) -> bool {
    let word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '#');
    let number = word.strip_prefix(['S', 'T', '#']).unwrap_or_default();
    !number.is_empty() && number.chars().all(|c| c.is_ascii_digit())
}

// The words of `said` without the stops and marks about them.
fn words(said: &str) -> Vec<&str> {
    let all = said.split_whitespace();
    let all = all.map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()));
    all.filter(|w| !w.is_empty()).collect()
}

// Whether `said` holds words of the last of the messages `sent`.
pub fn quotes(said: &str, sent: &[String]) -> bool {
    let flat = |words: &[&str]| format!(" {} ", words.join(" "));
    let last = sent.iter().rev().take(RECENT);
    let last: Vec<String> = last.map(|t| flat(&words(t))).collect();
    said.lines().enumerate().any(|(n, line)| {
        let words = words(line);
        let whole = n > 0 && words.len() >= WHOLE;
        let run = if whole { words.len().min(RUN) } else { RUN };
        let mut runs = words.windows(run).map(flat);
        runs.any(|r| last.iter().any(|t| t.contains(&r)))
    })
}
