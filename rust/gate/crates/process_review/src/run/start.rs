// WHAT LOADS INTO EACH MAIN SESSION, part by part (`make start-load`, a report of the daily review): the files it opens with, and the lists and the hooks'
// text that its transcript holds at its last start. Every later turn reads all of it again. Asked with `DUE=1` it says `not due` until `days` have gone
// by since a reader last went through it, or the whole has grown by `grown` in 100 since.
//
// Not counted: the tools' own descriptions and the system prompt, which no transcript holds and no page of ours can shorten.
// PROCESS: PROCESS_REVIEWED_DAILY.start_load_read_monthly

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

use super::{changes, filed, page, rows, run_of, said, words, Place, Settings};

// The report's name in the settings.
pub const NAME: &str = "start-load";
// The seconds of a day.
// PROCESS: NONE - a unit, no setting
const DAY: f64 = 86_400.0;
// What is written within so many seconds of the list of skills belongs to the same start.
// PROCESS: NONE - the harness writes a start within some seconds
const ONE_START_S: f64 = 60.0;
// Tokens a byte of such text, by the trial of 2026-12-31 (S3238): 0.30 for skills, 0.34 for the whole start.
// PROCESS: NONE - a measured rate, which only ranks the findings
const TOKENS_A_BYTE: f64 = 0.3;

// One part: what it is, whose it is, and its words.
struct Part {
    name: String,
    whose: &'static str,
    text: String,
}

// The sections of the file `path`, and of each file it imports by a line `@<path>`, as they load: without the lines that are only a comment.
fn sections(place: &Place<'_>, path: &str, whose: &'static str, out: &mut Vec<Part>) {
    let home = std::env::var("HOME").unwrap_or_default();
    let at = path.replacen("~/", &format!("{home}/"), 1);
    let (mut imports, mut title) = (Vec::new(), "its opening".to_owned());
    let mut text = String::new();
    let mut part = |title: &str, text: &str| {
        if !text.trim().is_empty() {
            let name = format!("{path}, {title}");
            let text = text.to_owned();
            out.push(Part { name, whose, text });
        }
    };
    for l in place.file(&at).unwrap_or_default().lines() {
        if l.starts_with("<!--") && l.ends_with("-->") {
            continue;
        }
        if let Some(next) = l.strip_prefix("## ") {
            part(&title, &text);
            (title, text) = (format!("\"{next}\""), String::new());
        }
        if let Some(import) = l.strip_prefix('@').filter(|p| !p.contains(' ')) {
            let beside = Path::new(path).with_file_name(import);
            imports.push(beside.display().to_string());
        }
        text += l;
        text.push('\n');
    }
    part(&title, &text);
    for i in imports {
        sections(place, &i, whose, out);
    }
}

// The last `most` bytes of the main session's transcript, its whole lines; of several transcripts the one written last.
fn tail(common: &Path, most: u64) -> Option<String> {
    let all = karo_lane_facts::turns::transcripts(common).into_iter();
    let written = |p: &std::path::PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let newest = all.filter(|p| p.is_file()).max_by_key(written)?;
    let mut file = std::fs::File::open(newest).ok()?;
    let from = file.metadata().ok()?.len().saturating_sub(most);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

// What one line of a transcript adds at a start: each entry of a list apart, and each hook's text.
fn added(a: &Value) -> Vec<Part> {
    let named = |kind: &str, text: &str| {
        let first = text.trim_start_matches(['-', '#', ' ']);
        let name = first.split([':', '\n']).next().unwrap_or_default();
        Part {
            name: format!("{kind} `{name}`"),
            whose: "of a list",
            text: text.to_owned(),
        }
    };
    let each = |kind: &str, all: &Value| words(all).iter().map(|t| named(kind, t)).collect();
    match a["type"].as_str().unwrap_or_default() {
        "skill_listing" => {
            let all = format!("\n{}", a["content"].as_str().unwrap_or_default());
            let all = all.split("\n- ").skip(1);
            all.map(|s| named("the skill", s)).collect()
        }
        "agent_listing_delta" => each("the agent", &a["addedLines"]),
        "mcp_instructions_delta" => each("the connector", &a["addedBlocks"]),
        "deferred_tools_delta" => {
            let text = words(&a["addedLines"]).join("\n");
            vec![named("the tools named alone, from", &text)]
        }
        "hook_success" | "hook_additional_context" if a["hookEvent"] == "SessionStart" => {
            let text = a["content"].as_str().map(str::to_owned);
            let text = text.unwrap_or_else(|| words(&a["content"]).join("\n"));
            vec![named("a hook's text at the start,", &text)]
        }
        _ => Vec::new(),
    }
}

// The parts that the last start in `tail` added, and how many requests the session made over how long a time, the lines of `tail`.
fn started(tail: &str) -> Option<(Vec<Part>, usize, f64)> {
    let (mut all, mut asked) = (Vec::new(), BTreeSet::new());
    let (mut start, mut first) = (None, None);
    for l in tail.lines() {
        let listed = l.contains("\"attachment\"");
        if !listed && !l.contains("\"assistant\"") {
            continue;
        }
        let Ok(row) = serde_json::from_str::<Value>(l) else {
            continue;
        };
        let Some(at) = row["timestamp"].as_str().and_then(karo_os::iso::parse) else {
            continue;
        };
        first = first.or(Some(at));
        if row["type"] == "assistant" {
            asked.insert(row["message"]["id"].to_string());
        }
        let a = &row["attachment"];
        if a["type"] == "skill_listing" && a["isInitial"] == true {
            start = Some(at);
        }
        all.extend(added(a).into_iter().map(|p| (at, p)));
    }
    let (start, first) = (start?, first?);
    all.retain(|(at, p)| (at - start).abs() <= ONE_START_S && !p.text.trim().is_empty());
    let parts = all.into_iter().map(|(_, p)| p).collect();
    Some((parts, asked.len(), first))
}

// When this report was last read to its end, and the bytes it then held: the run closed, each of its questions answered, and each called wrong looked
// into or carried to the next run. A reader that died or was cut off has read nothing, so the report is due again.
fn last_read(place: &Place<'_>) -> Option<(String, f64)> {
    let all = rows(&place.common);
    all.iter()
        .rev()
        .filter(|r| r["closed"] == true)
        .find_map(|r| {
            let utc = r["run"].as_str()?;
            let of = run_of(&all, utc);
            let reports = of[0]["reports"].as_array()?.iter();
            let own = reports.filter(|o| o["name"] == NAME).next_back()?;
            let (open, dropped) = (page::unanswered(&of), page::dropped(&of));
            let asked = words(&own["ids"]).into_iter();
            let mut questions = asked.filter(|id| filed::item(&of, id).is_none());
            let whole = !open.contains(&format!("the checklist {NAME}"))
                && questions.all(|q| {
                    let cause = format!("the cause of {q}");
                    !open.contains(&q) && !open.contains(&cause) && !dropped.contains(&q)
                });
            whole.then_some((utc.to_owned(), own["number"].as_f64()?))
        })
}

// `make start-load`: the parts at `now`, numbered, each with its bytes and its words; with `due`, only where a reading is due.
//
// # Errors
// The settings could not be read, or no start of the main session is found.
pub fn report(place: &Place<'_>, now: f64, due: bool) -> Result<String, String> {
    let set = Settings::read(&place.tree)?.part(NAME);
    let mut parts = Vec::new();
    for (path, whose) in set.pairs("files") {
        let whose = if whose == "theirs" {
            said::THEIRS
        } else {
            "ours"
        };
        sections(place, &path, whose, &mut parts);
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole size from the settings"
    )]
    let most = set.number("tail-mb") as u64 * 1_000_000;
    let found = tail(&place.common, most).and_then(|t| started(&t));
    let (lists, asked, first) =
        found.ok_or("no start of the main session stands in the end of its transcript")?;
    parts.extend(lists);
    let whole: usize = parts.iter().map(|p| p.text.len()).sum();
    #[allow(
        clippy::cast_precision_loss,
        reason = "the count is far under 2^52, shown rounded"
    )]
    let size = whole as f64;
    if let Some((utc, was)) = last_read(place).filter(|_| due) {
        let age = (now - karo_os::iso::parse(&utc).unwrap_or_default()) / DAY;
        if age < set.number("days") && size < was * (1.0 + set.number("grown") / 100.0) {
            return Ok(format!(
                "not due: read {utc} at {was} bytes\nNUMBER {whole}\n"
            ));
        }
    }
    let (_, total) = changes::spent(place, first);
    let mut out = format!(
        "# What loads into each main session: {whole} bytes in {} parts\n\nEach of its turns reads all of it again. A part's own words stand under it, after `>`. The tools' own descriptions and the system prompt are not here.\n",
        parts.len()
    );
    for (n, p) in parts.iter().enumerate() {
        #[allow(
            clippy::cast_precision_loss,
            reason = "the count is far under 2^52, shown rounded"
        )]
        let read = p.text.len() as f64 * TOKENS_A_BYTE * asked as f64;
        #[allow(
            clippy::cast_precision_loss,
            reason = "the count is far under 2^52, shown rounded"
        )]
        let share = 100.0 * read / total.max(1) as f64;
        // no tasks' tokens on record: no share can be told
        let share = if total == 0 { 0.0 } else { share };
        let _ = writeln!(
            out,
            "\n- **M{}. {}** {} bytes, {}; its turns read it {asked} times, {share:.3}{}",
            n + 1,
            p.name,
            p.text.len(),
            p.whose,
            said::OF_DAYS
        );
        for l in p.text.trim().lines() {
            let _ = writeln!(out, "> {l}");
        }
    }
    let _ = writeln!(out, "\nNUMBER {whole}");
    Ok(out)
}
