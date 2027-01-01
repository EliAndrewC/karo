// The GM's asks for the breakdown of the tasks' time that were not answered with the report (`make ttt-shown`, S3019): the number of their
// complaint "why am I not seeing this here?".
//
// An ask is a message they typed. One for now is judged by what the session wrote before they typed again, one for later by the first message
// that shows the report. What meets it is what they wanted at that time: to 2026-12-30T19:10Z a bullet a step on their screen, since then the
// link to the page of `make ttt`, with no lists beside it. What stands in a tool's output alone was shown to nobody.
//
// A message that a program cannot surely tell is printed whole and stands in neither figure, as does an ask for later that waits. An ask
// belongs to the hours in which it was settled, or one that waited from the hours before would be in none.
//
// The last line is `NUMBER <asks not met> WORK <asks>`, a count and no rate, for asks are few. Lists put on the screen unasked since the link
// is wanted are printed, in neither figure: they are no answer to an ask.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_gate_core::Reply;
use serde_json::Value;

use super::drawn::arrival;
use super::screen::{read, Reads};
use super::text;
use crate::watchdog::reply;

mod told;
use told::{built, found, message, names, page, Task, RANKS};

// Since when the GM wants the page's link in place of lists: "I probably want to always look at the HTML version".
const LINKED: &str = "2026-12-30T19:10:00";

// Where every report's pages stand, under the repository's common directory (`measure_usage`'s `ttt/page.rs`).
const PAGES: &str = "karo-ttt-pages";

// Whether the page `name` is one of `make ttt`: it is named for its make up to the first dot, and before 2026-12-31 its name opened with the date.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved, TASK_USAGE_LOGGED.ttt_told_one_way
fn of_ttt(name: &str) -> bool {
    name.starts_with("ttt.") || name.starts_with(|c: char| c.is_ascii_digit())
}

// How long after the breakdown was last spoken of `the report` still means it.
// PROCESS: GUESS
const TALK_S: f64 = 6.0 * 3600.0;

// From how many steps on a message puts the report's lists on the screen, and does not quote a few of them.
// PROCESS: GUESS
const LISTS: usize = 5;

const NAMED: &str = r"(?:TTTs?|breakdowns?|time, turns,? and tokens)\b";
const CUE: &str = r"(?:(?:can|could|would|will) you|are you able to|please|(?:i'd|i would|we'd|i) (?:also |still )*(?:like|love|want)|we can|let'?s|(?:^|[,;] |\b(?:then|just|and|but) )(?=(?:show|give|send) (?:me|us)))\b";

#[derive(Debug, Default)]
struct Ask {
    later: bool,
    names: Vec<String>,
    on_screen: bool,
}

// What a message of the GM's is, `talk` being whether the breakdown was spoken of lately.
#[derive(Debug)]
enum Said {
    Ask(Ask),
    Doubtful,
    Other,
}

fn sentences(said: &str) -> impl Iterator<Item = &str> {
    static END: LazyLock<Regex> = LazyLock::new(|| built(r"(?<=[.?!])\s+|\n+"));
    END.split(said).map_while(Result::ok)
}

fn classed(said: &str, talk: bool) -> Said {
    let low = said.to_lowercase();
    if !["ttt", "breakdown", "report", "time, turns"]
        .iter()
        .any(|w| low.contains(w))
    {
        return Said::Other;
    }
    static ASK: LazyLock<Regex> = LazyLock::new(|| {
        built(&format!(
            r"(?i){CUE}.{{0,80}}?\b(?:show|give|send|link|get|run|do|make|see|have|print)\b (?:me |us )?(?:(?!(?:in|on|about|relating|changes?|tasks?)\b)[\w'-]+,? ){{0,6}}?(?:{NAMED}|reports?\b(?! (?:on|of|about)\b))"
        ))
    });
    static THAT: LazyLock<Regex> = LazyLock::new(|| {
        built(&format!(
            r"(?i)^(?=.*(?:{NAMED}|\breports?\b)).*?{CUE}.{{0,80}}?(?:\b(?:show|give|send) (?:me|us) (?:that|it|this|them)\b|\banother run at )"
        ))
    });
    static MAYBE: LazyLock<Regex> = LazyLock::new(|| {
        built(&format!(
            r"(?i)^(?=.*(?<!in the )(?<!of the )(?<!on the )(?<!to the )(?:{NAMED}|\breports?\b)).*?(?:{CUE}.{{0,80}}?\b(?:show|give|send|see)\b|looking forward to)"
        ))
    });
    static BY_NAME: LazyLock<Regex> = LazyLock::new(|| built(&format!("(?i){NAMED}")));
    static LATER: LazyLock<Regex> = LazyLock::new(|| {
        built(
            r"(?i)\b(?:once|as soon as|when (?:those|these|they|it|that|this|both|you|we)|after (?:we|you|they|it|both)|then we can)\b",
        )
    });
    static SCREEN: LazyLock<Regex> = LazyLock::new(|| {
        built(r"(?i)\b(?:on (?:the|my) screen|in (?:the|my|this) (?:terminal|session|window))\b")
    });
    static BARE: LazyLock<Regex> = LazyLock::new(|| built(r"(?<![\w-])\d{4}(?![\w-])"));
    // the reports that have a page beside the breakdown's, which the GM asks for by these names
    static ANOTHER: LazyLock<Regex> =
        LazyLock::new(|| built(r"(?i)\b(?:promotion|validation|usage) reports?\b"));
    static OF_ANOTHER: LazyLock<Regex> =
        LazyLock::new(|| built(r"(?i)^(?!.*\btasks?\b).*\b(?:promotions?|validations?)\b"));
    let mut maybe = false;
    for s in sentences(said) {
        let own = ANOTHER.replace_all(s, "other");
        if own != s && found(&BY_NAME, &own).is_none() {
            continue;
        }
        let s = own.as_ref();
        let asks = found(&ASK, s).or_else(|| found(&THAT, s)).is_some();
        if !asks || !(talk || found(&BY_NAME, s).is_some()) {
            maybe |= asks || found(&MAYBE, s).is_some();
            continue;
        }
        // the GM says a task's number without its letter too
        let mut names = names(s);
        let bare = BARE.find_iter(s).map_while(Result::ok);
        names.extend(bare.map(|m| format!("S{}", m.as_str())));
        // a breakdown, but of a promotion's time and no task's
        if names.is_empty() && found(&OF_ANOTHER, s).is_some() {
            maybe = true;
            continue;
        }
        return Said::Ask(Ask {
            later: found(&LATER, s).is_some(),
            names,
            on_screen: found(&SCREEN, said).is_some(),
        });
    }
    if maybe {
        Said::Doubtful
    } else {
        Said::Other
    }
}

// Whether the GM finds fault with a report in `said`, by the sentence that does.
fn complaint(said: &str) -> Option<&str> {
    static NAMES: LazyLock<Regex> = LazyLock::new(|| built(&format!(r"(?i){NAMED}|\breports?\b")));
    static FAULT: LazyLock<Regex> = LazyLock::new(|| {
        built(
            r"(?i)\b(?:do not|don't) (?:like|understand)\b|doesn't make\b|\btoo much\b|whatever happened|why am i not|\bconfus|not (?:very )?(?:meaningful|helpful)|too (?:big|long)",
        )
    });
    found(&NAMES, said)?;
    sentences(said).find(|s| found(&FAULT, s).is_some())
}

// How a message answers an ask, the worst first; what shows nothing of the breakdown is no answer.
#[derive(Clone, Debug, PartialEq, PartialOrd)]
enum Answer {
    // what stands in place of the report
    Instead(&'static str),
    Unread(String),
    Faulty(String),
    Met,
}

// The pages of `make ttt`, by the file's name, the newest last.
struct Pages {
    dir: PathBuf,
    all: Vec<Vec<Task>>,
}

impl Pages {
    fn of(common: &Path) -> Self {
        let dir = common.join(PAGES);
        let files = std::fs::read_dir(&dir).into_iter().flatten().flatten();
        let mut files: Vec<_> = files
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| e == "html"))
            .filter(|p| p.file_name().is_some_and(|n| of_ttt(&n.to_string_lossy())))
            .collect();
        files.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
        let read = |p: &PathBuf| std::fs::read_to_string(p).ok().map(|t| page(&t));
        let all = files.iter().filter_map(read).collect();
        Self { dir, all }
    }

    // The page of `make ttt` that `said` links to: its name, and its tasks where it still stands.
    fn linked(&self, said: &str) -> Option<(String, Option<Vec<Task>>)> {
        static LINK: LazyLock<Regex> =
            LazyLock::new(|| built(&format!(r"(?<={PAGES}/)[\w.-]+\.html")));
        let mut names = LINK.find_iter(said).map_while(Result::ok);
        let name = names.find(|m| of_ttt(m.as_str()))?.as_str();
        let text = std::fs::read_to_string(self.dir.join(name));
        Some((name.to_owned(), text.ok().map(|t| page(&t))))
    }

    // Whether `said` shows the report, on the screen or by its link.
    fn shown(&self, said: &str) -> bool {
        self.linked(said).is_some() || !message(said).is_empty()
    }

    // The task of `told` as a page has it, a rank alone being another task on each: of several pages the one it leaves out least of. `make ttt` cuts
    // the steps otherwise each time it changes, so a list is held whole to one page and not to the newest.
    fn record(&self, told: &Task) -> Option<&Task> {
        let ids: Vec<&String> = told.names.iter().filter(|n| !rank(n)).collect();
        let all = self.all.iter().rev().flatten();
        let theirs = all.filter(|t| ids.iter().any(|n| t.names.contains(n)));
        theirs.min_by_key(|t| told.left_out(t))
    }
}

fn rank(name: &str) -> bool {
    RANKS.contains(&name)
}

// The tasks asked for that `told` leaves out: where none is named all four ranks, or the numbers of `whole`, the report's own. One of fewer than
// four tasks gives none a rank.
fn missing(ask: &Ask, told: &[Task], whole: Option<&[Task]>) -> Vec<String> {
    let has = |n: &str| told.iter().any(|t| t.names.iter().any(|m| m == n));
    let ranked = told.iter().any(|t| t.names.iter().any(|n| rank(n)));
    let mut wanted = ask.names.clone();
    if wanted.is_empty() && ranked {
        wanted.extend(RANKS.map(str::to_owned));
    } else if wanted.is_empty() {
        let whole = whole.into_iter().flatten().flat_map(|t| &t.names);
        wanted.extend(whole.filter(|n| !rank(n)).cloned());
    }
    wanted.retain(|n| !has(n) && (ranked || !rank(n)));
    wanted
}

// The first fault of the tasks `told`, by `fault`.
fn faults(
    ask: &Ask,
    told: &[Task],
    whole: Option<&[Task]>,
    fault: impl Fn(&Task) -> Option<String>,
) -> Answer {
    let left = missing(ask, told, whole);
    if !left.is_empty() {
        return Answer::Faulty(format!("some of the tasks missing: {}", left.join(", ")));
    }
    let named = |t: &Task| fault(t).map(|f| format!("{f} ({})", t.names.join(", ")));
    told.iter()
        .find_map(named)
        .map_or(Answer::Met, Answer::Faulty)
}

fn lists(told: &[Task]) -> bool {
    told.iter().map(|t| t.steps.len()).sum::<usize>() >= LISTS
}

// What `said`, written at `at`, shows of the breakdown `ask` wants; none where it shows nothing.
fn answer(ask: &Ask, at: &str, said: &str, pages: &Pages) -> Option<Answer> {
    static TIME: LazyLock<Regex> = LazyLock::new(|| built(r"\d ?(?:h|m|min|s)\b"));
    let told = message(said);
    let link = pages.linked(said);
    if at >= LINKED && !ask.on_screen {
        return match link {
            Some(_) if lists(&told) => Some(Answer::Faulty("the lists on the screen too".into())),
            Some((name, None)) => Some(Answer::Unread(name)),
            Some((_, Some(on))) => Some(faults(ask, &on, None, Task::page_fault)),
            None if lists(&told) => Some(Answer::Instead("lists and no link")),
            None => instead(said, &TIME),
        };
    }
    if told.is_empty() {
        return instead(said, &TIME);
    }
    let whole = link.and_then(|l| l.1);
    let fault = |t: &Task| t.fault(pages.record(t));
    Some(faults(ask, &told, whole.as_deref(), fault))
}

// What `said` has of the tasks' time in place of the report.
fn instead(said: &str, time: &Regex) -> Option<Answer> {
    static FILE: LazyLock<Regex> = LazyLock::new(|| built(r"/[\w./-]*ttt[\w./-]*"));
    let tells = |l: &&str| found(time, l).is_some();
    let bullets = said.lines().filter(|l| l.starts_with("- "));
    let prose = bullets.filter(tells).filter(|l| !names(l).is_empty());
    if prose.count() > 1 {
        return Some(Answer::Instead("one bullet of prose a task"));
    }
    let row = said.lines().filter(|l| l.starts_with('|')).find(tells);
    if row.is_some() && !names(said).is_empty() {
        return Some(Answer::Instead("tables in its place"));
    }
    let paths = FILE.find_iter(said).map_while(Result::ok);
    let mut alone = paths.filter_map(|m| match m.as_str().split_once(&format!("{PAGES}/")) {
        Some((_, name)) => of_ttt(name).then_some("a link alone"),
        None => Some("a path alone"),
    });
    alone.next().map(Answer::Instead)
}

// One message, by whom and when.
struct Line {
    at: String,
    gm: bool,
    // whether it came into a turn that ran, so that it asks for nothing again
    queued: bool,
    said: String,
}

#[derive(Default)]
struct Talk(Vec<Line>);

impl Reads for Talk {
    // An ask for later may wait for days.
    // PROCESS: GUESS
    const BACK_S: f64 = 7.0 * 86_400.0;

    fn line(&mut self, line: &str, _inside: bool) {
        if line.contains("\"type\":\"tool_result\"") {
            return;
        }
        let Ok(r) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let gm = matches!(arrival(&r), Some(("gm", _)));
        if !gm && r["type"] != "assistant" {
            return;
        }
        let queued = r["type"] == "attachment";
        let from = if queued {
            &r["attachment"]["prompt"]
        } else {
            &r["message"]["content"]
        };
        let said = text(from).unwrap_or_default();
        if said.contains(char::is_alphanumeric) {
            let at = r["timestamp"].as_str().unwrap_or_default();
            let at = at.chars().take(19).collect();
            self.0.push(Line {
                at,
                gm,
                queued,
                said,
            });
        }
    }
}

// What became of an ask, and by which message.
enum End {
    Waits,
    At(usize, Answer),
    Never(String),
}

impl Talk {
    // The messages of the GM's that ask, and those that may.
    fn asks(&self) -> (Vec<(usize, Ask)>, Vec<usize>) {
        static BY_NAME: LazyLock<Regex> = LazyLock::new(|| built(&format!("(?i){NAMED}")));
        static THEM: LazyLock<Regex> = LazyLock::new(|| built(r"(?i)\b(?:them|the two|both)\b"));
        let (mut asks, mut doubtful) = (Vec::<(usize, Ask)>::new(), Vec::new());
        let mut spoken = f64::MIN;
        for (n, l) in self.0.iter().enumerate() {
            let at = karo_os::iso::parse(&format!("{}Z", l.at)).unwrap_or(0.0);
            if l.gm {
                match classed(&l.said, at - spoken < TALK_S) {
                    Said::Ask(mut ask) => {
                        if ask.later && ask.names.is_empty() && found(&THEM, &l.said).is_some() {
                            let last = asks.iter().rev().find(|(_, a)| !a.names.is_empty());
                            ask.names = last.map(|(_, a)| a.names.clone()).unwrap_or_default();
                        }
                        asks.push((n, ask));
                    }
                    Said::Doubtful => doubtful.push(n),
                    Said::Other => {}
                }
            }
            if found(&BY_NAME, &l.said).is_some() {
                spoken = at;
            }
        }
        (asks, doubtful)
    }

    // The end of the ask that message `n` makes.
    fn end(&self, n: usize, ask: &Ask, pages: &Pages) -> End {
        let after = self.0.iter().enumerate().skip(n + 1);
        let answers = |(k, l): (usize, &Line)| {
            let own = Some(l).filter(|l| !l.gm)?;
            answer(ask, &own.at, &own.said, pages).map(|a| (k, a))
        };
        if ask.later {
            // of the tasks named, the first that tells any
            let theirs = |l: &Line| {
                let on = pages.linked(&l.said).and_then(|p| p.1).unwrap_or_default();
                let told = message(&l.said);
                let mut all = told.iter().chain(&on).flat_map(|t| &t.names);
                ask.names.is_empty() || all.any(|m| ask.names.contains(m))
            };
            let shown = after
                .filter(|(_, l)| !l.gm && pages.shown(&l.said) && theirs(l))
                .find_map(answers);
            return shown.map_or(End::Waits, |(k, a)| End::At(k, a));
        }
        let again = |(_, l): &(usize, &Line)| l.gm && !l.queued;
        let before = after.clone().take_while(|x| !again(x));
        let mut best: Option<(usize, Answer)> = None;
        for (k, a) in before.filter_map(answers) {
            if best.as_ref().is_none_or(|b| b.1 < a) {
                best = Some((k, a));
            }
        }
        let late = after.skip_while(|x| !again(x)).filter_map(answers);
        let late = late.map(|(k, _)| &self.0[k].at).next();
        best.map_or_else(
            || {
                End::Never(late.map_or_else(
                    || "no answer".to_owned(),
                    |at| format!("shown only after the GM wrote again, at {at}"),
                ))
            },
            |(k, a)| End::At(k, a),
        )
    }
}

// `said` on one line, its opening words alone.
fn opening(said: &str) -> String {
    let one: Vec<&str> = said.split_whitespace().collect();
    one.join(" ").chars().take(100).collect()
}

// The lines on what one session's window holds, the asks not met, and the asks.
fn told_of(talk: &Talk, (since, until): (&str, &str), pages: &Pages) -> (String, [usize; 2]) {
    let (asks, doubtful) = talk.asks();
    let lines = &talk.0;
    let within = |at: &str| since <= at;
    let mut out = String::new();
    let (mut missed, mut all) = (0, 0);
    let mut answered = BTreeSet::new();
    let mut complaints: Vec<(usize, usize, &str)> = Vec::new();
    let mut shown = None;
    for (n, l) in lines.iter().enumerate() {
        if !l.gm && pages.shown(&l.said) {
            shown = Some(n);
        } else if l.gm && within(&l.at) {
            let found = complaint(&l.said);
            complaints.extend(shown.zip(found).map(|(k, s)| (k, n, s)));
        }
    }
    let complained = |k: usize| {
        let of = complaints.iter().filter(move |c| c.0 == k);
        of.fold(String::new(), |mut folded, (_, n, s)| {
            let _ = writeln!(folded, "  COMPLAINT {}: \"{}\"", lines[*n].at, opening(s));
            folded
        })
    };
    for (n, ask) in &asks {
        let l = &lines[*n];
        let end = talk.end(*n, ask, pages);
        let settled = match &end {
            End::At(k, _) if ask.later => &lines[*k].at,
            _ => &l.at,
        };
        if let End::At(k, _) = &end {
            answered.insert(*k);
        }
        let waits = matches!(end, End::Waits);
        if !waits && !within(settled) {
            continue;
        }
        let _ = write!(out, "{} \"{}\": ", l.at, opening(&l.said));
        let mut count = |met: bool| {
            all += 1;
            missed += usize::from(!met);
        };
        let _ = match end {
            End::Waits => {
                let time = |at: &str| karo_os::iso::parse(&format!("{at}Z")).unwrap_or(0.0);
                let hours = (time(until) - time(&l.at)) / 3600.0;
                writeln!(out, "WAITING, asked for later, {hours:.1} hours by now")
            }
            End::Never(why) => {
                count(false);
                writeln!(out, "NOT MET, {why}")
            }
            End::At(k, a) => {
                let (at, more) = (&lines[k].at, complained(k));
                match a {
                    Answer::Met => {
                        count(true);
                        write!(out, "met at {at}\n{more}")
                    }
                    Answer::Unread(page) => {
                        write!(
                            out,
                            "NOT KNOWN, the page linked at {at} is gone: {page}\n{more}"
                        )
                    }
                    Answer::Faulty(why) => {
                        count(false);
                        write!(out, "NOT MET at {at}, {why}\n{more}")
                    }
                    Answer::Instead(why) => {
                        count(false);
                        write!(out, "NOT MET at {at}, {why}\n{more}")
                    }
                }
            }
        };
    }
    for (n, l) in lines.iter().enumerate() {
        let unasked = !l.gm && l.at.as_str() >= LINKED && within(&l.at) && !answered.contains(&n);
        if unasked && lists(&message(&l.said)) {
            let _ = write!(
                out,
                "{} UNASKED, lists on the screen: \"{}\"\n{}",
                l.at,
                opening(&l.said),
                complained(n)
            );
        }
    }
    for n in doubtful {
        let l = &lines[n];
        if within(&l.at) {
            let _ = writeln!(out, "DOUBTFUL {}: {}", l.at, l.said.replace('\n', " / "));
        }
    }
    (out, [missed, all])
}

// `make ttt-shown SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    let (hours, read) = match read::<Talk>(common, "ttt-shown", asked, now) {
        Ok(read) => read,
        Err(refused) => return refused,
    };
    let pages = Pages::of(common);
    let until = if asked.1.is_empty() { now } else { asked.1 };
    let window = (asked.0.trim_end_matches('Z'), until.trim_end_matches('Z'));
    let (mut said, mut missed, mut all) = (String::new(), 0, 0);
    for talk in &read {
        let (lines, [m, a]) = told_of(talk, window, &pages);
        said += &lines;
        (missed, all) = (missed + m, all + a);
    }
    let _ = writeln!(
        said,
        "{missed} of {all} asks for the breakdown were not met, in {hours:.1} hours; those waiting, not known and doubtful, and lists unasked, are in neither figure\nNUMBER {missed} WORK {all}"
    );
    reply(said, String::new(), 0)
}

#[cfg(test)]
mod tests;
