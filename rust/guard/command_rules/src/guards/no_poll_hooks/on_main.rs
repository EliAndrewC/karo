// A wait loop that waits for main: main moves only when validation runs, so the loop can go on for hours over work that `develop`
// already holds. It is refused whatever else permits the loop (`POLL_OK`, a file watched), with the wait on `develop` to write.
// `MAIN_OK` and a reason lets it on to the other rules.

use karo_base::escape::{escape_or_refuse, Escape};
use karo_hooks::protocol::Answer;
use karo_lane_facts::wait_cond::{refusal, MAIN_OK};
use karo_os::log::fire;
use karo_text::regex::Lazy;
use karo_text::shape::strip_heredocs;

use super::{re, Ctx};

// A loop, from its keyword to its `done`, that names main to git: `origin/main`, `origin main` or a ref's path anywhere in it, main as a word
// of any git command (`git log main`, `git show main:<file>`), or of the pipe behind a git command that lists branches.
// NAMES MAIN: refuses a loop that waits on it
static LOOP_ON_MAIN: Lazy = Lazy::new(
    |t| t.contains(karo_project::text("{branches.main}")) && t.contains("done"),
    || {
        re(karo_project::pattern(concat!(
            r#"(?s)(?:^|[;&|(\s"'])(?:while|until|for)\s(?:(?!\bdone\b).)*?"#,
            r"(?:\borigin[/ ]{branches.main}|\brefs/heads/{branches.main}",
            r#"|\bgit\s(?:(?!\bdone\b)(?:[^;&|\n]|>&))*?(?:[\s"'^]|\.\.){branches.main}"#,
            r"|\bgit\s(?:-\S+ (?:[^-\s]\S* )?)*(?:branch|for-each-ref|show-ref|ls-remote|name-rev)\b",
            r#"(?:(?!\bdone\b)(?:[^;&|\n]|>&|\|(?!\|)))*?[\s"'^]{branches.main})"#,
            r"\b(?![\w/-]|\.\w| (?:session|thread|tree))",
            r"(?:(?!\bdone\b).)*\bdone\b"
        )))
    },
);

// The answer to a wait loop on main, or none where the call has none or its reason lets it on. The caller knows that a loop of it sleeps.
// PROCESS: COORDINATOR_KEPT_AWAKE.nothing_waits_on_main
pub(super) fn refused(cx: &Ctx) -> Option<Vec<Answer>> {
    if !LOOP_ON_MAIN.is_match(&strip_heredocs(&cx.cmd)) {
        return None;
    }
    match escape_or_refuse(&cx.cmd, MAIN_OK) {
        Escape::Refused(text) => {
            cx.log("blocked", "MAIN_OK-no-reason");
            Some(vec![Answer::Refuse(text)])
        }
        Escape::Escaped(why) => {
            // ESCAPE RECORDED HERE: MAIN_OK
            fire(
                "no-poll",
                "escaped",
                &why,
                "main-ok",
                &cx.event.input,
                cx.session,
            );
            None
        }
        Escape::None => {
            cx.log("blocked", "loop-on-main");
            let instead = "make wait-for COND=\"on-develop:<feature> T<n>\", or COND=\"ref:develop <commit>\", with run_in_background";
            let said = refusal("BLOCKED (no-poll): this loop", instead);
            Some(vec![Answer::Refuse(said + " in the command\n")])
        }
    }
}

#[cfg(test)]
mod tests;
