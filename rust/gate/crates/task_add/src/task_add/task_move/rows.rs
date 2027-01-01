// PROCESS: FEATURE_TASK_CAP.one_task_moved
//
// What the plan a task leaves still says of it: the task's rows in the plan's tables, and the verdicts on the blocks that hold them.
//
// The move names the new id in each such row itself (`| S12 (was T05) the count |`) and carries the block's verdict to the text it wrote.
// WHY: a row left as it was had to be put right by hand, which changed a reviewed block, so that the plan gate held the whole feature's
// filing until a review read the rows again, though nothing was decided (S3468: F536 and F537, 2026-12-31). Only what the move writes is
// carried: a block already changed since its review stays owed, and so does any edit made by hand afterward.

use std::collections::BTreeMap;
use std::path::Path;

use karo_os::plan_text::{blocks, leading_task, leading_tasks};
use karo_records::features::archive::plan_parts;
use karo_records::features::tasks::id_key;
use serde_json::{json, Value};

use super::rewrite::{said, Moved};
use super::{block_sha, is_of, staged, write_file, OldPlan};

// `text` with each table row that opens with a moved task naming its new id, the old one beside it.
pub(super) fn named(text: &str, moved: &Moved) -> String {
    let row = |line: &str| -> Option<String> {
        let cell = line.strip_prefix('|')?;
        let (first, _) = cell.split_once('|')?;
        let id = leading_task(first.trim())?;
        let (f, n) = moved.get(&id_key(id))?;
        let new = format!("{} (was {id})", said(f, n));
        Some(format!("|{}", cell.replacen(id, &new, 1)))
    };
    text.split_inclusive('\n')
        .map(|l| row(l).unwrap_or_else(|| l.to_owned()))
        .collect()
}

// Each file of `d`'s plan written with its rows [`named`], and staged; the names of those that changed.
pub(super) fn written(d: &Path, moved: &Moved) -> Result<Vec<String>, String> {
    let mut wrote = Vec::new();
    for at in plan_parts::files(d) {
        let was = std::fs::read_to_string(&at).unwrap_or_default();
        let now = named(&was, moved);
        if now != was {
            write_file(&at, now.as_bytes())?;
            let name = at.strip_prefix(d).unwrap_or(&at);
            wrote.push(name.to_string_lossy().into_owned());
        }
    }
    staged(d, &wrote)?;
    Ok(wrote)
}

// The block verdicts of `rec`, `d`'s record, as its plan now reads: one on a text that only [`written`] changed stands for the new text, and,
// where the tasks' files left `d` (`taken_out`), one on a moved task's own block goes, having gone with the task.
pub(super) fn carried(d: &Path, rec: &mut Value, old: &OldPlan, moved: &Moved, taken_out: bool) {
    let Some(all) = rec.get_mut("blocks").and_then(Value::as_object_mut) else {
        return;
    };
    let now: BTreeMap<String, String> = blocks(&plan_parts::full(d))
        .into_iter()
        .map(|(k, b, _)| (k, b))
        .collect();
    for (key, entry) in all.iter_mut() {
        let Some((was, now)) = old.blocks.get(key).zip(now.get(key)) else {
            continue;
        };
        let new = named(was, moved);
        let sha = entry["sha256"].as_str().unwrap_or_default();
        if new != *was && new.trim_end() == now.trim_end() && is_of(sha, was, block_sha) {
            entry["sha256"] = json!(block_sha(now));
            // a record may keep the block's text beside its digest, which a later typo is told by
            if entry.get("text").is_some() {
                entry["text"] = json!(now);
            }
        }
    }
    let theirs = |key: &str| {
        let ids = leading_tasks(key.trim_start_matches('#').trim());
        !ids.is_empty() && ids.iter().all(|t| moved.contains_key(&id_key(t)))
    };
    all.retain(|key, _| !taken_out || now.contains_key(key) || !theirs(key));
}
