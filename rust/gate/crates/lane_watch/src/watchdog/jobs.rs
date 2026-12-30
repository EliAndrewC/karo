// A quiet job of the session's that failed, between the session and a helper of its desk (`karo_lane::quiet_job::untold`): whose it is to mend,
// and what the helper made of it.
// PROCESS: `COORDINATOR_KEPT_AWAKE.failed_job_told`

use std::path::Path;

use karo_lane::quiet_job::untold;
use karo_queue::builder_queue::policy::designated;
use serde_json::Value;

// How long a turn may write nothing before it is taken for one that was broken off: past it a helper takes the failure.
// PROCESS: GUESS
const TURN_S: f64 = 600.0;
// How a helper's report opens its line on a job, whose id follows.
const JOB: &str = "JOB ";
// How much of a report with no such line is told, in characters.
// PROCESS: GUESS
const SHOWN: usize = 300;

// Whether the session of `transcript` is in the middle of a turn at `now`: its last record is no end of one. The records of the harness's
// own, such as a hook's, are passed over.
fn mid_turn(transcript: Option<&Path>, now: f64) -> bool {
    let young = super::find::last_write(transcript).is_some_and(|t| now - t < TURN_S);
    let Some(path) = transcript.filter(|_| young) else {
        return false;
    };
    let mut runs = false;
    let _ = karo_base::transcript::backward::lines(path, &mut |raw| {
        let r: Value = serde_json::from_slice(raw).unwrap_or_default();
        let ends = r["type"] == "assistant" && r["message"]["stop_reason"] == "end_turn";
        runs = !ends;
        ends || r["type"] == "assistant" || r["type"] == "user"
    });
    runs
}

// The failures a helper is to mend, each as the lane's log says it: none while the session is mid-turn, whose next call takes them.
#[must_use]
pub fn asks(common: &Path, transcript: Option<&Path>, now: f64) -> Vec<String> {
    if mid_turn(transcript, now) {
        return Vec::new();
    }
    untold::given(common)
}

// Which of the tasks `words` names stand on the GM's list, by `listed`; empty where it names none or no list stands.
fn on_list(words: &str, listed: &dyn Fn(&[String]) -> Option<Vec<bool>>) -> String {
    let id = |w: &&str| {
        let n = w.strip_prefix('S').unwrap_or_default();
        !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
    };
    let mut ids: Vec<String> = Vec::new();
    for w in words.split(|c: char| !c.is_ascii_alphanumeric()).filter(id) {
        if !ids.iter().any(|i| i == w) {
            ids.push(w.to_owned());
        }
    }
    let Some(on) = (!ids.is_empty()).then(|| listed(&ids)).flatten() else {
        return String::new();
    };
    let said = ids.iter().zip(on).map(|(id, on)| {
        let is = if on { "is" } else { "is NOT" };
        format!("{id} {is} on the GM's list")
    });
    format!(" ({})", said.collect::<Vec<_>>().join(", "))
}

// Whether each standalone task of `ids` is in the designated work of the clone of `common`; none where no such list stands.
fn designated(common: &Path, ids: &[String]) -> Option<Vec<bool>> {
    let set = designated::standing(&crate::git::pool_tree(common))?;
    let on = |id: &String| set.member(&format!("standalone {id}")).is_some();
    Some(ids.iter().map(on).collect())
}

// Has the session told what the helper of `asks` did with each failed job among them, by its report `said`: its line on the job, or, where
// it wrote none, how the report opens.
pub fn told(common: &Path, asks: &str, said: &str) {
    told_by(common, asks, said, &|ids| designated(common, ids));
}

fn told_by(common: &Path, asks: &str, said: &str, listed: &dyn Fn(&[String]) -> Option<Vec<bool>>) {
    for id in untold::named(asks) {
        let opens = format!("{JOB}{id}:");
        let own = said.lines().find_map(|l| {
            let l = l.trim().trim_start_matches(['-', '*', ' ']);
            l.strip_prefix(&opens)
        });
        let words = own.map_or_else(
            || {
                let whole = said.split_whitespace().collect::<Vec<_>>().join(" ");
                whole.chars().take(SHOWN).collect()
            },
            |l| l.trim().trim_matches(['*', ' ']).to_owned(),
        );
        let list = on_list(&words, listed);
        untold::say(common, &id, &format!("its helper: {words}{list}"));
    }
}

#[cfg(test)]
mod tests;
