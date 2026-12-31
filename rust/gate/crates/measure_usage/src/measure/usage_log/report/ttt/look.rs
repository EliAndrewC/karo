// WHAT THE PAGE DRESSES (S3116): the times, the code and the links in a line. Its colors and faces are `.settings/ttt/page.jinja`'s ([`super::words`]).
// Of 2026-12-30: "different colors for times: under 1s, 1-10s, 10-60s, 60-600s, 600-3600s, >3600s", "the way backticks format things in
// markdown", and a task's number as a link to its file on GitHub. None of it is in the text form.
//
// A time is known by its form, as it is shown: 59.96 s reads `1 min 0 s` and is of the band that a reader sees. A task's own title keeps its
// words uncolored, links and code apart.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::collections::HashMap;
use std::path::Path;

use super::names::Helps;

// The bounds of the six bands, in seconds, the GM's own (2026-12-30): a time on one goes to the longer band.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way
const BANDS: [f64; 5] = [1.0, 10.0, 60.0, 600.0, 3600.0];

// The letters that fit on one line of the page, in a list `deep` levels down, `bold` where the line is, by the widths of `page.jinja`: a line of
// 1060 pixels, each level 40 less.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
pub fn line(deep: usize, bold: bool) -> usize {
    1060_usize.saturating_sub(40 * deep) * 10 / LETTER[usize::from(bold)]
}
// Tenths of a pixel that a letter takes, plain and bold.
// PROCESS: GUESS (measured in the browser on 2026-12-30: 8.1 and 8.7 at most, over the 2,656 bullets of two pages, in DejaVu Sans, a wide font)
const LETTER: [usize; 2] = [82, 88];

// What the page's links and code are known by.
#[derive(Debug, Default)]
pub struct Look {
    // Where the project's files are read on the web, its end a `/`; empty where the project names no such place.
    pub address: String,
    // Each task's file, by its number.
    pub files: HashMap<String, String>,
    // The `make` targets there are.
    pub targets: Helps,
    // The template of the page; empty the built-in one.
    pub page: String,
}

impl Look {
    // The look of a report on the project at `root`.
    pub fn of(root: &Path, targets: Helps) -> Self {
        let names = karo_project::Names::at(root);
        let address = names
            .name("addresses.develop")
            .unwrap_or_default()
            .to_owned();
        let mut files = HashMap::new();
        if !address.is_empty() {
            let asked = [
                "ls-tree",
                "-r",
                "--name-only",
                karo_project::text("{branches.develop}"),
                "specs",
            ];
            let found = karo_gate_core::record::repo::git(root, &asked);
            for path in found.lines() {
                let name = path.rsplit('/').next().and_then(|n| n.strip_suffix(".md"));
                if let Some(id) = name.filter(|n| n.starts_with(['S', 'F'])) {
                    files
                        .entry(id.to_owned())
                        .or_insert_with(|| path.to_owned());
                }
            }
        }
        Self {
            address,
            files,
            targets,
            page: String::new(),
        }
    }
}

pub fn escaped(text: &str) -> String {
    let safe = text.replace('&', "&amp;").replace('<', "&lt;");
    safe.replace('>', "&gt;")
}

// A stretch of a text, from one byte to another, and what stands around it.
type Dress = (usize, usize, String, &'static str);

// The words of `text`, each by its first byte, with no sign of the sentence at its ends.
fn words(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let at = word.as_ptr() as usize - text.as_ptr() as usize;
        let signs = ['(', ')', ',', ';', ':', '"', '\'', '.', '?', '!'];
        let bare = word.trim_start_matches(['(', '"', '\'']);
        let first = at + word.len() - bare.len();
        out.push((first, bare.trim_end_matches(signs)));
    }
    out
}

const KINDS: [&str; 16] = [
    ".rs", ".md", ".json", ".jsonl", ".toml", ".sh", ".py", ".pl", ".mk", ".html", ".txt", ".lock",
    ".yml", ".tsv", ".log", ".jinja",
];

// The names of files and of `make` targets in `text`, as code.
fn code(text: &str, targets: &Helps) -> Vec<Dress> {
    let words = words(text);
    let dress = |from: usize, to: usize| (from, to, "<code>".to_owned(), "</code>");
    let mut out = Vec::new();
    for (n, (at, word)) in words.iter().enumerate() {
        let kind = KINDS
            .iter()
            .any(|k| word.len() > k.len() && word.ends_with(k));
        let path = word.matches('/').count() > 1 && !word.contains("://");
        if kind && !word.contains("://") || path {
            out.push(dress(*at, at + word.len()));
        }
        let next = words
            .get(n + 1)
            .filter(|(_, t)| *word == "make" && targets.contains_key(*t));
        if let Some((to, target)) = next {
            out.push(dress(*at, to + target.len()));
        }
    }
    out
}

// The number that `text` opens with, and its bytes.
fn number(text: &str) -> Option<(f64, usize)> {
    let end = text.find(|c: char| !c.is_ascii_digit() && c != '.');
    let digits = text[..end.unwrap_or(text.len())].trim_end_matches('.');
    Some((digits.parse().ok()?, digits.len()))
}

// The time that `text` opens with, in seconds, and its bytes: `2 min 5 s`, `1 h 3 min`, `4.0 s`.
pub fn time(text: &str) -> Option<(f64, usize)> {
    let (mut secs, mut end) = (0.0, 0);
    for (unit, of) in [(" h", 3600.0), (" min", 60.0), (" s", 1.0)] {
        let from = end + usize::from(end > 0 && text[end..].starts_with(' '));
        let Some((n, long)) = number(&text[from..]) else {
            break;
        };
        let rest = text[from + long..].strip_prefix(unit);
        if rest.is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '-')) {
            secs += n * of;
            end = from + long + unit.len();
        }
    }
    (end > 0).then_some((secs, end))
}

// Whether a word may open at the byte `at` of `text`.
fn opens(text: &str, at: usize) -> bool {
    let before = text[..at].chars().next_back();
    !before.is_some_and(|c| c.is_alphanumeric() || "_-./".contains(c))
}

fn times(text: &str) -> Vec<Dress> {
    const UNDER: &str = "under ";
    let (mut out, mut past) = (Vec::new(), 0);
    for (at, _) in text.match_indices(|c: char| c.is_ascii_digit()) {
        let Some((secs, long)) = time(&text[at..]).filter(|_| at >= past && opens(text, at)) else {
            continue;
        };
        past = at + long;
        let under = text[..at].ends_with(UNDER);
        let (from, secs) = if under {
            (at - UNDER.len(), 0.0)
        } else {
            (at, secs)
        };
        let band = BANDS.iter().filter(|b| secs >= **b).count() + 1;
        out.push((from, past, format!("<span class=\"t t{band}\">"), "</span>"));
    }
    out
}

// The bytes of the digits that `text` opens with.
fn digits(text: &str) -> usize {
    text.find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len())
}

// The numbers of tasks in `text`, each with its place: `S2457`, `F532.T48`, `532 T48`, and the later ones of `F532.T48,T49`.
fn tasks(text: &str) -> Vec<(usize, usize, String)> {
    // a name that goes on, `S2457.md` or `S2457-e94`, is no task's number
    let ends = |at: usize| {
        let mut next = text[at..].chars();
        let sign = next.next();
        let on = next.next().is_some_and(char::is_alphanumeric);
        !sign.is_some_and(|c| c.is_alphanumeric() || c == '_' || ".-/".contains(c) && on)
    };
    let task = |at: usize| {
        let long = digits(text[at..].strip_prefix('T')?);
        (long > 0 && ends(at + 1 + long)).then(|| (at + 1 + long, &text[at..=at + long]))
    };
    let (mut out, mut past) = (Vec::new(), 0);
    for (at, c) in text.char_indices() {
        if at < past || !(c == 'S' || c == 'F' || c.is_ascii_digit()) || !opens(text, at) {
            continue;
        }
        let from = at + usize::from(!c.is_ascii_digit());
        let to = from + digits(&text[from..]);
        if c == 'S' {
            if to > from && ends(to) {
                out.push((at, to, text[at..to].to_owned()));
            }
            continue;
        }
        let feature = text[from..to].trim_start_matches('0');
        let gap = if c == 'F' { "." } else { " " };
        let long = to - from == 3 || c == 'F' && to > from;
        let mut next = text[to..]
            .strip_prefix(gap)
            .filter(|_| long)
            .and_then(|_| task(to + 1));
        let mut start = at;
        while let Some((end, id)) = next {
            out.push((start, end, format!("F{feature}.{id}")));
            past = end;
            let sign = [",", ", "]
                .into_iter()
                .filter(|s| text[end..].starts_with(s));
            let more = sign
                .map(|s| end + s.len())
                .find_map(|at| Some((at, task(at)?)));
            start = more.map_or(end, |m| m.0);
            next = more.map(|m| m.1);
        }
    }
    out
}

fn links(text: &str, look: &Look) -> Vec<Dress> {
    let each = tasks(text).into_iter().filter_map(|(from, to, id)| {
        let href = escaped(&format!("{}{}", look.address, look.files.get(&id)?));
        Some((
            from,
            to,
            format!("<a href=\"{}\">", href.replace('"', "&quot;")),
            "</a>",
        ))
    });
    each.collect()
}

// `text` escaped, with each of `dress` around its stretch; of two that overlap the first in the list stands.
fn dressed(text: &str, dress: Vec<Dress>) -> String {
    let mut on: Vec<Dress> = Vec::new();
    for one in dress {
        if !on.iter().any(|o| o.0 < one.1 && one.0 < o.1) {
            on.push(one);
        }
    }
    on.sort_by_key(|d| d.0);
    let (mut out, mut at) = (String::new(), 0);
    for (from, to, open, close) in on {
        out += &escaped(&text[at..from]);
        out += &format!("{open}{}{close}", escaped(&text[from..to]));
        at = to;
    }
    out + &escaped(&text[at..])
}

// The words `text`, `timed` where a time in them is one of the report's own.
pub fn prose(text: &str, look: &Look, timed: bool) -> String {
    let mut dress = code(text, &look.targets);
    dress.extend(links(text, look));
    if timed {
        dress.extend(times(text));
    }
    dressed(text, dress)
}

// The code `text`.
pub fn coded(text: &str, look: &Look) -> String {
    format!("<code>{}</code>", dressed(text, links(text, look)))
}

// `shown`, already dressed, with `all` in a box under the mouse.
pub fn cut(shown: &str, all: &str) -> String {
    let all = escaped(all);
    format!("<span class=\"cut\" tabindex=\"0\">{shown}<span class=\"all\">{all}</span></span>")
}
