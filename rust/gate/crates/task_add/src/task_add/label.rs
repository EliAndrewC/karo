// WHAT A TASK AFFECTS, written as it is filed into the field `labels` of its file, by which the GM's weights order the queue
// (`karo_lane::class_tags::labels`): worked out from the files it touches and its title's opening clause. Where it names a label's thing only
// further on, no program can say whether it is about that or saw it there, so `make task-add` asks: `LABELS="ttt-report"`, or `none`. A task
// that names none is filed with no field. A program's filing is never asked.
// PROCESS: BUILDER_SCHEDULING_POLICY.label_weighted

use std::path::Path;

use karo_queue::builder_queue::policy::labels::{self, Labels, FIELD, NONE};
use karo_text::py_text::strip;

use crate::tick::Env;

// The labels there are in the repository `root`.
pub(super) fn all(root: &Path) -> Labels {
    let common = karo_text::layout::common_dir(root);
    labels::read(root, &common.unwrap_or_else(|| root.join(".git"))).0
}

fn given(env: Env) -> String {
    strip(&env("TASK_LABELS").unwrap_or_default()).to_owned()
}

// The line of the filing of `title` as a reader of labels has it: with the labels and the files given beside it.
pub(super) fn line(title: &str, env: Env) -> String {
    let tag = |name: &str, value: &str| {
        let value = super::one_line(value.trim());
        (!value.is_empty()).then(|| format!("[{name}: {value}] "))
    };
    let files = env("TASK_FILES").unwrap_or_default();
    let tags = [tag(FIELD, &given(env)), tag("touches", &files)];
    tags.into_iter().flatten().collect::<String>() + title
}

// The field's value for the filing of `title` in `root`, "" for none; `drafted` is the one in the SECTION= file's header, which stands, and
// `need` is whether `make task-add` itself files.
//
// # Errors
// A word that is no label, or the question, where neither the files nor the opening clause settle it.
pub(super) fn asked(
    root: &Path,
    title: &str,
    drafted: Option<&str>,
    (env, need): (Env, bool),
) -> Result<String, String> {
    let all = all(root);
    let given = given(env);
    let names = || {
        let names: Vec<&str> = all.0.iter().map(|l| l.name.as_str()).collect();
        names.join(", ")
    };
    let said = if given.is_empty() {
        drafted.unwrap_or_default()
    } else {
        &given
    };
    if let Some(word) = all.unknown(said).first() {
        return Err(format!(
            "LABELS= names `{word}`, which is no label: {}, or {NONE} (make labels lists them and adds one)",
            names()
        ));
    }
    if drafted.is_some() {
        return Ok(String::new());
    }
    if !given.is_empty() {
        let own = labels::listed(&given).join(", ");
        return Ok(if own.is_empty() { NONE.to_owned() } else { own });
    }
    let found = all.worked_out(&line(title, env));
    if found.labels.is_empty()
        && !found.in_doubt.is_empty()
        && need
        && !super::speed_up::by_program(env)
    {
        return Err(format!(
            "it names what the label {} stands for, past its opening clause: is the task about that, or did it only see it there? LABELS=\"<{}, or {NONE}>\" says which it affects, by which the GM's weights order it",
            found.in_doubt.join(" and "),
            names()
        ));
    }
    Ok(found.labels.join(", "))
}
