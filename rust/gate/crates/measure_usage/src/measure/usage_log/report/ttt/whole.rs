// WHAT A LINE OF THE REPORT CUTS, KEPT BESIDE IT (S3116; the GM, 2026-12-30: "if I move my mouse over the command, I can see the full
// command"): what is shown and what it stands for whole, set apart by three marks. The page shows the whole under the mouse, the text form
// writes it out, and the terminal's lists drop it. The marks are private-use characters, which what is kept is cleared of.
// PROCESS: TASK_USAGE_LOGGED.ttt_shows_where_time_goes

const OPENS: char = '\u{E000}';
const THEN: char = '\u{E001}';
const ENDS: char = '\u{E002}';
// A line's end inside the whole, since the report is read a line at a time.
const BREAK: char = '\u{E003}';
// What a bullet took to the last digit, between the two at its end: the text form adds short steps up before it rounds them, and the page shows none.
const TOOK: char = '\u{E004}';
const TAKEN: char = '\u{E005}';
// A task's name in its heading, between the two: the text form finds a task by it, whatever words `report.jinja` puts around it.
const NAME: char = '\u{E006}';
const NAMED: char = '\u{E007}';

// A piece of a line: as it stands, or what is shown and what it stands for.
#[derive(Debug, PartialEq, Eq)]
pub enum Piece<'a> {
    Said(&'a str),
    Cut(&'a str, String),
}

// `shown`, standing for `all`.
pub fn kept(shown: &str, all: &str) -> String {
    let clean = all.replace([OPENS, THEN, ENDS, BREAK, TOOK, TAKEN, NAME, NAMED], "");
    let all = clean.trim_end().replace('\n', &BREAK.to_string());
    format!("{OPENS}{shown}{THEN}{all}{ENDS}")
}

// The end of a bullet that took `secs`.
pub fn took(secs: f64) -> String {
    format!("{TOOK}{secs}{TAKEN}")
}

// The bullet `line` without what [`took`] put at its end, and the seconds of it.
pub fn taken(line: &str) -> (&str, Option<f64>) {
    let end = line.strip_suffix(TAKEN).and_then(|l| l.rsplit_once(TOOK));
    end.map_or((line, None), |(line, secs)| (line, secs.parse().ok()))
}

// The task's name `name`, marked as one.
pub fn named(name: &str) -> String {
    format!("{NAME}{name}{NAMED}")
}

// The task's name that `line` marks.
pub fn name_in(line: &str) -> Option<&str> {
    Some(line.split_once(NAME)?.1.split_once(NAMED)?.0)
}

// `text` with no bullet's seconds kept, and no name marked.
pub fn untimed(text: &str) -> String {
    let text = text.replace([NAME, NAMED], "");
    let each = text.split(TOOK);
    each.map(|part| part.split_once(TAKEN).map_or(part, |(_, rest)| rest))
        .collect()
}

// The first `n` letters of `line`, the whole kept beside them where it is longer.
pub fn first(line: &str, n: usize) -> String {
    let shown = super::calls::short(line, n);
    if shown.ends_with("...") && line.chars().count() > n {
        return kept(&shown, line.trim());
    }
    shown
}

// The pieces of the line `text`.
pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    for (n, part) in text.split(OPENS).enumerate() {
        let cut = part.split_once(THEN).filter(|_| n > 0);
        let cut = cut.and_then(|(shown, rest)| Some((shown, rest.split_once(ENDS)?)));
        let rest = match cut {
            Some((shown, (all, rest))) => {
                out.push(Piece::Cut(shown, all.replace(BREAK, "\n")));
                rest
            }
            None => part,
        };
        if !rest.is_empty() {
            out.push(Piece::Said(rest));
        }
    }
    out
}

// The line `text` in at most `n` letters as the page shows it: cut at a word where it is longer, the whole of it kept beside, with the
// commands that it held after the cut. What opens it, a time and its colon, stays uncut, and so do the counts in brackets after a bold title.
// PROCESS: TASK_USAGE_LOGGED.ttt_line_clear_alone
pub fn fitted(text: &str, n: usize) -> String {
    let letters = |t: &str| shown(t).chars().filter(|c| !"*`".contains(*c)).count();
    if letters(text) <= n {
        return text.to_owned();
    }
    let all = shown(text).replace("**", "").replace('`', "");
    let (body, end) = match text.rsplit_once("** (") {
        Some((body, _)) if text.starts_with("**") => text.split_at(body.len()),
        _ => (text, ""),
    };
    let head = body
        .find(": ")
        .filter(|at| *at < 24 && !body[..*at].contains(OPENS));
    let head = head.map_or(0, |at| at + 2);
    let (head, body) = body.split_at(head);
    let mut left = n.saturating_sub(letters(head) + letters(end) + 3);
    let mut out = head.to_owned();
    let of: Vec<(&str, Option<String>)> = pieces(body)
        .into_iter()
        .map(|p| match p {
            Piece::Said(said) => (said, None),
            Piece::Cut(said, whole) => (said, Some(whole)),
        })
        .collect();
    for (at, (said, whole)) in of.iter().enumerate() {
        let long = letters(said);
        if long <= left {
            left -= long;
            out += &whole
                .as_ref()
                .map_or_else(|| (*said).to_owned(), |w| kept(said, w));
            continue;
        }
        let mut cut: String = said.chars().take(left).collect();
        if let Some((words, _)) = cut.rsplit_once(' ') {
            cut = words.to_owned();
        }
        if cut.matches('`').count() % 2 == 1 {
            cut.push('`');
        }
        let cut = cut.trim_end_matches([',', ';', ':']);
        // what a last command stands for says it all; else the line, and each command it still held
        let commands: Vec<&str> = of[at..].iter().filter_map(|p| p.1.as_deref()).collect();
        let mut whole = commands.join("\n\n");
        if at + 1 < of.len() || commands.is_empty() {
            whole = format!("{all}\n\n{whole}");
        }
        out += &kept(&format!("{cut}..."), &whole);
        break;
    }
    out + end
}

// `text` as it is shown, with nothing kept beside it.
pub fn shown(text: &str) -> String {
    let text = untimed(text);
    let each = pieces(&text).into_iter().map(|p| match p {
        Piece::Said(said) | Piece::Cut(said, _) => said.to_owned(),
    });
    each.collect()
}

// `text` with `from` turned to `to` wherever it stands outside what is kept.
pub fn turned(text: &str, from: &str, to: &str) -> String {
    let each = text.split_inclusive(ENDS).map(|part| {
        let (said, kept) = part.split_at(part.find(OPENS).unwrap_or(part.len()));
        said.replace(from, to) + kept
    });
    each.collect()
}
