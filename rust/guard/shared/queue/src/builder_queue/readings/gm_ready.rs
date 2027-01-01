// A TASK HELD FOR THE GM WHOSE WAITS HAVE LANDED IS READY FOR HIM: an open box of an open feature that an open GM question names
// (`asks_the_gm`) and whose own `(waits: ...)` clause names tasks that have all landed, any day it gives after them
// over, so that question is the one thing left holding it ([`super::waits`] says so and nothing else). The session's Stop names
// each one to the GM (`karo_guard_questions`' `escalation_hooks::gm_ready`), since nothing else would tell him that his part has come; `make gm-answered` or the question's
// hold cleared takes it off this list. A box with no wait clause is not listed: it was the GM's from the turn its question was
// kept, and the kept-question rule names it that turn.

use std::path::Path;

use karo_records::features::lookup::is_home;
use karo_records::features::spec_dir;
use karo_records::gm_questions::Question;

use crate::builder_queue::facts::open_staged;

use super::{closed_by_status, landing, open_boxes, waits, Lands, GM_ANSWER};

// A task ready for the GM: its feature's number, its id, the question that holds it and that question's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ready {
    // The feature's number (`495`).
    pub feature: String,
    // The task's id (`T43`).
    pub id: String,
    // The open question naming it, as `make gm-review` lists it (`Q7`).
    pub question: String,
    // The question's words.
    pub words: String,
}

// Every task of `root`'s features that is ready for the GM, by feature, then by its place in the feature's tasks.
//
// # Errors
// A tasks.md, a GM-review log or an event log a wait reads that cannot be read.
// PROCESS: GM_REVIEW_AFTER_LANDING.ready_task_named
pub fn ready_for_gm(root: &Path) -> Result<Vec<Ready>, String> {
    let open = karo_records::gm_questions::open(root);
    if open.is_empty() {
        return Ok(Vec::new());
    }
    let mut lands = Lands::new();
    let mut out = Vec::new();
    // the tree may stand behind: which boxes are open is `staging`'s word
    // PROCESS: TASK_TICK_BRANCH.waits_read_develop
    if let Some(all) = open_staged(root) {
        for (name, boxes) in all.iter().filter(|(name, _)| !is_home(name)) {
            out.extend(of_feature(root, name, boxes, &open, &mut lands)?);
        }
        return Ok(out);
    }
    for dir in spec_dir::all(root) {
        if !closed_by_status(&dir) {
            let boxes = open_boxes(&karo_records::features::tasks::open_text(&dir)?);
            let name = spec_dir::name(&dir);
            out.extend(of_feature(root, &name, &boxes, &open, &mut lands)?);
        }
    }
    Ok(out)
}

// The tasks of the feature `name`, its open boxes `boxes`, ready for the GM.
fn of_feature(
    root: &Path,
    name: &str,
    boxes: &[(String, String)],
    open: &[Question],
    lands: &mut Lands,
) -> Result<Vec<Ready>, String> {
    let number = karo_text::names::key_of(name);
    let moves = karo_records::features::moved::newest(root);
    let index = super::Boxes::of(boxes);
    let mut out = Vec::new();
    for (id, title) in boxes {
        let Some(q) = open.iter().find(|q| q.asks_ever(&moves, &number, id)) else {
            continue;
        };
        if landing(title).is_none()
            || waits(root, name, &index, (id.as_str(), title.as_str()), lands)?.as_deref()
                != Some(GM_ANSWER)
        {
            continue;
        }
        out.push(Ready {
            feature: number.clone(),
            id: id.clone(),
            question: q.id.clone(),
            words: q.question.clone(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
