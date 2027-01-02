// A report of the tasks' time as it was told: the tasks of a message or of a page of `make ttt`, and what is wrong with how each is told.
//
// A task is a heading that names it, by its number or its rank, with a bullet a step under it. A bullet is a step where it opens with a time.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved

use std::sync::LazyLock;

use fancy_regex::{Captures, Regex};

// Of a bullet that covers several steps of the record, the share that one purpose must have for it to hold one step all the same: a run of
// edits with a command between them is `writing the change`.
// PROCESS: GUESS
const ONE_PURPOSE: f64 = 0.75;

// How much of a task's time the steps of its page must come to, its times being rounded.
// PROCESS: GUESS
const SUMMED: f64 = 0.95;

// What `make ttt` writes between what a task took and its steps.
const HAPPENED: &str = "What happened, in order";

pub(super) fn built(form: &str) -> Regex {
    karo_text::regex::build(form).expect("a pattern of ours compiles")
}

pub(super) fn found<'t>(re: &Regex, text: &'t str) -> Option<&'t str> {
    re.find(text).ok().flatten().map(|m| m.as_str())
}

// One step told: how deep it stands, its own time, how many times more its words hold, whether one of them stands in no brackets, and its words.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Bullet {
    deep: usize,
    secs: f64,
    more: usize,
    loose: bool,
    words: String,
}

#[derive(Debug, Default)]
pub(super) struct Task {
    pub names: Vec<String>,
    secs: Option<f64>,
    // the turns that a page says its steps tell
    turns: Option<u64>,
    pub steps: Vec<Bullet>,
}

// The times in `text`, each with where it opens: `28m 55s`, `2 h 45 min`, `17.6 s`, `5 minutes, 13 seconds`.
fn times(text: &str) -> Vec<(usize, f64)> {
    static PART: LazyLock<Regex> = LazyLock::new(|| {
        built(r"(?<![\w.:/-])(\d+(?:\.\d+)?) ?(h|hours?|m|min|minutes?|s|seconds?)(?![\w/])")
    });
    let mut out: Vec<(usize, f64)> = Vec::new();
    // where the last part ended, and what its unit was worth
    let mut last = (0, 0.0);
    for c in PART.captures_iter(text).map_while(Result::ok) {
        let part = |n: usize| c.get(n).map_or("", |m| m.as_str());
        let unit = match part(2).as_bytes()[0] {
            b'h' => 3600.0,
            b'm' => 60.0,
            _ => 1.0,
        };
        let secs = part(1).parse().unwrap_or(0.0) * unit;
        let (from, to) = c.get(0).map_or((0, 0), |m| (m.start(), m.end()));
        let goes_on = unit < last.1 && matches!(&text[last.0..from], " " | ", ");
        match out.last_mut().filter(|_| goes_on) {
            Some(whole) => whole.1 += secs,
            None => out.push((from, secs)),
        }
        last = (to, unit);
    }
    out
}

// The tasks that `text` names: their numbers, one form each, and the ranks of the report.
pub(super) fn names(text: &str) -> Vec<String> {
    static ID: LazyLock<Regex> =
        LazyLock::new(|| built(r"\bS\d{1,5}\b|\bF?(\d{3})[. ](T\d{1,3})\b"));
    static RANK: LazyLock<Regex> = LazyLock::new(|| {
        built(
            r"(?i)\b(10th)\b|\b(median|middle)\b|\b(90th)\b|\b(largest|slowest|biggest|greatest)\b",
        )
    });
    let id = |c: Captures| match (c.get(1), c.get(2)) {
        (Some(f), Some(t)) => format!("F{}.{}", f.as_str(), t.as_str()),
        _ => c[0].to_owned(),
    };
    let rank = |c: Captures| (1..5).find(|n| c.get(*n).is_some());
    let ranks = RANK
        .captures_iter(text)
        .map_while(Result::ok)
        .filter_map(rank);
    let mut out: Vec<String> = ID
        .captures_iter(text)
        .map_while(Result::ok)
        .map(id)
        .collect();
    out.extend(ranks.map(|n| RANKS[n - 1].to_owned()));
    out.sort();
    out.dedup();
    out
}

pub(super) const RANKS: [&str; 4] = ["10th percentile", "median", "90th percentile", "slowest"];

// The step that the bullet `text` tells; none where it opens with no time.
fn step(deep: usize, text: &str) -> Option<Bullet> {
    let bare = text.replace("**", "");
    let bare = ["under ", "about "]
        .iter()
        .find_map(|w| bare.strip_prefix(w))
        .unwrap_or(&bare);
    let all = times(bare);
    let (_, secs) = *all.first().filter(|(from, _)| *from == 0)?;
    let words = bare.split_once(": ").map_or("", |(_, words)| words);
    let open = |to: usize| bare[..to].matches('(').count() > bare[..to].matches(')').count();
    let loose = all[1..].iter().any(|(from, _)| !open(*from));
    Some(Bullet {
        deep,
        secs,
        more: all.len() - 1,
        loose,
        words: words.to_owned(),
    })
}

fn item(line: &str) -> Option<(usize, &str)> {
    let bare = line.trim_start();
    let text = ["- ", "* "].iter().find_map(|m| bare.strip_prefix(m))?;
    Some(((line.len() - bare.len()) / 2, text))
}

// The tasks that the message `text` tells step by step.
pub(super) fn message(text: &str) -> Vec<Task> {
    let mut out: Vec<Task> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        if let Some((deep, text)) = item(line) {
            if let Some(task) = out.last_mut().filter(|_| open) {
                task.steps.extend(step(deep, text));
            }
        } else if let Some(task) = out.last_mut().filter(|_| line.starts_with(HAPPENED)) {
            task.steps.clear();
        } else if line.starts_with('#') || line.starts_with("**") || line.starts_with("---") {
            let (names, times) = (names(line), times(line));
            if !names.is_empty() {
                out.push(Task {
                    names,
                    secs: times.first().map(|t| t.1),
                    ..Task::default()
                });
                open = true;
            } else if times.is_empty() {
                open = false;
            }
        }
    }
    out.retain(|t| !t.steps.is_empty());
    out
}

// The tasks that the page `html` of `make ttt` tells, by its headings and lists alone: its colors and links may change.
pub(super) fn page(html: &str) -> Vec<Task> {
    static TAG: LazyLock<Regex> = LazyLock::new(|| built("<[^>]*>"));
    static TOLD: LazyLock<Regex> = LazyLock::new(|| {
        built(r"^\d+ turns? of the model: (\d+) of the task's|^(\d+) turns? of the model$")
    });
    // a line too long is cut, with its whole text, its time too, in a box beside it
    static CUT: LazyLock<Regex> = LazyLock::new(|| {
        built(r#"<span class="cut"[^>]*>.*?<span class="all">(.*?)</span></span>"#)
    });
    // that whole text stands on several lines where the words it was made of did
    static BROKEN: LazyLock<Regex> =
        LazyLock::new(|| built(r#"(?s)<span class="all">.*?</span></span>"#));
    // a command's own words may hold a time that is no step's
    static CODE: LazyLock<Regex> = LazyLock::new(|| built("<code>.*?</code>"));
    let mut out: Vec<Task> = Vec::new();
    let mut deep = 0_usize;
    let html = BROKEN.replace_all(html, |c: &Captures| c[0].replace('\n', " "));
    for line in html.lines() {
        let bare = CUT.replace_all(line, "$1");
        let bare = CODE.replace_all(&bare, "a command");
        let bare = TAG.replace_all(&bare, "");
        let bare = bare.replace("&lt;", "<").replace("&gt;", ">");
        let bare = bare.replace("&quot;", "\"").replace("&amp;", "&");
        let twice = bare
            .split_once(": ")
            .filter(|(own, rest)| rest.starts_with(own));
        let bare = twice.map_or(bare.as_str(), |(_, rest)| rest);
        if line.starts_with("<h2") {
            out.push(Task {
                names: names(bare),
                secs: times(bare).first().map(|t| t.1),
                ..Task::default()
            });
        }
        let Some(task) = out.last_mut() else {
            continue;
        };
        if line.starts_with("<ul") {
            deep += 1;
        } else if line.starts_with("</ul") {
            deep = deep.saturating_sub(1);
        } else if line.starts_with("<p") && bare.starts_with(HAPPENED) {
            // not where a command shown on the page holds these words
            // what came before it is what the task took, not its steps
            task.steps.clear();
        } else if line.starts_with("<li") {
            let told = TOLD.captures(bare).ok().flatten();
            let told = told.and_then(|c| c.get(1).or(c.get(2)));
            let told = told.and_then(|n| n.as_str().parse().ok());
            task.turns = task.turns.or(told);
            // the lists after the steps, of what could have gone together, are not bold
            let top = deep < 2;
            if !top || line.contains("<b>") {
                task.steps.extend(step(deep.saturating_sub(1), bare));
            }
        }
    }
    out
}

fn sum(of: &[&Bullet]) -> f64 {
    of.iter().map(|b| b.secs).sum()
}

// Whether a list's rounded time and a page's are one.
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0
}

impl Task {
    // Each step that stands at the top, with those told under it.
    fn tops(&self) -> Vec<(&Bullet, &[Bullet])> {
        let at: Vec<usize> = (0..self.steps.len())
            .filter(|i| self.steps[*i].deep == 0)
            .collect();
        let ends = at.iter().skip(1).copied().chain([self.steps.len()]);
        at.iter()
            .zip(ends)
            .map(|(from, to)| (&self.steps[*from], &self.steps[from + 1..to]))
            .collect()
    }

    // The steps at the top alone.
    fn steps(&self) -> Vec<&Bullet> {
        self.steps.iter().filter(|b| b.deep == 0).collect()
    }

    // How many of the bullets at the top hold several steps, told by the times that their words hold: on a page by any. In a list one time in
    // brackets may be a part of the step, as the form that the GM means has it (`check 2 (51s compiling, 14 tests)`): the record tells.
    fn joined(&self, on_page: bool) -> usize {
        let packed = |b: &Bullet| b.more > usize::from(!on_page) || b.loose;
        self.tops().iter().filter(|(top, _)| packed(top)).count()
    }

    // How many hold several steps of the `record`, with nothing under them that tells them apart. Asked only where both come to one time, or a
    // bullet's place in the record is not known.
    fn covering(&self, record: &[&Bullet]) -> usize {
        let tops = self.tops();
        let own = self.steps();
        if (sum(&own) - sum(record)).abs() > 0.1 * sum(record) {
            return 0;
        }
        let mut from = 0.0;
        let mut packed = 0;
        for (top, under) in tops {
            let to = from + top.secs;
            let mut at = 0.0;
            let mut within: Vec<&Bullet> = Vec::new();
            for step in record {
                let middle = at + step.secs / 2.0;
                at += step.secs;
                if from <= middle && middle < to {
                    within.push(step);
                }
            }
            from = to;
            let most = within.iter().map(|b| {
                let alike = within.iter().filter(|o| o.words == b.words);
                sum(&alike.copied().collect::<Vec<_>>())
            });
            let most = most.fold(0.0, f64::max);
            let one = within.iter().any(|b| near(b.secs, top.secs));
            if within.len() > 1 && under.is_empty() && !one && most < ONE_PURPOSE * sum(&within) {
                packed += 1;
            }
        }
        packed
    }

    // What the steps were for, one by one: what one turn did stands in one bullet, `a, then b`. Two alike in a row are one, since a list and a page
    // of one run part them otherwise.
    fn purposes(&self) -> Vec<String> {
        static SAID_OF_IT: LazyLock<Regex> = LazyLock::new(|| built(r" ?\([^)]*\)|;.*$"));
        let steps = self.steps();
        let each = steps.iter().flat_map(|b| b.words.split(", then "));
        // a page says of a wait what it waited for: `waiting for a run started earlier to end: timing the tests`
        let own = |w: &str| w.rsplit(": ").next().unwrap_or(w).trim().to_owned();
        let each = each.map(|w| own(&SAID_OF_IT.replace_all(w, "")));
        let mut out: Vec<String> = each.collect();
        out.dedup();
        out
    }

    // How many of the steps on the page `record` this list tells, in their order and by the page's own words, and how many there are.
    fn holds(&self, record: &Task) -> (usize, usize) {
        let all = record.purposes();
        let mut row = vec![0; all.len() + 1];
        for own in self.purposes() {
            let mut before = 0;
            for (n, step) in all.iter().enumerate() {
                let kept = row[n + 1];
                row[n + 1] = kept.max(row[n]).max(before + usize::from(own == *step));
                before = kept;
            }
        }
        (row[all.len()], all.len())
    }

    pub(super) fn left_out(&self, record: &Task) -> usize {
        let (held, all) = self.holds(record);
        all - held
    }

    // What is wrong with this list of a message, `record` being the task on a page of `make ttt`; none where a step stands on each bullet, all
    // are there, and the times are the record's.
    pub(super) fn fault(&self, record: Option<&Task>) -> Option<String> {
        let tops = self.tops();
        let record = record.filter(|r| !r.steps.is_empty());
        let covering = record.map_or(0, |r| self.covering(&r.steps()));
        // a report by totals has no order but their size
        if tops.len() > 3 && tops.windows(2).all(|w| w[0].0.secs > w[1].0.secs) {
            return Some("totals in place of steps".to_owned());
        }
        let packed = self.joined(false).max(covering);
        if packed > 0 {
            return Some(format!(
                "packed, {packed} of {} bullets hold several steps",
                tops.len()
            ));
        }
        let record = record?;
        let (held, all) = self.holds(record);
        if held < all {
            return Some(format!(
                "steps left out, {held} of the record's {all} are told"
            ));
        }
        // each of the list's times is rounded to a second
        #[allow(
            clippy::cast_precision_loss,
            reason = "a count of a list's entries, far below 2^52"
        )]
        let rounded = 1.0 + 0.5 * tops.len() as f64;
        let over = sum(&self.steps()) - sum(&record.steps());
        (over.abs() > rounded).then(|| {
            let what = if over < 0.0 {
                "steps left out"
            } else {
                "not the report's own"
            };
            format!(
                "{what}, its steps come to {:.0} s where the record has {:.0}",
                sum(&self.steps()),
                sum(&record.steps())
            )
        })
    }

    // What is wrong with this task on a page. Its steps are held to the task's own time and turns, since the page is the record.
    pub(super) fn page_fault(&self) -> Option<String> {
        static TURNS: LazyLock<Regex> = LazyLock::new(|| built(r"\((\d+) turns?\b"));
        let tops = self.tops();
        if tops.is_empty() {
            return Some("no steps on the page".to_owned());
        }
        let packed = self.joined(true);
        if packed > 0 {
            return Some(format!(
                "packed, {packed} of {} steps of the page hold several",
                tops.len()
            ));
        }
        let own = self.steps();
        let turns = own.iter().filter_map(|b| {
            let c = TURNS.captures(&b.words).ok().flatten()?;
            c[1].parse::<u64>().ok()
        });
        let turns: u64 = turns.sum();
        let short = self.secs.is_some_and(|s| sum(&own) < SUMMED * s)
            || self.turns.is_some_and(|all| turns < all);
        short.then(|| {
            "steps left out, the page's do not come to the task's time and turns".to_owned()
        })
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod faulty_tests {
    use super::{message, page};

    // Catches a task of a page with no steps, or with steps that do not come to its time, passing for one told whole.
    // Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
    #[test]
    fn a_page_s_task_is_held_to_its_steps() {
        let bare = page("<li>x</li>\n<h2>S1: S1 took 1 min</h2>\n");
        assert_eq!(bare[0].names, ["S1"]);
        assert!(bare[0].page_fault().unwrap().contains("no steps"));
        let packed = page("<h2>1 min 10 s: S1</h2>\n<ul>\n<li><b>30.0 s: reading, then 40 s of writing</b></li>\n</ul>\n");
        assert!(packed[0].page_fault().unwrap().contains("packed"));
        let short =
            page("<h2>10 min: S1</h2>\n<ul>\n<li><b>30.0 s: reading</b> (1 turn)</li>\n</ul>\n");
        assert!(short[0].page_fault().unwrap().contains("left out"));
        let gone =
            message("**S1, 1 min**\n- 60 s: reading\nWhat happened, in order:\n- 60 s: writing\n");
        assert_eq!(gone[0].steps.len(), 1);
    }
}
