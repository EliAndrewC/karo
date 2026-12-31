// AN OVERHAUL'S PIECES WAIT UNTIL ITS TRIALS ARE OVER. A task whose field says `shape: Overhaul, rollout` is one of the pieces the change is
// made to; it waits while its feature is in an earlier phase, but for the one task that the record's [`TRIAL`] line names, so that trials go
// one at a time. Where the record has the [`GO`] line, the GM asked to be shown the trials first: the pieces wait on their words too.
//
// WHY A PROGRAM: the 13 pieces of feature 538 were let go after a first trial of 101 minutes, ten times what it should have taken, by a
// session that knew the causes. A program cannot tell the GM's words from invented ones: it has them written down, dated, where they are read.
//
// PROCESS: BUILDER_SCHEDULING_POLICY.wait_never_passed
// PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout

use super::{record, value, Record, FILE, SHAPES};
use crate::features::lookup::{feature, same_number, task_file, At};
use crate::features::task_view::shape_of;
use crate::features::tasks::id_key;
use crate::features::waits::time;

// What opens the line that names the one piece run as a trial.
pub const TRIAL: &str = "**Trial**:";
// What opens the line that holds the GM's go, where they asked to give one.
pub const GO: &str = "**The GM's go**:";
// How that line reads once it is given.
pub const GO_FORM: &str = "**The GM's go**: <YYYY-MM-DD>, \"<their words>\"";

// The phase the pieces are for.
const ROLLOUT: &str = "rollout";

// Whether the record `kept` asks for the GM's go and holds none: a day and words in quotation marks.
#[must_use]
pub fn go_owed(kept: &str) -> bool {
    if !kept.lines().any(|l| l.trim().starts_with(GO)) {
        return false;
    }
    let said = value(kept, GO).replace(['\u{201c}', '\u{201d}'], "\"");
    let day = |w: &str| {
        let w = w.trim_matches(|c: char| !c.is_ascii_digit());
        time(&format!("{w}T00:00Z")).is_some()
    };
    let words = said
        .split('"')
        .nth(1)
        .filter(|_| said.matches('"').count() > 1);
    let given = words.is_some_and(|w| w.contains(char::is_alphabetic) && !w.contains('<'));
    !(given && said.split_whitespace().any(day))
}

// Whether the record's trial is task `id` of the feature numbered `key`: its line names it as `T03`, of the record's own feature, or whole.
fn is_trial(r: &Record, key: &str, id: &str) -> bool {
    let named = value(&r.kept, TRIAL);
    let named = named.split(" (").next().unwrap_or_default().trim();
    let (of, named) = task_file(named).unwrap_or((&r.home, named));
    same_number(of, key) && id_key(named) == id_key(id)
}

// What a piece waits on, and what whoever is refused it can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wait {
    pub on: String,
    pub then: String,
}

// What the task `id` of the feature `name`, its line `title`, waits on until its overhaul's trials are over; none where it is no piece of
// one, is the trial, or the rollout has begun. A phase that cannot be read holds: a piece let go early is the fault this is for.
#[must_use]
pub fn waits(at: At, name: &str, (id, title): (&str, &str)) -> Option<Wait> {
    let overhaul = &SHAPES[0];
    let (shape, phase) = shape_of(title)?.split_once(", ")?;
    if shape != overhaul.name || phase != ROLLOUT {
        return None;
    }
    let key = name.split('-').next().unwrap_or_default();
    let read = feature(at, key).map_err(|e| e.to_string());
    let r = match read.and_then(|f| record(at, &f.path)) {
        Ok(Some(r)) if r.now.shape == overhaul => r,
        // the feature is no overhaul now, so no gate would ever let the task go
        Ok(_) => return None,
        Err(why) => {
            return Some(Wait {
                on: format!("the phase of its overhaul, which does not read: {why}"),
                then: "Mend what does not read, then ask again".to_owned(),
            })
        }
    };
    let early = r.now.at < overhaul.phases.len() - 1;
    if is_trial(&r, key, id) || !(early || go_owed(&r.kept)) {
        return None;
    }
    let home = &r.home;
    Some(if early {
        let phase = r.now.phase().unwrap_or_default();
        Wait {
            on: format!("the trials of its overhaul: {home} is still in {phase}, and only the piece on the `{TRIAL}` line of its {FILE} goes out before the rollout"),
            then: format!("The piece to try next is named on that line; make feature-shape F={home} GATE=1 ends the trials, or says what is left"),
        }
    } else {
        Wait {
            on: format!("the GM's go to the rollout: the `{GO}` line of {home}'s {FILE} holds no day and quoted words"),
            then: format!("Show the GM the last trial; once they have said go, their words stand there as `{GO_FORM}`"),
        }
    })
}

#[cfg(test)]
mod tests;
