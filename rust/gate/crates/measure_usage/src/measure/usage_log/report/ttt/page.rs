// THE WHOLE REPORT AS A PAGE the GM can open (S3043): what [`super::tell`] writes, turned to HTML, in a folder of the repository's common
// directory beside the task queue's page, with the text form ([`super::text`]) beside it. A file a stretch, so one reader's never replaces another's; those over [`KEPT_S`] old go.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::look::{self, Look};
use super::text;
use super::whole::{self, Piece};

const DIR: &str = "karo-ttt-pages";
// PROCESS: GUESS (a report is read the day it is asked for; it can be made again from the logs)
const KEPT_S: u64 = 7 * 86_400;

const HEAD: &str = "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>The tasks' time, turns and tokens</title>\n<style>\n";

// A line's text: its code, its bold, and what it cut; `timed` where its times are the report's own.
fn inline(text: &str, look: &Look, timed: bool) -> String {
    let mut bold = false;
    let mut said = |text: &str| {
        let mut out = String::new();
        let marks = text.matches('`').count();
        for (n, piece) in text.split('`').enumerate() {
            // a mark with no fellow is a letter
            if n % 2 == 1 && n < marks {
                out += &look::coded(piece, look);
                continue;
            }
            if n % 2 == 1 {
                out.push('`');
            }
            for (n, piece) in piece.split("**").enumerate() {
                if n > 0 {
                    bold = !bold;
                    out += if bold { "<b>" } else { "</b>" };
                }
                out += &look::prose(piece, look, timed);
            }
        }
        out
    };
    let mut out = String::new();
    for piece in whole::pieces(text) {
        out += &match piece {
            Piece::Said(text) => said(text),
            Piece::Cut(shown, all) => look::cut(&said(shown), &all),
        };
    }
    out + if bold { "</b>" } else { "" }
}

// The report `text` as a page.
pub fn html(text: &str, look: &Look) -> String {
    let mut out = format!(
        "{HEAD}{}</style>\n</head>\n<body>\n{}",
        look::STYLE,
        look::key()
    );
    let inline = |text: &str| inline(text, look, true);
    // how deep the list stands open, and whether a table does
    let (mut depth, mut table) = (0_usize, false);
    for line in text.lines().filter(|l| !l.starts_with("|---")) {
        let spaces = line.len() - line.trim_start().len();
        let item = line.trim_start().strip_prefix("* ");
        let (now, item) = item.map_or((0, ""), |item| (spaces / 2 + 1, item));
        while depth < now {
            out.push_str("<ul>\n");
            depth += 1;
        }
        while depth > now {
            out.push_str("</ul>\n");
            depth -= 1;
        }
        let row = line.strip_prefix("| ").and_then(|l| l.strip_suffix(" |"));
        if table && row.is_none() {
            out.push_str("</table>\n");
        }
        let said = if let Some(row) = row {
            let cell = if table { "td" } else { "th" };
            let open = if table { "" } else { "<table>\n" };
            let cells = row.split(" | ").map(&inline);
            let cells = cells.map(|c| format!("<{cell}>{c}</{cell}>"));
            format!("{open}<tr>{}</tr>\n", cells.collect::<String>())
        } else if now > 0 {
            format!(
                "<li>{}</li>\n",
                inline(&whole::fitted(
                    item,
                    look::line(now, item.starts_with("**"))
                ))
            )
        } else if let Some(title) = line.strip_prefix("## ") {
            format!("<h2>{}</h2>\n", inline(title))
        } else if let Some(title) = line.strip_prefix("# ") {
            format!("<h1>{}</h1>\n", inline(title))
        } else if let Some(title) = line.strip_prefix("> ") {
            format!(
                "<blockquote>{}</blockquote>\n",
                self::inline(title, look, false)
            )
        } else if line.is_empty() {
            String::new()
        } else {
            format!("<p>{}</p>\n", inline(line))
        };
        table = row.is_some();
        out.push_str(&said);
    }
    out.push_str(&"</ul>\n".repeat(depth));
    out + "</body>\n</html>\n"
}

// Where the project's folder stands on the GM's own machine, whose browser opens the page, and where it stands here.
const HOST: (&str, &str) = ("/karo/", "/home/eli/l7r/karo/");

// The name of the page of the stretch `from` to `to`.
pub fn name((from, to): (&str, &str)) -> String {
    format!("{from}-to-{to}").replace(':', "")
}

// The page `at` as the GM opens it.
pub fn link(at: &Path) -> String {
    let at = at.display().to_string();
    let host = at
        .strip_prefix(HOST.0)
        .map(|rest| format!("{}{rest}", HOST.1));
    format!("file://{}", host.unwrap_or(at))
}

// The pages' folder under `common`.
pub fn dir(common: &Path) -> PathBuf {
    common.join(DIR)
}

// Writes the report `text` as the page `name` under `common`, looking as `look` has it, and beside it the two levels of its text form; says
// where the page is.
// PROCESS: TASK_USAGE_LOGGED.ttt_page_for_the_gm
pub fn write(common: &Path, name: &str, text: &str, look: &Look) -> Result<PathBuf, String> {
    let dir = dir(common);
    let at = dir.join(format!("{name}.html"));
    let failed = |e: std::io::Error| format!("{}: {e}", at.display());
    std::fs::create_dir_all(&dir).map_err(failed)?;
    std::fs::write(&at, html(text, look)).map_err(failed)?;
    let [first, steps] = text::both(text, name);
    std::fs::write(dir.join(format!("{name}.txt")), first).map_err(failed)?;
    std::fs::write(dir.join(format!("{name}{}", text::STEPS)), steps).map_err(failed)?;
    for old in std::fs::read_dir(&dir).map_err(failed)?.flatten() {
        let changed = old.metadata().and_then(|m| m.modified()).ok();
        let age = changed.and_then(|t| t.elapsed().ok());
        if age.is_some_and(|a| a > Duration::from_secs(KEPT_S)) {
            // one that stays is tried again at the next report
            let _ = std::fs::remove_file(old.path());
        }
    }
    Ok(at)
}
