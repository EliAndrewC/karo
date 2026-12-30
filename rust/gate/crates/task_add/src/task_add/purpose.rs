// WHAT THE GM WANTS THE RESULT FOR, asked as a task that comes of their words is filed (`PURPOSE=`, the field `purpose` of its file): what they
// want to be able to see or do with it, and which numbers of the task are only ours. S3043 was filed for a shorter report of where the time
// goes, its title saying "at most six bullets" and "5,000 characters", the session's own numbers, and never what the report was for. Three
// tasks were then built to the numbers, and the short steps the GM wanted to see were left out.
//
// Asked where the title names the GM, or the SECTION= file quotes them; `PURPOSE=no:"<why>"` answers for a title that only speaks of them. The
// file's own header may give the field in place of `PURPOSE=`. Not asked: a program's filing, which has nobody to ask.
// PROCESS: TASK_IS_ITS_OWN_FILE.purpose_asked

use karo_base::escape::enough;
use karo_queue::builder_queue::called_out;

use super::{one_line, speed_up};
use crate::tick::Env;

// The field.
pub(super) const FIELD: &str = "purpose";
// What opens the half that names our own numbers.
const OURS: &str = "; GUESS:";
const FORM: &str = "PURPOSE=\"<what they want to be able to see or do with the result, in their words where they gave them>; GUESS: <each number or limit in the task that they did not give, or none>\"";

// Does `value` say what it is for, and which numbers are ours? No square bracket: a reader of lines sees the field as the tag `[purpose: ...]`.
fn whole(value: &str) -> bool {
    value.rsplit_once(OURS).is_some_and(|(wants, ours)| {
        enough(wants.trim()) && !ours.trim().is_empty() && !value.contains(['[', ']'])
    })
}

// Does the filing of `title`, its text `text`, come of the GM's words, as far as a program can see?
fn of_the_gm(title: &str, text: &str) -> bool {
    let named = title
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "GM");
    named || !called_out::quoted(text).is_empty()
}

// The field that the filing of `title` with the text `text` writes, "" for none; `drafted` is the one in the SECTION= file's header, and `need` is
// whether `make task-add` itself files.
//
// # Errors
// Why it is refused: a task of the GM's words that does not say it whole, or both `PURPOSE=` and the header's.
pub(super) fn asked(
    (title, text): (&str, &str),
    drafted: Option<&str>,
    (env, need): (Env, bool),
) -> Result<String, String> {
    let given = one_line(env("TASK_PURPOSE").unwrap_or_default().trim()).into_owned();
    if !given.is_empty() && drafted.is_some() {
        return Err(format!(
            "PURPOSE= given, and the SECTION= file's header has its own `{FIELD}`: give one"
        ));
    }
    let value = drafted.unwrap_or(&given);
    if whole(value) {
        return Ok(given);
    }
    let owed = need && of_the_gm(title, text) && !speed_up::by_program(env);
    if speed_up::said_no(&given) || (value.is_empty() && !owed) {
        return Ok(String::new());
    }
    Err(format!("a task that comes of the GM's words says what it is for, and which of its numbers are only ours: {FORM}. A number of ours is a guess that its builder drops where it works against the purpose. Where it only speaks of the GM: PURPOSE=no:\"<why>\""))
}
