// PROCESS: FEATURE_TASK_CAP.late_task_split_out
// A TASK THAT COMES MUCH LATER THAN THE REST OF ITS FEATURE LEAVES IT AT ONCE, by the tool (S3456). The GM, 2026-12-31: "The moment we
// realize a task needs to happen way after the rest of the feature is when it should be split out." Left in, it keeps a feature open that is
// done but for it. What "much later" is: `karo_lane::pool_hold::later`.
//
// AT ITS FILING ([`split`]) it is filed as a standalone task, whose text opens with the feature it came of. AT A HOLD ([`held`]), `make
// pool-hold` given `UNTIL=`, the task is moved by `make task-move`'s own code, with its file, reviews, holds and waits, and so is each open task of
// the feature that waits on it, which is as late. They stay where the rest of the feature is no longer at work, since the move would then close
// the feature, which is for a reader to judge; and outside the coordinator's tree, where a move would be one builder's own. What stays is said
// with the command, and so is a hold `ON=session`, whose length no tool can tell.

use std::path::Path;

use karo_lane::pool_hold::{self, later};
use karo_records::features::task_file::TaskFile;
use karo_records::features::task_view;
use karo_records::features::tasks::id_key;
use karo_records::features::waits::time;
use karo_text::layout::{common_dir, Layout};
use karo_text::names::STANDALONE;

use crate::tick::{repo_root, spec_dir, Env};
use crate::Reply;

// What a filing says of its task that its wait is read from.
pub(super) struct Filed<'a> {
    // its title and its description, the clause of its wait at their end
    pub words: (&'a str, &'a str),
    pub types: &'a str,
    // the tasks it waits on
    pub waits: &'a str,
    pub fields: &'a [(String, String)],
    pub research: &'a str,
}

// Whether the task `filed` under the feature of this number and directory is to be a standalone one: the line its text opens with, and what
// its filer is told, `{S}` standing for its id. None for one that stays, a standalone filing, and a feature that is closed, which refuses it.
pub(super) fn split(
    root: &Path,
    feature: Option<(&str, &Path)>,
    filed: Filed<'_>,
) -> Option<(String, String)> {
    let (number, d) = feature?;
    let mut others = filed.fields.to_vec();
    others.push((
        karo_records::features::open_work::RESEARCH.to_owned(),
        filed.research.to_owned(),
    ));
    let task = TaskFile {
        // no task has this id, which keeps its feature's holds over it
        id: format!("F{number}.T0"),
        title: filed.words.0.to_owned(),
        description: filed.words.1.to_owned(),
        work_type: Some(filed.types.to_owned()),
        waits_on: filed
            .waits
            .split([' ', ','])
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect(),
        touches: Vec::new(),
        others,
        text: String::new(),
    };
    let look = later::Look::new(root, common_dir(root).as_deref());
    let Some(later::Wait::Late(why)) = look.wait(&task) else {
        return None;
    };
    if !look.other_work(d, "T0", false) || super::closed::refusal(d).is_some() {
        return None;
    }
    Some((
        format!("Of feature F{number}, and filed apart from it: {why}, well past the rest of that feature.\n\n"),
        format!("task-add: {{S}} is a standalone task and not one of F{number}: {why}, well past the rest of that feature. Where it is what the feature was made for: make task-move T={{S}} TO={number}\n"),
    ))
}

// `done`, the answer of `make pool-hold` from `cwd` with the words `env` has, and after it each held task that this moved out of its feature, or
// that may have to be.
#[must_use]
pub fn held(cwd: &Path, mut done: Reply, env: Env) -> Reply {
    let word = |k: &str| env(&format!("POOL_HOLD_{k}")).unwrap_or_default();
    if done.code != 0 || !word("CLEAR").is_empty() {
        return done;
    }
    let root = repo_root(cwd);
    let Some(common) = common_dir(&root) else {
        return done;
    };
    let dated = time(word("UNTIL").trim()).is_some_and(later::far);
    let asked = word("ON");
    let session = asked.split([' ', ',']).any(|w| w == pool_hold::on::SESSION);
    if !dated && !session {
        return done;
    }
    for name in pool_hold::parse(&word("TASKS")).unwrap_or_default() {
        if let Some((feature, task)) = name.split_once(' ').filter(|(f, _)| *f != STANDALONE) {
            done.stdout += &one(&root, &common, (feature, task), (dated, env));
        }
    }
    done
}

// What becomes of the held task `task` of `feature`: moved where its hold is `dated`, else the command that moves it; "" where it is no open
// task of an open feature here, or nothing else of its feature is at work.
fn one(
    root: &Path,
    common: &Path,
    (feature, task): (&str, &str),
    (dated, env): (bool, Env),
) -> String {
    let Some(d) = spec_dir(root, feature) else {
        return String::new();
    };
    let files = task_view::of_dir(&d);
    let key = id_key(task);
    let own = |f: &&karo_records::features::task_file::Listed| id_key(task_view::own_id(f)) == key;
    if !files.iter().find(own).is_some_and(|f| f.open) {
        return String::new();
    }
    let look = later::Look::new(root, Some(common));
    if !look.other_work(&d, task, true) {
        return String::new();
    }
    let command = |task: &str| format!("make task-move T={task} F={feature} TO={STANDALONE}");
    if !dated {
        return format!("pool-hold: {feature} {task} keeps its feature open. Where it is to wait well past the rest of it, move it out now: {}\n", command(task));
    }
    let stays = |task: &str, why: &str| {
        format!("pool-hold: {feature} {task} waits well past the rest of its feature and is still in it: {why}. Move it out once that is over: {}\n", command(task))
    };
    // a coordinator's tree that stands nowhere is not this one, which does
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    if real(&Layout::from_common(common).coordinator()) != real(root) {
        return stays(
            task,
            "this is not the coordinator's tree, where such a move is made",
        );
    }
    let mut out = String::new();
    for task in later::Look::with_waiters(&d, task) {
        let words = [super::task_move::one::WORD, &task, feature, STANDALONE].map(str::to_owned);
        let moved = super::task_move::cli_with(&words, root, env);
        if moved.code != 0 {
            return out + &stays(&task, moved.stderr.trim_end());
        }
        out += &moved.stdout;
    }
    out + &format!("pool-hold: {feature} {task} was moved out of its feature, which it would have kept open, with any task there that waits on it: make file-staged MSG=\"<subject>\" files the move\n")
}

#[cfg(test)]
mod tests;
