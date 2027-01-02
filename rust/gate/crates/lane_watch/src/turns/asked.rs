// The GM's asks for the breakdown of the tasks' time that were not answered with the report (`make ttt-shown`, S3019): the number of their
// complaint "why am I not seeing this here?".
//
// An ask is a message they typed. One for now is judged by what the session wrote before they typed again, one for later by the first message
// that shows the report. What meets it is what they wanted at that time: to 2026-12-30T19:10Z a bullet a step on their screen, since then the
// link to the page of `make ttt` that tells the tasks asked for (`covers`), with no lists beside it. What stands in a tool's output alone was shown
// to nobody, and neither was a page that is gone.
//
// A message that a program cannot surely tell is printed whole and stands in neither figure, as does an answer that it cannot, and an ask for later
// that waits, up to `LATER_S`. How many there are of each stands above the last line. An ask belongs to the hours in which it was settled, or one
// that waited from the hours before would be in none.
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

mod covers;
mod told;
use covers::{hours, Fit, Hours, Page};
use told::{built, found, message, names, Task, RANKS};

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

// How long an ask for later may wait: what it waited for is mostly done within the day.
// PROCESS: GUESS
const LATER_S: f64 = 24.0 * 3600.0;

// How long a page is kept, so that one gone sooner was not swept (`KEPT_S` in `measure_usage`'s `ttt/page.rs`).
// PROCESS: GUESS
const KEPT_S: f64 = 7.0 * 86_400.0;

const NAMED: &str = r"(?:TTTs?|breakdowns?|time, turns,? and tokens)\b";
const CUE: &str = r"(?:(?:can|could|would|will) you|are you able to|please|(?:i'd|i would|we'd|i) (?:also |still )*(?:like|love|want)|we can|let'?s|(?:^|[,;] |\b(?:then|just|and|but) )(?=(?:show|give|send) (?:me|us)))\b";

#[derive(Debug, Default)]
struct Ask {
    later: bool,
    names: Vec<String>,
    on_screen: bool,
    hours: Hours,
    // whether it wants a link they were given before
    again: bool,
    // the sentence that asks
    words: String,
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
            r"(?i){CUE}.{{0,80}}?\b(?:show|give|send|link|get|run|do|make|see|have|print|prepare|produce|generate)\b (?:me |us )?(?:(?!(?:in|on|about|relating|changes?|tasks?)\b)[\w'-]+,? ){{0,6}}?(?:{NAMED}|reports?\b(?! (?:on|of|about)\b))"
        ))
    });
    static THAT: LazyLock<Regex> = LazyLock::new(|| {
        built(&format!(
            r"(?i)^(?=.*(?:{NAMED}|\breports?\b)).*?{CUE}.{{0,80}}?(?:\b(?:show|give|send) (?:me|us) (?:that|it|this|them)\b|\banother run at )"
        ))
    });
    static MAYBE: LazyLock<Regex> = LazyLock::new(|| {
        built(&format!(
            r"(?i)^(?=.*(?<!in the )(?<!of the )(?<!on the )(?<!to the )(?:{NAMED}|\breports?\b)).*?(?:{CUE}.{{0,80}}?\b(?:show|give|send|see|prepare|produce|generate)\b|looking forward to)"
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
    // the link asked for once more, its report named in this sentence or the one before
    static RELINK: LazyLock<Regex> = LazyLock::new(|| {
        built(&format!(
            r"(?i){CUE}.{{0,80}}?\b(?:(?:link|page|file)\b.{{0,40}}?\bagain|(?:relink|re-?send))\b"
        ))
    });
    static BEFORE: LazyLock<Regex> = LazyLock::new(|| {
        built(
            r"(?i)\b(?:link|page|file)\b.*\bagain\b|\brelink|\bre-?send|\bremind me (?:of|where|what) (?:the|that|your) (?:link|page|file)\b",
        )
    });
    // a task that only says since when
    static SINCE_TASK: LazyLock<Regex> = LazyLock::new(|| {
        built(r"(?i)\bsince (?:standalone |task )?(?:S\d+|\d{4}|F?\d{3}[. ]T\d+)\b(?! ?-)")
    });
    // a breakdown of something else's time: `the breakdown of that time`
    static OF_ELSE: LazyLock<Regex> = LazyLock::new(|| {
        built(
            r"(?i)^(?!.*(?:\bTTTs?\b|time, turns|\btasks?\b)).*\bbreakdowns? of (?!what we\b|our\b|both\b|them\b|each\b|the (?:two|three|four)\b)",
        )
    });
    // the reports that have a page beside the breakdown's, which the GM asks for by these names
    static ANOTHER: LazyLock<Regex> =
        LazyLock::new(|| built(r"(?i)\b(?:promotion|validation|usage) reports?\b"));
    static OF_ANOTHER: LazyLock<Regex> =
        LazyLock::new(|| built(r"(?i)^(?!.*\btasks?\b).*\b(?:promotions?|validations?)\b"));
    let mut maybe = false;
    let mut named_before = false;
    for s in sentences(said) {
        let own = ANOTHER.replace_all(s, "other");
        let whole = s;
        if own != s && found(&BY_NAME, &own).is_none() {
            continue;
        }
        let s = own.as_ref();
        let named = found(&BY_NAME, s).is_some();
        let relink = (named || named_before) && found(&RELINK, s).is_some();
        named_before = named;
        let asks = relink || found(&ASK, s).or_else(|| found(&THAT, s)).is_some();
        if !(asks && (talk || named || relink)) {
            maybe |= asks || found(&MAYBE, s).is_some();
            continue;
        }
        // the GM says a task's number without its letter too
        let of = SINCE_TASK.replace_all(s, "since then");
        let mut names = names(&of);
        let bare = BARE.find_iter(&of).map_while(Result::ok);
        names.extend(bare.map(|m| format!("S{}", m.as_str())));
        // a breakdown, but of a promotion's time or a gap's and no task's
        let no_task = names.iter().all(|n| rank(n));
        if (names.is_empty() && found(&OF_ANOTHER, s).is_some())
            || (no_task && found(&OF_ELSE, s).is_some())
        {
            maybe = true;
            continue;
        }
        return Said::Ask(Ask {
            later: found(&LATER, s).is_some(),
            names,
            on_screen: found(&SCREEN, said).is_some(),
            hours: hours(s),
            again: found(&BEFORE, s).is_some(),
            words: whole.trim().to_owned(),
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
    Unsure(String),
    // what the page met it with covers, nothing for a list
    Met(String),
}

// The pages of `make ttt`, by the file's name, the newest last.
struct Pages {
    dir: PathBuf,
    all: Vec<Vec<Task>>,
    now: f64,
}

impl Pages {
    fn of(common: &Path, now: f64) -> Self {
        let dir = common.join(PAGES);
        let files = std::fs::read_dir(&dir).into_iter().flatten().flatten();
        let mut files: Vec<_> = files
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| e == "html"))
            .filter(|p| p.file_name().is_some_and(|n| of_ttt(&n.to_string_lossy())))
            .collect();
        files.sort_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
        let read = |p: &PathBuf| Page::read(p).map(|p| p.tasks);
        let all = files.iter().filter_map(read).collect();
        Self { dir, all, now }
    }

    // The names of the pages of `make ttt` that `said` links to.
    fn linked(said: &str) -> Vec<String> {
        static LINK: LazyLock<Regex> =
            LazyLock::new(|| built(&format!(r"(?<={PAGES}/)[\w.-]+\.html")));
        if !said.contains(PAGES) {
            return Vec::new();
        }
        let names = LINK.find_iter(said).map_while(Result::ok);
        let names = names.map(|m| m.as_str().to_owned());
        names.filter(|n| of_ttt(n)).collect()
    }

    fn read(&self, name: &str) -> Option<Page> {
        Page::read(&self.dir.join(name))
    }

    // The tasks of every page linked in `said` that stands.
    fn tasks(&self, said: &str) -> Vec<Task> {
        let pages = Self::linked(said).into_iter();
        pages
            .filter_map(|n| self.read(&n))
            .flat_map(|p| p.tasks)
            .collect()
    }

    // Whether `said` shows the report, on the screen or by its link.
    fn shown(said: &str) -> bool {
        !Self::linked(said).is_empty() || !message(said).is_empty()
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
        .map_or_else(|| Answer::Met(String::new()), Answer::Faulty)
}

fn lists(told: &[Task]) -> bool {
    told.iter().map(|t| t.steps.len()).sum::<usize>() >= LISTS
}

// An ask against the links given before it and since.
struct Judged<'a> {
    ask: &'a Ask,
    asked: f64,
    // every link the session gave, with when, and how many of them before the ask
    links: &'a [(f64, String)],
    before: usize,
    pages: &'a Pages,
}

impl Judged<'_> {
    // How the page `name`, linked in a message of the time `shown`, answers the ask.
    fn link(&self, name: &str, shown: f64) -> Answer {
        let (ask, pages) = (self.ask, self.pages);
        let Some(page) = pages.read(name) else {
            // one gone sooner than any page is swept was never there, or the GM opens nothing
            let first = self.links.iter().find(|(_, n)| n == name);
            let first = first.map_or(shown, |(at, _)| *at);
            return if pages.now - first > KEPT_S {
                Answer::Unread(name.to_owned())
            } else {
                Answer::Faulty(format!("the page linked does not stand: {name}"))
            };
        };
        if page.tasks.is_empty() {
            return Answer::Faulty(format!("no task on the page linked: {name}"));
        }
        let told = faults(ask, &page.tasks, None, Task::page_fault);
        if !matches!(told, Answer::Met(_)) {
            return told;
        }
        let met = || Answer::Met(format!(", {}", page.words()));
        // the page that tells the tasks named is theirs, whatever its hours
        if ask.names.iter().any(|n| !rank(n)) {
            return met();
        }
        let sent = &self.links[..self.before];
        let unsure = |why: &str| {
            let words = opening(&ask.words, 400);
            Answer::Unsure(format!("{why}: {}; asked: \"{words}\"", page.words()))
        };
        if ask.again {
            if sent.last().is_some_and(|(_, n)| n == name) {
                return met();
            }
            if sent.iter().any(|(_, n)| n == name) {
                return unsure("a page given before, and not the last");
            }
        }
        let last = || pages.read(&sent.last()?.1)?.ends();
        match page.fit(ask.hours, (self.asked, shown), ask.later, last()) {
            Fit::Covers => met(),
            Fit::Other => Answer::Faulty(format!(
                "the page is not of the tasks asked for: {}",
                page.words()
            )),
            Fit::Unsure(why) => unsure(why),
        }
    }

    // What `said`, written at `at`, shows of the breakdown the ask wants; none where it shows nothing.
    fn answer(&self, at: &str, said: &str) -> Option<Answer> {
        static TIME: LazyLock<Regex> = LazyLock::new(|| built(r"\d ?(?:h|m|min|s)\b"));
        let (ask, pages) = (self.ask, self.pages);
        let told = message(said);
        if at >= LINKED && !ask.on_screen {
            let links = Pages::linked(said);
            let mut each = links.iter().map(|n| self.link(n, seconds(at)));
            let Some(first) = each.next() else {
                return if lists(&told) {
                    Some(Answer::Instead("lists and no link"))
                } else {
                    instead(said, &TIME)
                };
            };
            if lists(&told) {
                return Some(Answer::Faulty("the lists on the screen too".into()));
            }
            // an older page may be named beside the one that answers
            return Some(each.fold(first, |best, a| if best < a { a } else { best }));
        }
        if told.is_empty() {
            return instead(said, &TIME);
        }
        let whole = pages.tasks(said);
        let fault = |t: &Task| t.fault(pages.record(t));
        Some(faults(ask, &told, Some(&whole), fault))
    }
}

// The time `at` of a [`Line`].
pub(super) fn seconds(at: &str) -> f64 {
    karo_os::iso::parse(&format!("{at}Z")).unwrap_or(0.0)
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
pub(super) struct Line {
    pub(super) at: String,
    pub(super) gm: bool,
    // whether it came into a turn that ran, so that it asks for nothing again
    queued: bool,
    pub(super) said: String,
}

#[derive(Default)]
pub(super) struct Talk(pub(super) Vec<Line>);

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
    // an ask for later not answered by the time given
    Late(String),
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
            let at = seconds(&l.at);
            if l.gm {
                match classed(&l.said, at - spoken < TALK_S) {
                    Said::Ask(mut ask) => {
                        if ask.later && ask.names.is_empty() && found(&THEM, &ask.words).is_some() {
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

    // Every link the session gave to a page of `make ttt`, by the message that gave it.
    fn links(&self) -> Vec<(usize, (f64, String))> {
        let own = self.0.iter().enumerate().filter(|(_, l)| !l.gm);
        own.flat_map(|(n, l)| {
            let names = Pages::linked(&l.said).into_iter();
            names.map(move |name| (n, (seconds(&l.at), name)))
        })
        .collect()
    }

    // The end of the ask that message `n` makes, told at the time `until`, `given` being every link of the session's.
    fn end(
        &self,
        (n, ask): (usize, &Ask),
        given: &[(usize, (f64, String))],
        pages: &Pages,
        until: f64,
    ) -> End {
        let after = self.0.iter().enumerate().skip(n + 1);
        let before = given.iter().filter(|(k, _)| *k < n).count();
        let links: Vec<_> = given.iter().map(|(_, link)| link.clone()).collect();
        let judged = Judged {
            ask,
            asked: seconds(&self.0[n].at),
            links: &links,
            before,
            pages,
        };
        let answers = |(k, l): (usize, &Line)| {
            let own = Some(l).filter(|l| !l.gm)?;
            judged.answer(&own.at, &own.said).map(|a| (k, a))
        };
        if ask.later {
            // of the tasks named, the first that tells any
            let theirs = |l: &Line| {
                let told = message(&l.said);
                let on = pages.tasks(&l.said);
                let mut all = told.iter().chain(&on).flat_map(|t| &t.names);
                ask.names.is_empty() || all.any(|m| ask.names.contains(m))
            };
            let due = judged.asked + LATER_S;
            let shown = after
                .take_while(|(_, l)| seconds(&l.at) <= due)
                .filter(|(_, l)| !l.gm && Pages::shown(&l.said) && theirs(l))
                .find_map(answers);
            return match shown {
                Some((k, a)) => End::At(k, a),
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a Unix time in whole seconds, long after 1970"
                )]
                None if until > due => End::Late(karo_os::iso::utc(due as u64)),
                None => End::Waits,
            };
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

// `said` on one line, its first `most` letters alone.
fn opening(said: &str, most: usize) -> String {
    let one: Vec<&str> = said.split_whitespace().collect();
    one.join(" ").chars().take(most).collect()
}

// What stands beside the asks not met and the asks: what cannot be told, and what waits.
#[derive(Default)]
struct Counts {
    missed: usize,
    all: usize,
    doubtful: usize,
    waiting: usize,
    unknown: usize,
    unasked: usize,
}

// The lines on what one session's window holds, `counts` raised by them.
fn told_of(
    talk: &Talk,
    (since, until): (&str, &str),
    pages: &Pages,
    counts: &mut Counts,
) -> String {
    let (asks, doubtful) = talk.asks();
    let given = talk.links();
    let lines = &talk.0;
    let within = |at: &str| since <= at;
    let mut out = String::new();
    let mut answered = BTreeSet::new();
    let complaints = complaints_in(lines, since);
    for (n, ask) in &asks {
        let l = &lines[*n];
        let end = talk.end((*n, ask), &given, pages, seconds(until));
        let settled = match &end {
            End::At(k, _) if ask.later => &lines[*k].at,
            End::Late(due) => due,
            _ => &l.at,
        };
        if let End::At(k, _) = &end {
            answered.insert(*k);
        }
        let waits = matches!(end, End::Waits);
        if !waits && !within(settled) {
            continue;
        }
        let _ = write!(out, "{} \"{}\": ", l.at, opening(&l.said, 100));
        outcome(&mut out, end, (lines, &complaints), &l.at, until, counts);
    }
    unasked(&mut out, (lines, &complaints), since, &answered, counts);
    for n in doubtful {
        let l = &lines[n];
        if within(&l.at) {
            counts.doubtful += 1;
            let _ = writeln!(out, "DOUBTFUL {}: {}", l.at, l.said.replace('\n', " / "));
        }
    }
    out
}

// The GM's complaints of a report: the line that showed it, the line that complains and the sentence that does.
fn complaints_in<'a>(lines: &'a [Line], since: &str) -> Vec<(usize, usize, &'a str)> {
    let within = |at: &str| since <= at;
    let mut complaints = Vec::new();
    let mut shown = None;
    for (n, l) in lines.iter().enumerate() {
        if !l.gm && Pages::shown(&l.said) {
            shown = Some(n);
        } else if l.gm && within(&l.at) {
            let found = complaint(&l.said);
            complaints.extend(shown.zip(found).map(|(k, s)| (k, n, s)));
        }
    }
    complaints
}

// The lines on the complaints of the report that line `k` showed.
fn complained(lines: &[Line], complaints: &[(usize, usize, &str)], k: usize) -> String {
    let of = complaints.iter().filter(move |c| c.0 == k);
    of.fold(String::new(), |mut folded, (_, n, s)| {
        let _ = writeln!(
            folded,
            "  COMPLAINT {}: \"{}\"",
            lines[*n].at,
            opening(s, 100)
        );
        folded
    })
}

// What the line on an ask made at `asked` says of how it ended, `counts` raised by it.
fn outcome(
    out: &mut String,
    end: End,
    (lines, complaints): (&[Line], &[(usize, usize, &str)]),
    asked: &str,
    until: &str,
    counts: &mut Counts,
) {
    let mut count = |met: bool| {
        counts.all += 1;
        counts.missed += usize::from(!met);
    };
    let _ = match end {
        End::Waits => {
            counts.waiting += 1;
            let hours = (seconds(until) - seconds(asked)) / 3600.0;
            writeln!(out, "WAITING, asked for later, {hours:.1} hours by now")
        }
        End::Late(due) => {
            count(false);
            let hours = LATER_S / 3600.0;
            writeln!(
                out,
                "NOT MET, asked for later and not shown in {hours:.0} hours, by {due}"
            )
        }
        End::Never(why) => {
            count(false);
            writeln!(out, "NOT MET, {why}")
        }
        End::At(k, a) => {
            let (at, more) = (&lines[k].at, complained(lines, complaints, k));
            match a {
                Answer::Met(of) => {
                    count(true);
                    write!(out, "met at {at}{of}\n{more}")
                }
                Answer::Unsure(why) => {
                    counts.doubtful += 1;
                    write!(out, "DOUBTFUL at {at}, {why}\n{more}")
                }
                Answer::Unread(page) => {
                    counts.unknown += 1;
                    write!(
                            out,
                            "NOT KNOWN, the page linked at {at} is gone, older than pages are kept: {page}\n{more}"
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

// The lists that reached the screen unasked, each counted and told.
fn unasked(
    out: &mut String,
    (lines, complaints): (&[Line], &[(usize, usize, &str)]),
    since: &str,
    answered: &BTreeSet<usize>,
    counts: &mut Counts,
) {
    let within = |at: &str| since <= at;
    for (n, l) in lines.iter().enumerate() {
        let unasked = !l.gm && l.at.as_str() >= LINKED && within(&l.at) && !answered.contains(&n);
        if unasked && lists(&message(&l.said)) {
            counts.unasked += 1;
            let _ = write!(
                out,
                "{} UNASKED, lists on the screen: \"{}\"\n{}",
                l.at,
                opening(&l.said, 100),
                complained(lines, complaints, n)
            );
        }
    }
}

// `make ttt-shown SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    let (hours, read) = match read::<Talk>(common, "ttt-shown", asked, now) {
        Ok(read) => read,
        Err(refused) => return refused,
    };
    let pages = Pages::of(common, karo_os::iso::parse(now).unwrap_or(0.0));
    let until = if asked.1.is_empty() { now } else { asked.1 };
    let window = (asked.0.trim_end_matches('Z'), until.trim_end_matches('Z'));
    let (mut said, mut counts) = (String::new(), Counts::default());
    for talk in &read {
        said += &told_of(talk, window, &pages, &mut counts);
    }
    let Counts {
        missed,
        all,
        doubtful,
        waiting,
        unknown,
        unasked,
    } = counts;
    let _ = writeln!(
        said,
        "{missed} of {all} asks for the breakdown were not met, in {hours:.1} hours; in neither figure: {doubtful} doubtful, {waiting} waiting, {unknown} not known, {unasked} lists unasked\nNUMBER {missed} WORK {all}"
    );
    reply(said, String::new(), 0)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod passed_tests {
    use super::{seconds, Ask, End, Judged, Line, Pages, Reads as _, Talk};

    // Catches a torn line read as a message, two pages told in no order, and a reply with no list and no link taken for an answer.
    // Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
    #[test]
    fn what_cannot_be_read_and_what_says_nothing_of_it_answer_nothing() {
        let mut talk = Talk::default();
        talk.line("{", false);
        assert!(talk.0.is_empty());
        let d = karo_os::tempdir::TempDir::new("asked-pages");
        std::fs::create_dir_all(d.join(super::PAGES)).unwrap();
        for name in ["ttt.a.html", "ttt.b.html"] {
            std::fs::write(d.join(super::PAGES).join(name), "").unwrap();
        }
        let pages = Pages::of(d.path(), 0.0);
        assert_eq!(pages.all.len(), 2);
        let judged = Judged {
            ask: &Ask::default(),
            asked: 0.0,
            links: &[],
            before: 0,
            pages: &pages,
        };
        assert!(judged.answer("2027-01-01T00:00:00", "done").is_none());
    }

    // Catches an ask for later left waiting though a link showed the page that has its task, or ended by a page of another's.
    // Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
    #[test]
    fn an_ask_for_later_is_ended_by_the_page_that_tells_its_task() {
        let d = karo_os::tempdir::TempDir::new("asked-later");
        std::fs::create_dir_all(d.join(super::PAGES)).unwrap();
        let text = "<h2>1 min: S1</h2>\n<ul>\n<li><b>1 min: reading</b> (1 turn)</li>\n</ul>\n";
        std::fs::write(d.join(super::PAGES).join("ttt.a.html"), text).unwrap();
        let pages = Pages::of(d.path(), 0.0);
        let line = |gm: bool, said: String| Line {
            at: "2026-12-30T01:00:00".to_owned(),
            gm,
            queued: false,
            said,
        };
        let link = format!("It is at /x/{}/ttt.a.html", super::PAGES);
        let talk = Talk(vec![line(true, String::new()), line(false, link)]);
        let waits = |task: &str| {
            let ask = Ask {
                later: true,
                names: vec![task.to_owned()],
                ..Ask::default()
            };
            let until = seconds("2026-12-30T02:00:00");
            let end = talk.end((0, &ask), &talk.links(), &pages, until);
            matches!(end, End::Waits)
        };
        assert!(!waits("S1") && waits("S2"));
    }
}
