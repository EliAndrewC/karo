// THE WHOLE REPORT AS A PAGE the GM can open (S3043): what [`super::tell`] writes, turned to HTML, in a folder of the repository's common
// directory beside the task queue's page. A file a stretch, so one reader's never replaces another's; those over [`KEPT_S`] old go.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way

use std::path::{Path, PathBuf};
use std::time::Duration;

const DIR: &str = "karo-ttt-pages";
// PROCESS: GUESS (a report is read the day it is asked for; it can be made again from the logs)
const KEPT_S: u64 = 7 * 86_400;

const HEAD: &str = "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>The tasks' time, turns and tokens</title>\n<style>\n\
    :root { color-scheme: light dark; }\n\
    body { max-width: 1100px; margin: 0 auto; padding: 16px 20px 60px; font: 15px/1.5 system-ui, sans-serif; }\n\
    table { border-collapse: collapse; }\n\
    td, th { border: 1px solid #8886; padding: 3px 10px; text-align: left; }\n\
    code { overflow-wrap: anywhere; }\n\
    </style>\n</head>\n<body>\n";

// A line's text: its code and its bold.
fn inline(text: &str) -> String {
    let safe = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let mut out = String::new();
    for (n, piece) in safe.split('`').enumerate() {
        if n % 2 == 1 {
            out.push_str(&format!("<code>{piece}</code>"));
            continue;
        }
        for (n, piece) in piece.split("**").enumerate() {
            let tag = ["", "<b>", "</b>"][if n == 0 { 0 } else { 2 - n % 2 }];
            out.push_str(tag);
            out.push_str(piece);
        }
    }
    out
}

// The report `text` as a page.
pub fn html(text: &str) -> String {
    let mut out = HEAD.to_owned();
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
            let cells = row.split(" | ").map(inline);
            let cells = cells.map(|c| format!("<{cell}>{c}</{cell}>"));
            format!("{open}<tr>{}</tr>\n", cells.collect::<String>())
        } else if now > 0 {
            format!("<li>{}</li>\n", inline(item))
        } else if let Some(title) = line.strip_prefix("## ") {
            format!("<h2>{}</h2>\n", inline(title))
        } else if let Some(title) = line.strip_prefix("# ") {
            format!("<h1>{}</h1>\n", inline(title))
        } else if let Some(title) = line.strip_prefix("> ") {
            format!("<blockquote>{}</blockquote>\n", inline(title))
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

// The page `at` as the GM opens it.
pub fn link(at: &Path) -> String {
    let at = at.display().to_string();
    let host = at
        .strip_prefix(HOST.0)
        .map(|rest| format!("{}{rest}", HOST.1));
    format!("file://{}", host.unwrap_or(at))
}

// Writes the report `text` of the stretch `from` to `to` as a page under `common`, and says where it is.
pub fn write(common: &Path, (from, to): (&str, &str), text: &str) -> Result<PathBuf, String> {
    let dir = common.join(DIR);
    let at = dir.join(format!("{from}-to-{to}.html").replace(':', ""));
    let failed = |e: std::io::Error| format!("{}: {e}", at.display());
    std::fs::create_dir_all(&dir).map_err(failed)?;
    std::fs::write(&at, html(text)).map_err(failed)?;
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
