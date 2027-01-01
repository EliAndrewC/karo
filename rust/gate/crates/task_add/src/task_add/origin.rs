// PROCESS: NEW_TASKS_COUNTED_BY_KIND.kinds_apart
// WHERE A TASK COMES FROM, the field `origin` of its file, by which `make task-origins` counts what follows the tasks we finish (the words:
// `karo_gate_core::origin`). A cause that the filing names makes it a fault a recent task brought, and nothing is asked. Any other filing is
// asked one word, `ORIGIN=`: of 409 tasks filed as no bug, 331 named another task (2027-01-01), so none of them shows by itself whether it is new
// work or what that task left half done.
//
// Not asked: a note under another task, which is no task; and a program's filing, which has nobody to ask and is written `unknown`.

use std::path::Path;

use karo_gate_core::origin::{self, Origin, FIELD};
use karo_gate_core::regresses::{self, Target};
use karo_text::layout::common_dir;
use karo_text::names::STANDALONE;
use karo_text::py_text::{is_task, strip};

use super::asks::Asks;
use super::own_file::refusal;
use super::speed_up::{by_program, by_watchdog};
use crate::tick::Env;

// What is asked, as the refusal says it.
const ASKED: &str = "say where the task comes from: ORIGIN=new (work decided on), old (a fault of long standing), \"recent <task or commit>\" (a fault that one brought in), \"unfinished <task>\" (what that one left half done), \"standard <what was raised>\" (a fault only by a raised standard) or \"seam <the parts>\" (parts that do not fit together), neither blaming a commit, \"other <a few words>\" (fits none: these are the groupings in use, and a better one is worth saying), or unknown where you did not find out";

// `title` with the tag of its origin, and of the cause that a recent fault names; a refusal is kept in `asks`.
pub(super) fn written(root: &Path, title: &str, asks: &mut Asks) -> String {
    let env = asks.env();
    if env("TASK_FOLD_INTO").is_some_and(|into| !strip(&into).is_empty()) {
        return title.to_owned();
    }
    let parents =
        || common_dir(root).map_or(Vec::new(), |c| super::parents::parents(&c, root, env));
    let parents: Vec<String> = parents().into_iter().filter(|p| task_named(p)).collect();
    let told = told(title, &parents, env).map_err(|why| refusal(&why));
    asks.or(told, &["ORIGIN"], || title.to_owned())
}

// Is `parent`, `529 T14` or `standalone S12`, a task, and not the coordinator's hold of its own tree?
fn task_named(parent: &str) -> bool {
    parent.rsplit(' ').next().is_some_and(is_task)
}

// `parent` as an origin names it: a standalone task by its id alone.
fn reference(parent: &str) -> Result<Target, String> {
    let own = parent.strip_prefix(STANDALONE).map(str::trim);
    regresses::parse(own.unwrap_or(parent))
}

fn told(title: &str, parents: &[String], env: Env) -> Result<String, String> {
    let given = env("TASK_ORIGIN").unwrap_or_default();
    let given = strip(&given);
    let cause = regresses::of(title).and_then(Result::ok);
    let origin = match (given, cause) {
        ("" | "recent", Some(cause)) => Origin::Recent(cause),
        ("unfinished", _) => match parents {
            [one] => Origin::Unfinished(reference(one)?),
            _ => return Err(format!("ORIGIN=unfinished names no task: {ASKED}")),
        },
        ("", None) if by_program(env) || by_watchdog(env) => Origin::Unknown,
        ("", None) => return Err(ASKED.to_owned()),
        (word, cause) => {
            let origin = origin::parse(word).map_err(|why| format!("ORIGIN={why}: {ASKED}"))?;
            let agrees = |c: &Target| matches!(&origin, Origin::Recent(t) if t == c);
            if cause.is_some_and(|c| !agrees(&c)) {
                return Err("ORIGIN= says another thing than the cause that BUGFIX= or REGRESSES= names: give ORIGIN=recent or leave it out".to_owned());
            }
            origin
        }
    };
    let title = match &origin {
        Origin::Recent(cause) if regresses::of(title).is_none() => regresses::tagged(title, cause),
        _ => title.to_owned(),
    };
    Ok(regresses::after_tags(
        &title,
        &format!("[{FIELD}: {}]", origin.written()),
    ))
}

#[cfg(test)]
mod tests {
    use super::told;

    // Would catch: a grouping that blames no commit refused at a filing, or written without its words.
    // Asserts NEW_TASKS_COUNTED_BY_KIND.kinds_apart.
    #[test]
    fn a_fault_that_no_commit_brought_is_filed_with_its_words() {
        let env =
            |name: &str| (name == "TASK_ORIGIN").then(|| "seam the queue and the lane".to_owned());
        let title = told("a queue stands", &[], &env).unwrap();
        assert_eq!(
            title,
            "[origin: seam the queue and the lane] a queue stands"
        );
    }
}
