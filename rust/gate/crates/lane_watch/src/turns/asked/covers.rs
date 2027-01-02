// Whether a page of `make ttt` tells the tasks that an ask means (S3161): its own heading against the hours the GM stated, never what the message
// beside the link claims. Any sound page once met any ask, so one old link given to every ask passed.
//
// Where the ask states no hours that a program can tell, the page must have been made after the ask and reach near its time. What is neither surely
// of those tasks nor surely of others is doubtful, and is printed for a reader.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::told::{built, found, page, Task};

// How long before the time it is held to a page may end and still reach it.
// PROCESS: GUESS
const NEAR_S: f64 = 3600.0;

// How much of the stretch that the GM named a page must span, `~6 hours` being no exact figure.
// PROCESS: GUESS
const SPANNED: f64 = 0.75;

// The least that a night's work spans.
// PROCESS: GUESS
const NIGHT_S: f64 = 6.0 * 3600.0;

// By how much a page's stated times may miss the ones stated in the ask.
// PROCESS: NONE
const MINUTE_S: f64 = 60.0;

// What a page says it is of: how many tasks, finished from when to when.
#[derive(Debug)]
struct Head {
    from: f64,
    to: f64,
    words: String,
}

// A page that stands, and when its file was written.
#[derive(Debug)]
pub(super) struct Page {
    pub tasks: Vec<Task>,
    head: Option<Head>,
    made: f64,
}

impl Page {
    pub(super) fn read(at: &Path) -> Option<Self> {
        static HEAD: LazyLock<Regex> =
            LazyLock::new(|| built(r"<h1[^>]*>[^<]*?\b(\d+ tasks? finished (\S+Z) to (\S+Z))"));
        let html = std::fs::read_to_string(at).ok()?;
        let head = HEAD.captures(&html).ok().flatten().and_then(|c| {
            Some(Head {
                from: karo_os::iso::parse(&c[2])?,
                to: karo_os::iso::parse(&c[3])?,
                words: c[1].to_owned(),
            })
        });
        let made = at.metadata().and_then(|m| m.modified()).ok()?;
        let made = made.duration_since(std::time::UNIX_EPOCH).ok()?;
        Some(Self {
            tasks: page(&html),
            head,
            made: made.as_secs_f64(),
        })
    }

    // The page's own count of tasks and its hours.
    pub(super) fn words(&self) -> &str {
        self.head.as_ref().map_or("hours unread", |h| &h.words)
    }

    // Until when it tells the finished tasks.
    pub(super) fn ends(&self) -> Option<f64> {
        self.head.as_ref().map(|h| h.to)
    }

    // Whether it was made after `asked`, for a message written at `shown`; none where no record says. A file written since then was made again under
    // its name, and only hours that end between the two show that it stood by then.
    fn made_after(&self, asked: f64, shown: f64) -> Option<bool> {
        if self.made <= shown + 1.0 {
            return Some(self.made >= asked);
        }
        let ends = self.ends()?;
        (asked..=shown + 1.0).contains(&ends).then_some(true)
    }

    // How the page fits an ask for `hours` made at `asked` and answered at `shown`; `later` where the ask was for a time to come, and `last` the end of
    // the report shown before the ask.
    pub(super) fn fit(
        &self,
        hours: Hours,
        (asked, shown): (f64, f64),
        later: bool,
        last: Option<f64>,
    ) -> Fit {
        let Some(head) = &self.head else {
            return Fit::Unsure("its heading gives no hours");
        };
        // what an ask for later waited for finished after the ask
        let base = if later { shown } else { asked };
        let begins = match hours {
            Hours::Between(from, to) => {
                let holds = head.from <= from + MINUTE_S && head.to >= to - MINUTE_S;
                return if holds { Fit::Covers } else { Fit::Other };
            }
            Hours::Since(from) => Some(from),
            Hours::SinceLast => last,
            _ => None,
        };
        let spans = match hours {
            Hours::Past(span) => span,
            Hours::Night => NIGHT_S,
            _ => begins.map_or(0.0, |from| base - from),
        };
        let late = begins.is_some_and(|from| head.from > from + (1.0 - SPANNED) * spans);
        if late || head.to - head.from < SPANNED * spans {
            return Fit::Other;
        }
        // its four ranks are then of other tasks
        if spans > 0.0 && hours != Hours::Night && head.to - head.from > spans / SPANNED + NEAR_S {
            return Fit::Unsure("a page of many more hours than asked for");
        }
        let near = head.to >= base - NEAR_S;
        let after = self.made_after(asked, shown);
        if near && after == Some(true) {
            return Fit::Covers;
        }
        let recent = !matches!(hours, Hours::Night | Hours::Unsaid);
        if !near && (recent || after == Some(false)) {
            return Fit::Other;
        }
        Fit::Unsure(match after {
            Some(true) => "a new page that ends long before the ask",
            Some(false) => "made before the ask",
            None => "written again since, so not known to be made after the ask",
        })
    }
}

// How a page fits the tasks asked for.
#[derive(Debug, PartialEq)]
pub(super) enum Fit {
    Covers,
    Other,
    Unsure(&'static str),
}

// The hours an ask states, in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Hours {
    Between(f64, f64),
    Since(f64),
    // since the report shown before
    SinceLast,
    Past(f64),
    Night,
    // up to the ask, from a time that no program can tell: `what we have recently done`, `since those landed`
    Recent,
    #[default]
    Unsaid,
}

// The numbers as the GM says them, from two on.
const SAID: [&str; 11] = [
    "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
];

// The hours that the sentence `asks` states.
pub(super) fn hours(asks: &str) -> Hours {
    static TIME: LazyLock<Regex> =
        LazyLock::new(|| built(r"\b\d{4}-\d\d-\d\dT\d\d:\d\d(?::\d\d)?Z"));
    static UNTIL: LazyLock<Regex> = LazyLock::new(|| built(r"(?i)\b(?:until|up to|before)\b"));
    static LAST: LazyLock<Regex> = LazyLock::new(|| {
        built(
            r"(?i)\bsince (?:the|our|your|that|my) (?:last|previous|latest) (?:TTT|report|breakdown)",
        )
    });
    static PAST: LazyLock<Regex> = LazyLock::new(|| {
        built(&format!(
            r"(?i)\b(?:past|last) ~?(?:about |around )?(?:(\d+(?:\.\d+)?|{}|couple(?: of)?)[ -])?(minute|hour|day)s?\b",
            SAID.join("|")
        ))
    });
    static NIGHT: LazyLock<Regex> = LazyLock::new(|| built(r"(?i)\bovernight\b|\blast night\b"));
    static RECENT: LazyLock<Regex> = LazyLock::new(|| {
        built(
            r"(?i)\brecent|\bso far\b|\btoday\b|\bthis (?:morning|afternoon|evening)\b|\bjust (?:now|did|done|finished|landed|worked)\b|\b(?:past|last) (?:few |[\w-]+ )?(?:minutes|hours|days)\b|\bsince (?:the|those|these|that|this|then|our|your|my|yesterday|last|we (?:landed|started|began|last)|S?\d)|\bafter (?:the|those|these|that) .{0,60}?\b(?:landed|went in|finished)\b",
        )
    });
    let times = TIME.find_iter(asks).map_while(Result::ok);
    let times: Vec<f64> = times
        .filter_map(|t| karo_os::iso::parse(t.as_str()))
        .collect();
    match times[..] {
        [from, to, ..] => return Hours::Between(from, to),
        [from] if found(&UNTIL, asks).is_none() => return Hours::Since(from),
        _ => {}
    }
    if found(&LAST, asks).is_some() {
        return Hours::SinceLast;
    }
    if let Some(c) = PAST.captures(asks).ok().flatten() {
        let unit = match c[2].to_lowercase().as_str() {
            "minute" => 60.0,
            "hour" => 3600.0,
            _ => 86_400.0,
        };
        let many = c.get(1).map_or(1.0, |m| {
            let m = m.as_str().to_lowercase();
            let said = (2_u8..).zip(SAID).find(|(_, w)| *w == m);
            // `couple` is what is left
            m.parse()
                .unwrap_or_else(|_| said.map_or(2.0, |(n, _)| f64::from(n)))
        });
        return Hours::Past(many * unit);
    }
    if found(&NIGHT, asks).is_some() {
        Hours::Night
    } else if found(&RECENT, asks).is_some() {
        Hours::Recent
    } else {
        Hours::Unsaid
    }
}

#[cfg(test)]
mod tests;
