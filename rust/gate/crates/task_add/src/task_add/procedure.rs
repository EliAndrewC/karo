// THE PROCEDURE TAG: `PROCEDURE=<name>` (`TASK_PROCEDURE`), written on the line as `[procedure: <name>]` after its leading tags, names the
// procedure that the task's builder runs in place of the default. A name is accepted where it has a procedure file, or is one of the
// known kinds with none yet, whose task runs the default. A name with neither, or one given beside a title that carries its own tag, is
// refused and nothing is written; a title's own tag is held to the same names.

use std::path::Path;

use karo_records::procedure::{find, of, tagged, OPEN};
use karo_text::py_text::strip;

use crate::tick::Env;
use crate::{reply, Reply};

fn refusal(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why}\n"),
        2,
    )
}

// `title` with its procedure tag, the names read under the tree `root`.
// PROCESS: PROCEDURE_BY_TASK_KIND.own_procedure_named
pub(super) fn written(title: &str, root: &Path, env: Env) -> Result<String, Reply> {
    let given = env("TASK_PROCEDURE")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if given.is_empty() {
        if let Some(Err(why)) = of(title).map(|t| t.and_then(|name| find(root, &name))) {
            return Err(refusal(&format!("the title's procedure tag: {why}")));
        }
        return Ok(title.to_owned());
    }
    if title.contains(OPEN) {
        return Err(refusal(&format!(
            "PROCEDURE= given, and the title carries its own {OPEN}...]: give one"
        )));
    }
    if let Err(why) = find(root, &given) {
        return Err(refusal(&format!("PROCEDURE=: {why}")));
    }
    Ok(tagged(title, &given))
}

// `title` with the tag of the procedure it gives, where [`written`] refused it: what its procedure frees it from is then not asked of it.
pub(super) fn stand_in(title: &str, env: Env) -> String {
    let given = env("TASK_PROCEDURE").unwrap_or_default();
    let given = strip(&given);
    if given.is_empty() || title.contains(OPEN) {
        title.to_owned()
    } else {
        tagged(title, given)
    }
}
