// THE WHOLE REPORT AS A PAGE the GM can open (S3043): what [`super::tell`] writes, turned to HTML, in a folder of the repository's common
// directory beside the task queue's page, with the report's own text beside it, of which [`super::text`] is read. Those over [`KEPT_S`] old go.
//
// A PAGE THAT STANDS IS NEVER WRITTEN OVER (S3231): on 2026-12-31 a builder trying its change asked for the times of a page that the GM was reading, and
// four other tasks stood in it. The same report gives the page that stands, another of the same times has a name of its own, and a builder's pages
// stand in its task's scratch.
// PROCESS: TASK_USAGE_LOGGED.ttt_told_one_way, TASK_USAGE_LOGGED.ttt_page_never_written_over

use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use karo_lane_facts::builder_brief::large_scratch;
use karo_text::builder_pool;

use super::look::{self, Look};
use super::whole::{self, Piece};

const DIR: &str = "karo-ttt-pages";
// How the file of the report's own text ends, after the page's name.
pub const SOURCE: &str = "-source.txt";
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
    let text = whole::untimed(text);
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

// Where the folder that holds the projects stands on the GM's own machine, whose browser opens the page.
const HOST: &str = "/home/eli/l7r";

// `at` as the GM's machine names it, where it stands in a listed project.
fn on_host(at: &Path) -> Option<String> {
    let tools =
        karo_text::layout::served_checkout().unwrap_or_else(|| karo_text::layout::checkout(None));
    let projects = karo_project::projects::Projects::of_tree(&tools).ok()?;
    let (project, named) = projects.find(at)?;
    let folder = project.folder.file_name()?.to_string_lossy();
    let rest = named.strip_prefix(&project.path).ok()?;
    Some(format!("{HOST}/{folder}/{}", rest.display()))
}

// The name of the page of the stretch `from` to `to`.
pub fn name((from, to): (&str, &str)) -> String {
    format!("{from}-to-{to}").replace(':', "")
}

// The page `at` as the GM opens it.
pub fn link(at: &Path) -> String {
    let host = on_host(at);
    format!(
        "file://{}",
        host.unwrap_or_else(|| at.display().to_string())
    )
}

// The folders that the pages asked for in the tree `root` stand in, where a new one goes first: of a builder's tree its task's scratch, then the
// one under `common`, whose pages were given to the GM.
// PROCESS: TASK_USAGE_LOGGED.ttt_page_never_written_over
pub fn dirs(root: &Path, common: &Path) -> Vec<PathBuf> {
    let pool = builder_pool::read(common);
    let held = pool.iter().find(|t| t.tree == root);
    let own = held.and_then(|t| Some(large_scratch(common, &t.feature, t.tasks.first()?)));
    let own = own.map(|at| PathBuf::from(at + "ttt").join(DIR));
    own.into_iter().chain([common.join(DIR)]).collect()
}

// Makes the file `at` of `text`: false where one stands there, whose text is left as it is.
fn made(at: &Path, text: &str) -> std::io::Result<bool> {
    match std::fs::File::create_new(at) {
        Ok(mut file) => file.write_all(text.as_bytes()).map(|()| true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

// Writes the report `text` as a page in `dir`, looking as `look` has it, and its own text beside it; says where the page is and its name. That is
// `name`, or `name-2` and on where another report has it already; one that stands with this very report is given as it is.
// PROCESS: TASK_USAGE_LOGGED.ttt_page_never_written_over
pub fn write(dir: &Path, name: &str, text: &str, look: &Look) -> Result<(PathBuf, String), String> {
    put(dir, name, (&html(text, look), text))
}

// [`write`] of a `page` made already, `text` the form of it that a model reads.
pub fn put(
    dir: &Path,
    name: &str,
    (page, text): (&str, &str),
) -> Result<(PathBuf, String), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", dir.display());
    std::fs::create_dir_all(dir).map_err(failed)?;
    let (mut n, mut own) = (1, name.to_owned());
    let at = loop {
        let [at, source] = [".html", SOURCE].map(|end| dir.join(format!("{own}{end}")));
        if made(&at, page).map_err(failed)? {
            std::fs::write(source, text).map_err(failed)?;
            break at;
        }
        let holds = |at: &Path, text: &str| std::fs::read(at).is_ok_and(|t| t == text.as_bytes());
        if holds(&at, page) && holds(&source, text) {
            break at;
        }
        n += 1;
        own = format!("{name}-{n}");
    };
    for old in std::fs::read_dir(dir).map_err(failed)?.flatten() {
        let changed = old.metadata().and_then(|m| m.modified()).ok();
        let age = changed.and_then(|t| t.elapsed().ok());
        // the page given now stays, however old it is
        let given = old.file_name().to_string_lossy().starts_with(&own);
        if !given && age.is_some_and(|a| a > Duration::from_secs(KEPT_S)) {
            // one that stays is tried again at the next report
            let _ = std::fs::remove_file(old.path());
        }
    }
    Ok((at, own))
}
