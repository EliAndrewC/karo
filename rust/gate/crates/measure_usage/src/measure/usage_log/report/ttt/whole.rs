// WHAT A LINE OF THE REPORT CUTS, KEPT BESIDE IT (S3116; the GM, 2026-12-30: "if I move my mouse over the command, I can see the full
// command"): what is shown and what it stands for whole, set apart by three marks. The page shows the whole under the mouse, the text form
// writes it out, and the terminal's lists drop it. The marks are private-use characters, which what is kept is cleared of.
// PROCESS: TASK_USAGE_LOGGED.ttt_shows_where_time_goes

const OPENS: char = '\u{E000}';
const THEN: char = '\u{E001}';
const ENDS: char = '\u{E002}';
// A line's end inside the whole, since the report is read a line at a time.
const BREAK: char = '\u{E003}';

// A piece of a line: as it stands, or what is shown and what it stands for.
#[derive(Debug, PartialEq, Eq)]
pub enum Piece<'a> {
    Said(&'a str),
    Cut(&'a str, String),
}

// `shown`, standing for `all`.
pub fn kept(shown: &str, all: &str) -> String {
    let clean = all.replace([OPENS, THEN, ENDS, BREAK], "");
    let all = clean.trim_end().replace('\n', &BREAK.to_string());
    format!("{OPENS}{shown}{THEN}{all}{ENDS}")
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

// `text` as it is shown, with nothing kept beside it.
pub fn shown(text: &str) -> String {
    let each = pieces(text).into_iter().map(|p| match p {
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
