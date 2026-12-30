// WHAT THE TASK IS, IN THE BUILDER'S PROMPT: the title and the description of each task its brief holds. With its name alone, a builder read
// what it was to do in its first turn and looked for the code in its second: of 104 builders of 2026-12-30 told so, none looked for it in the first
// (S3141, its figure put right by S3156). Its own instructions (`.claude/agents/builder.md`) have it look in the first.
// PROCESS: TOOL_CALLS_BATCHED.lookups_together

use std::fmt::Write as _;
use std::path::Path;

use karo_lane_facts::builder_brief;
use karo_records::features::{task_file, task_view};

// How the block names the directory of its task's files.
const HOME: &str = "SPECIFY_FEATURE_DIRECTORY=";

// A line for each task of the brief `block`, read in its `tree`: its id, its title and its description. "" for a block that names no
// directory, a repair's say, whose own lines tell the work; and a task with no file that reads is left out, its section still being read.
#[must_use]
pub fn about(block: &str, tree: &Path) -> String {
    let Some(marker) = builder_brief::parse(block) else {
        return String::new();
    };
    let Some((_, after)) = block.split_once(HOME) else {
        return String::new();
    };
    let ends = |c: char| c == '`' || c.is_whitespace();
    let dir = tree.join(after.split(ends).next().unwrap_or_default());
    let mut out = String::new();
    for task in marker.task.split(',') {
        let at = task_view::file_of(&dir, task).map(|(at, _)| at);
        let name = at.as_deref().and_then(Path::file_name);
        let name = name.unwrap_or_default().to_string_lossy();
        if let Ok(file) = task_file::read(&name, &task_view::own_text(&dir, task)) {
            let _ = writeln!(out, "{task}: {}. {}", file.title, file.description);
        }
    }
    out
}

#[cfg(test)]
mod tests;
