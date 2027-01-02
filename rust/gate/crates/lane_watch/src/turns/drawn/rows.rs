// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
//
// The rows of the GM's screen filled by what they did not ask for, by the hour (`make screen-rows`, S2350): what [`super`] counts, each
// by the rows it takes, so that neither a text joined into one line nor calls chained into one brings the figure down.
//
// What draws a row was seen by replaying the coordinating session's transcript in the Claude Code installed (2.1.358, `--resume`, 100 columns,
// fullscreen, 2027-01-02) beside the three pastes of the GM's own screen that stand in it (2026-12-25T12:51Z, 2026-12-26T01:41Z, 2026-12-28T14:00Z):
// - a run of calls of the shell and of reads is one row (`Read 1 file, ran 2 shell commands`), until a text, a notice or another tool's call;
// - a search for tools and a list of agents draw nothing, and any other tool draws a block of its own;
// - a shell call that changed files leaves the run for a block with the changes, and one that a hook refused shows itself and the reason;
// - a Stop that a hook held shows all that the hook said, and so does a word that a Stop hook adds;
// - a summary of the session's thinking is drawn as a text is.
// The pastes show the first and the last two; that the live screen draws the blocks as the replay does is taken from the replay.
//
// A row that holds nothing is not counted: blank ones, a table's rules, a code block's fences.

use std::path::Path;

use karo_gate_core::Reply;
use serde_json::Value;

use super::{report, Drawn, Tally, CALL, HOLD, KINDS};
use crate::turns::screen::read;

// The columns of the GM's screen. No transcript holds the real figure.
// PROCESS: GUESS
const WIDTH: usize = 100;

// What is left of them for a text, as the replay indents it.
// PROCESS: NONE
const TEXT_WIDTH: usize = WIDTH - 2;
// For what hangs under a line of its own.
// PROCESS: NONE
const UNDER_WIDTH: usize = WIDTH - 5;
// For a changed line, beside its number.
// PROCESS: NONE
const CHANGE_WIDTH: usize = WIDTH - 15;

// The rows after which the screen cuts another session's message.
// PROCESS: NONE
const PEER: u64 = 2;
// A refused command, and the reason it was refused for.
// PROCESS: NONE
const COMMAND: u64 = 4;
// PROCESS: NONE
const REASON: u64 = 3;
// The command and the output of a call that shows the files it changed.
// PROCESS: NONE
const TITLE: u64 = 2;
// PROCESS: NONE
const OUTPUT: u64 = 3;
// A new file, and the changed lines of one, in lines as they stand in it.
// PROCESS: NONE
const NEW_FILE: u64 = 10;
// PROCESS: NONE
const CHANGED: usize = 40;

const SUMMARY: &str = "summary";
const CLOSE: &str = "close";
const CHANGES: &str = "changes";
const REFUSED: &str = "refused";
const RECAP: &str = "recap";

// The kinds that only the rows are counted of.
const MORE: [(&str, &str); 4] = [
    (SUMMARY, "summaries of its thinking"),
    (CHANGES, "calls that show the files they changed"),
    (REFUSED, "calls that a hook refused"),
    (CLOSE, "closing lines of turns"),
];

// A call whose result has not come: its tool and what it was given.
pub(super) type Pending = (String, Value);

// The rows that `line` takes, its words kept whole where they fit.
fn wrapped(line: &str, width: usize) -> u64 {
    let (mut rows, mut at) = (1, 0);
    for word in line.split_whitespace() {
        let long = word.chars().count();
        let after = if at == 0 { long } else { at + 1 + long };
        if after <= width {
            at = after;
            continue;
        }
        rows += usize::from(at > 0) + (long - 1) / width;
        at = (long - 1) % width + 1;
    }
    rows as u64
}

// Whether the screen gives `line` a row with something on it: not a blank one, a table's rule or a code block's fence.
fn holds_words(line: &str) -> bool {
    let rule = line.contains("--") && line.chars().all(|c| "|-: ".contains(c));
    !line.is_empty() && !rule && !line.starts_with("```")
}

// The rows that `said` takes, the marks that the screen turns into letters left out.
fn rows(said: &str, width: usize) -> u64 {
    let lines = said.lines().map(str::trim);
    lines
        .filter(|l| holds_words(l))
        .map(|l| wrapped(&l.replace("**", "").replace('`', ""), width))
        .sum()
}

// The rows of a text of the session's.
pub(super) fn text(said: &str) -> u64 {
    rows(said, TEXT_WIDTH)
}

// The rows of what hangs under a line of its own.
pub(super) fn under(said: &str) -> u64 {
    rows(said, UNDER_WIDTH)
}

// The rows of what `r` brought, a notice of the kind `by`.
pub(super) fn notice(r: &Value, by: &str) -> u64 {
    let content = &r["message"]["content"];
    let content = if content.is_null() {
        &r["attachment"]["prompt"]
    } else {
        content
    };
    let said = crate::turns::text(content).unwrap_or_default();
    if by == HOLD {
        // `Ran 9 stop hooks`, and under it `Stop hook reported a problem`
        let why = said.split_once('\n').map_or("", |(_, why)| why);
        return 2 + under(why);
    }
    if by == "session" {
        return rows(&said, TEXT_WIDTH).clamp(1, PEER);
    }
    let summary = said
        .split_once("<summary>")
        .and_then(|(_, rest)| rest.split_once("</summary>"));
    // a scheduled check is `Running scheduled task`, whatever it says
    summary.map_or(1, |(s, _)| rows(s, TEXT_WIDTH).max(1))
}

// The rows of the changed lines of `file`.
fn changed(file: &Value, hunks: &str) -> u64 {
    let hunks = file[hunks].as_array().into_iter().flatten();
    let lines: Vec<&str> = hunks
        .filter_map(|h| h["lines"].as_array())
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let shown = lines.iter().take(CHANGED);
    let rows: u64 = shown
        .map(|l| rows(l.get(1..).unwrap_or_default(), CHANGE_WIDTH))
        .sum();
    rows + u64::from(lines.len() > CHANGED)
}

// `n` rows cut at `most`, with the row that says how many more there are.
fn cut(n: u64, most: u64) -> u64 {
    if n > most {
        most + 1
    } else {
        n
    }
}

fn given<'a>(input: &'a Value, key: &str) -> &'a str {
    input[key].as_str().unwrap_or_default()
}

// The rows of a block that a call of `tool` draws by itself, by its input and its result.
fn block(tool: &str, input: &Value, result: &Value) -> u64 {
    match tool {
        "SendMessage" => 1,
        "Write" => 2 + cut(rows(given(input, "content"), CHANGE_WIDTH), NEW_FILE),
        "Edit" => 2 + changed(result, "structuredPatch"),
        _ => 2,
    }
}

// The rows of a shell call that shows the files it changed; none for one that changed none.
fn with_changes(input: &Value, result: &Value) -> Option<u64> {
    let files = result["bashEditDiff"]["files"]
        .as_array()
        .filter(|f| !f.is_empty())?;
    let output = under(given(result, "stdout"));
    let files: u64 = files.iter().map(|f| 1 + changed(f, "hunks")).sum();
    Some(under(given(input, "command")).min(TITLE) + cut(output, OUTPUT) + files)
}

impl Drawn {
    // What `r` draws that only its rows are counted of: [`super`]'s figure knows nothing of it, or counts each call as it is made.
    pub(super) fn rows_alone(&mut self, r: &Value) {
        let own = r["type"] == "assistant";
        let blocks = r["message"]["content"].as_array().into_iter().flatten();
        for b in blocks {
            if b["type"] == "tool_result" {
                self.ended(b, &r["toolUseResult"]);
            }
            if !own || !self.unasked {
                continue;
            }
            let thought = given(b, "thinking").trim();
            if !thought.is_empty() {
                self.run = false;
                self.count(SUMMARY, 0, text(&format!("{thought} · summary")));
            }
            if b["type"] == "tool_use" && self.inside {
                let call = (given(b, "name").to_owned(), b["input"].clone());
                self.pending.insert(given(b, "id").to_owned(), call);
            }
        }
        match r["subtype"].as_str() {
            Some("turn_duration") if self.unasked => self.count(CLOSE, 0, 1),
            Some("away_summary") => {
                let said = format!("recap: {}", given(r, "content"));
                self.count(RECAP, 0, text(&said));
            }
            Some("stop_hook_summary") => {
                let added = r["hookAdditionalContext"].as_array().into_iter().flatten();
                let said: Vec<u64> = added
                    .filter_map(Value::as_str)
                    .map(|s| under(&format!("Stop hook says: {s}")))
                    .collect();
                if !said.is_empty() {
                    self.run = false;
                    self.count(super::LINE, 0, 1 + said.iter().sum::<u64>());
                }
            }
            _ => {}
        }
    }

    // A call's `result` came, and the screen shows the call for good: in the run that stands, or as a block of its own.
    fn ended(&mut self, b: &Value, result: &Value) {
        let id = given(b, "tool_use_id");
        let Some((tool, input)) = self.pending.remove(id) else {
            return;
        };
        if ["ToolSearch", "ListAgents"].contains(&tool.as_str()) {
            return;
        }
        let why = crate::turns::text(&b["content"]).unwrap_or_default();
        let refused = b["is_error"] == true && why.contains("hook error");
        let folds = ["Bash", "Read", "Grep", "Glob"].contains(&tool.as_str());
        if let Some(rows) = with_changes(&input, result) {
            self.run = false;
            return self.count(CHANGES, 0, rows);
        }
        if !folds && !refused {
            self.run = false;
            return self.count(CALL, 0, block(&tool, &input, result));
        }
        self.count(CALL, 0, u64::from(!self.run));
        self.run = true;
        if refused {
            let asked = under(given(&input, "command")).min(COMMAND);
            // `Not run`, and under it the reason
            let rows = asked + 1 + under(&why).min(REASON);
            self.count(REFUSED, 0, rows);
        }
    }
}

// `make screen-rows SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    let (hours, read) = match read::<Drawn>(common, "screen-rows", asked, now) {
        Ok(read) => read,
        Err(refused) => return refused,
    };
    let recaps: u64 = read
        .iter()
        .filter_map(|d| d.rows.get(RECAP))
        .map(|n| n[0])
        .sum();
    let apart = format!("not in the number, rows of Claude Code's own recaps: {recaps}\n");
    let kinds = [&KINDS[..], &MORE[..]].concat();
    let rows: fn(&Drawn) -> &Tally = |d| &d.rows;
    report(&read, hours, &kinds, ("rows", rows), &apart)
}

#[cfg(test)]
mod tests;
