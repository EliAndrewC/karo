// PROCESS: FILE_LINE_CAP.over_bar_refused
// A check's return: its state, its EDIT blocks and its kept reply; and its dispatches closed once its findings are answered.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{
    array_mut, dispatches, has_subject, map_mut, reply, subject_of_path, subject_of_unit,
    subjects_of, text, RESEARCH_UNITS, SAFE_NAME,
};
use karo_text::pyjson::falsy;

// The EDIT blocks that the returned and unanswered dispatches proposed for `subject`, read from their kept replies: every block of a
// dispatch on the subject, and another's blocks on the subject's own page.
pub(super) fn returned_edits(state: &Value, subject: &str) -> Vec<Value> {
    let names_page = |d: &Value| {
        let files = d.get("edited").and_then(Value::as_array);
        let mut paths = files.into_iter().flatten().filter_map(Value::as_str);
        paths.any(|p| subject_of_path(p) == subject)
    };
    dispatches(state)
        .into_iter()
        .filter(|d| text(d, "state") == "returned" && (has_subject(d, subject) || names_page(d)))
        .flat_map(|d| {
            let own = has_subject(d, subject);
            reply::blocks(&reply::reply_file(text(d, "reply")))
                .into_iter()
                .filter(move |(p, _, _)| own || subject_of_path(p) == subject)
        })
        .map(|(p, o, n)| json!([p, o, n]))
        .collect()
}

// The pages the EDIT blocks of `reply_text` name.
pub(crate) fn block_pages(reply_text: &str) -> Vec<String> {
    let pages: BTreeSet<String> = reply::blocks(reply_text)
        .iter()
        .map(|(path, _, _)| subject_of_path(path))
        .filter(|s| !s.is_empty())
        .collect();
    pages.into_iter().collect()
}

// Adds the files `reply_text`'s EDIT blocks name to dispatch `d` (`edited`, empty where it has none), so that `make apply-edits` parses
// only the replies that edit its own files. A dispatch that holds a kept reply and no list stays without one: that reply's files are
// unknown, and a reader takes a dispatch with no list as one to read.
fn note_edited(d: &mut Value, reply_text: &str) {
    if d.get("edited").is_none() && !falsy(d.get("reply")) {
        return;
    }
    let mut files = d
        .get("edited")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (path, _, _) in reply::blocks(reply_text) {
        if !files.contains(&json!(path)) {
            files.push(json!(path));
        }
    }
    d["edited"] = Value::Array(files);
}

fn safe_tid(tid: &str) -> String {
    SAFE_NAME.replace_all(tid, "_").into_owned()
}

// The directory of the checks' kept replies, beside the state at `path`.
#[must_use]
pub fn replies(path: &Path) -> PathBuf {
    path.with_file_name("check-replies")
}

// The file in `replies` that the reply of the dispatch `tid` is kept in, the first that held any text; it is there once the check has
// returned.
#[must_use]
pub fn reply_kept(replies: &Path, tid: &str) -> PathBuf {
    replies.join(format!("{}.md", safe_tid(tid)))
}

fn keep_reply(keep: &Path, tid: &str, reply_text: &str) -> Option<String> {
    let _ = std::fs::create_dir_all(keep);
    let file = reply_kept(keep, tid);
    std::fs::write(&file, reply_text).ok()?;
    Some(file.to_string_lossy().into_owned())
}

// Records a check's return: its state, its EDIT blocks on its subjects and, with `keep`, its reply kept for the round arbiter.
pub fn returned(state: &mut Value, agent_id: &str, reply_text: &str, keep: Option<&Path>) {
    let tids: Vec<String> = state
        .get("dispatches")
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    for tid in tids {
        let mut d = state["dispatches"][&tid].clone();
        let mine = text(&d, "aid") == agent_id;
        if mine && !reply_text.trim().is_empty() {
            note_edited(&mut d, reply_text);
        }
        if mine && keep.is_some() && !reply_text.is_empty() && falsy(d.get("reply")) {
            if let Some(kept) = keep.and_then(|k| keep_reply(k, &tid, reply_text)) {
                d["reply"] = json!(kept);
            }
        }
        if mine && !reply_text.trim().is_empty() && falsy(d.get("rounded")) {
            let counted: Vec<String> = d
                .get("counted")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            let feature = text(state, "feature").to_owned();
            for unit in counted {
                // The feature its count began in, where its rounds are filed and ruled.
                let homes = map_mut(state, "round_home");
                if !feature.is_empty() && !homes.contains_key(&unit) {
                    homes.insert(unit.clone(), json!(feature));
                }
                let rounds = map_mut(state, "rounds");
                let n = rounds.get(&unit).and_then(Value::as_u64).unwrap_or(0);
                rounds.insert(unit, json!(n + 1));
            }
            d["rounded"] = json!(true);
        }
        if mine && text(&d, "state") == "running" {
            d["state"] = json!("returned");
            for (path, old, new) in reply::blocks(reply_text) {
                let subjects = subjects_of(&d);
                // A check bundled by source may edit a page that is none of its subjects: the freeze looks there for the block.
                let page = subject_of_path(&path);
                if !page.is_empty() && !subjects.contains(&page) {
                    array_mut(map_mut(state, "edits"), &page).push(json!([path, old, new]));
                }
                for s in subjects {
                    array_mut(map_mut(state, "edits"), &s).push(json!([path, old, new]));
                    let unit = format!("{}|{s}", text(&d, "check"));
                    array_mut(map_mut(state, "own_edits"), &unit).push(json!(new));
                }
            }
        }
        // Nothing reads a rounded dispatch's `counted` after this, so it is pruned to keep the state small. Its
        // `marks` were applied by its launch or its wave's pairing; any still here are stale and must never be applied.
        if let Some(m) = d.as_object_mut().filter(|m| !falsy(m.get("rounded"))) {
            m.shift_remove("counted");
            m.shift_remove("marks");
        }
        state["dispatches"][&tid] = d;
    }
}

fn answer_names(check: &str) -> Vec<String> {
    let mut names = vec![check.to_owned()];
    if RESEARCH_UNITS.contains(&check) {
        names.push(karo_project::text("{checks.panel-facts}").to_owned());
    }
    names
}

// Closes the dispatches of `check` on any of `subjects`, and says how many it closed.
pub fn answered_count(state: &mut Value, check: &str, subjects: &[String]) -> usize {
    let names = answer_names(check);
    let mut n = 0;
    if let Some(ds) = state.get_mut("dispatches").and_then(Value::as_object_mut) {
        for d in ds.values_mut() {
            let name_hit = names.iter().any(|x| x == text(d, "check"))
                || text(d, "check") == "*"
                || check == "*";
            let overlap = subjects_of(d).iter().any(|s| subjects.contains(s));
            if name_hit && overlap && text(d, "state") != "answered" {
                d["state"] = json!("answered");
                n += 1;
            }
        }
    }
    n
}

// Closes, once answers are recorded for `check` on the units `slugs` (`rust/gate/crates/owed/src/record/owed/answers.rs`), the dispatches
// of that check on those units' subjects.
pub fn record_answer(root: &Path, check: &str, slugs: &[String]) {
    let Some(path) = super::super::state_path(&root.to_string_lossy()).filter(|p| p.is_file())
    else {
        return;
    };
    let Some(held) = super::super::locked(&path) else {
        return;
    };
    let mut state = super::super::load(&path);
    let subjects: BTreeSet<String> = slugs
        .iter()
        .map(|slug| subject_of_unit(slug.rsplit_once(':').map_or(slug.as_str(), |(_, t)| t)))
        .filter(|s| !s.is_empty())
        .collect();
    let subjects: Vec<String> = subjects.into_iter().collect();
    if answered_count(&mut state, check, &subjects) > 0 {
        let _ = super::super::store::save_state(&path, &mut state, karo_os::iso::now());
    }
    drop(held);
}
