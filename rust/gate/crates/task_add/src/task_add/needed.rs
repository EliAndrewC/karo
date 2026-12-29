// WHETHER A STEP IS NEEDED AT ALL, AND UNTIL WHEN, asked as a speed-up of it is filed (`NEEDED=`, the field `needed` of its file): what goes
// wrong if it is never run again, and what ends that need. Its builder is asked the same by the question lists, but that is after the task
// has taken its place in the queue. S2816, a faster check, was filed and queued with the move that ended its need days away.
//
// Asked of a task whose types name Speed-up and not Map, whose work is no step of ours. The SECTION= file's own header may give the field in
// place of `NEEDED=`. Not asked: a program's filing, which has nobody to ask.
// PROCESS: TASK_IS_ITS_OWN_FILE.need_asked

use karo_base::escape::enough;
use karo_gate_plan::plan::questions::SPEED;

use super::{one_line, speed_up};
use crate::tick::Env;

// The field.
pub(super) const FIELD: &str = "needed";
const FORM: &str = "NEEDED=\"<what goes wrong if it is never run again>; until <the task or event that ends its need>\", or \"...; for good\"";

// Does `value` say what goes wrong, and until when? No square bracket: a reader of lines sees the field as the tag `[needed: ...]`.
fn whole(value: &str) -> bool {
    let Some((wrong, end)) = value.rsplit_once(';') else {
        return false;
    };
    let end = end.trim();
    let ends = end == "for good"
        || end
            .strip_prefix("until ")
            .is_some_and(|e| !e.trim().is_empty());
    ends && enough(wrong.trim()) && !value.contains(['[', ']'])
}

// Does `value` say that nothing goes wrong without the step?
fn nothing(value: &str) -> bool {
    let wrong = value.split(';').next().unwrap_or_default().trim();
    let wrong = wrong.to_lowercase();
    let opens = ["nothing goes wrong", "nothing would go wrong"];
    ["nothing", "none", "no"].contains(&&*wrong) || opens.iter().any(|w| wrong.starts_with(w))
}

// The field that the filing of a task of `types` writes, "" for none; `drafted` is the one in the SECTION= file's header, and `need` is whether
// `make task-add` itself files.
//
// # Errors
// Why it is refused: a speed-up that does not say it whole, one of a step that nothing needs, or both `NEEDED=` and the header's.
pub(super) fn asked(
    types: &str,
    drafted: Option<&str>,
    (env, need): (Env, bool),
) -> Result<String, String> {
    let given = one_line(env("TASK_NEEDED").unwrap_or_default().trim()).into_owned();
    if !given.is_empty() && drafted.is_some() {
        return Err(format!(
            "NEEDED= given, and the SECTION= file's header has its own `{FIELD}`: give one"
        ));
    }
    let value = drafted.unwrap_or(&given);
    if nothing(value) {
        return Err(format!("NEEDED=\"{value}\": where nothing goes wrong without the step, file its removal and not its speed-up"));
    }
    if whole(value) {
        return Ok(given);
    }
    let is = |of: &str| types.split(',').any(|t| t.trim().eq_ignore_ascii_case(of));
    let owed = need && is(SPEED) && !is("Map") && !speed_up::by_program(env);
    if value.is_empty() && !owed {
        return Ok(given);
    }
    Err(format!("a speed-up says whether what it makes faster is needed at all, and until when: {FORM}. Where nothing goes wrong without it, file its removal instead; where its need ends soon, file its removal for then"))
}
