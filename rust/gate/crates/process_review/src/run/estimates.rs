// THE ESTIMATES A RUN ASKS FOR. A step with none, or one the cause reader found to accomplish more than its sentence says, first gets its sentence
// from one agent, then its size from another that is shown that sentence and the project's counts alone. A sentence that holds a time is
// sent back once. Sentences are asked for a few steps at a time (`steps-an-asking`), since an agent that is ended at its share has said nothing.
// PROCESS: PROCESS_REVIEWED_DAILY.expected_time_blind

use std::fmt::Write as _;

use serde_json::{json, Value};

use super::{said, Place, Settings};

pub const SENTENCE: &str = "step-sentence";
pub const ESTIMATE: &str = "step-estimate";
// How often a step's sentence is asked for in one run.
// PROCESS: GUESS
const TRIES: usize = 2;

// The steps that are to get a size, the first asked of first, each with what more it was found to accomplish ("" for a new one).
pub type Wanted = [(String, String)];

// The rows of the estimates' file; none where it does not stand.
fn rows(place: &Place<'_>, set: &Settings) -> Vec<Value> {
    let at = karo_text::settings_dir::at(&place.tree, set.text("estimates"));
    let text = std::fs::read_to_string(at).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

// The next agent for `wanted`, by the rows `since` they were wanted; none where each has
// its size, or can get none in this run.
#[must_use]
pub fn ask(place: &Place<'_>, set: &Settings, wanted: &Wanted, since: &[Value]) -> Option<Value> {
    if !place.agent(SENTENCE) || !place.agent(ESTIMATE) {
        return None;
    }
    let tried = |step: &str| since.iter().filter(|r| r["sent"][step].is_string()).count();
    let sentence = |step: &str| {
        since
            .iter()
            .rev()
            .find_map(|r| r["sentences"][step].as_str())
    };
    let open: Vec<&(String, String)> = wanted
        .iter()
        .filter(|(s, _)| sentence(s).is_none() && tried(s) < TRIES && !asked(since, s, SENTENCE))
        .take(set.count("steps-an-asking").max(1))
        .collect();
    let old = rows(place, set);
    if !open.is_empty() {
        let mut say =
            "Write the sentence of each of these steps, as your instructions say:\n".to_owned();
        for (step, more) in &open {
            let _ = write!(say, "\n- `{step}`");
            let had = old.iter().find(|r| r["step"] == **step);
            if let Some(had) = had.and_then(|r| r["accomplishes"].as_str()) {
                let _ = write!(say, "; its old sentence: {had}");
            }
            if !more.is_empty() {
                let _ = write!(say, "; found to accomplish more: {more}");
            }
            if tried(step) > 0 {
                say += "; your sentence held a time: write it with none";
            }
        }
        let of: Vec<&String> = open.iter().map(|(s, _)| s).collect();
        return Some(json!({"agent": SENTENCE, "of": of, "say": say}));
    }
    let ready: Vec<(&String, &str)> = wanted
        .iter()
        .map(|(s, _)| s)
        .filter(|s| !asked(since, s, ESTIMATE))
        .filter_map(|s| Some((s, sentence(s)?)))
        .collect();
    if ready.is_empty() {
        return None;
    }
    let checklist = place.file(set.text("sizes")).unwrap_or_default();
    let mut say = format!(
        "{checklist}\n\n# The project's counts\n\n{}\n# The steps\n\n",
        counts(place)
    );
    for (step, sentence) in &ready {
        let _ = writeln!(say, "- `{step}`: {sentence}");
    }
    let of: Vec<&String> = ready.iter().map(|(s, _)| *s).collect();
    Some(json!({"agent": ESTIMATE, "of": of, "say": say}))
}

// Whether `agent` was asked of `step` with nothing sent back since.
fn asked(since: &[Value], step: &str, agent: &str) -> bool {
    let of = |r: &Value| {
        r["took"] == agent && r["of"].as_array().is_some_and(|l| l.contains(&json!(step)))
    };
    since
        .iter()
        .rev()
        .find(|r| of(r))
        .is_some_and(|r| !r["sent"][step].is_string())
}

// What the estimator may know of the project's size, none of it a time.
pub(super) fn counts(place: &Place<'_>) -> String {
    let lines = |words: &[&str]| (place.git)(words).map_or(0, |t| t.lines().count());
    let commits = (place.git)(&["rev-list", "--count", "HEAD"]).unwrap_or_default();
    let size = |dir: &str| -> u64 {
        let files = std::fs::read_dir(place.common.join(dir))
            .into_iter()
            .flatten()
            .flatten();
        files
            .filter_map(|f| f.metadata().ok())
            .map(|m| m.len())
            .sum::<u64>()
            / 1_000_000
    };
    format!(
        "- files that git tracks: {}\n- packages: {}\n- commits: {}\n- logs of steps: {} MB; of the lane: {} MB\n",
        lines(&["ls-files"]),
        lines(&["ls-files", "--", "*Cargo.toml", "*package.json"]),
        commits.trim(),
        size("karo-events"),
        size("karo-lane"),
    )
}

// The sentences in `said` for `of`: those that hold, and those sent back for a time in them.
#[must_use]
pub fn sentences(text: &str, of: &[String]) -> (Value, Value) {
    let (mut good, mut sent) = (json!({}), json!({}));
    for r in said::rows(text, of, 2) {
        if said::holds_time(&r[1]) {
            sent[&r[0]] = json!(r[1]);
        } else if !r[1].starts_with("UNKNOWN") {
            good[&r[0]] = json!(r[1]);
        }
    }
    (good, sent)
}

// Writes each size in `said` with its step's sentence into the estimates' file, and has it filed; the steps written.
//
// # Errors
// The file could not be written or filed.
pub fn keep(
    place: &Place<'_>,
    set: &Settings,
    (text, of, now): (&str, &[String], &str),
    (since, wanted): (&[Value], &Wanted),
) -> Result<Vec<String>, String> {
    let sizes = said::sizes(&place.file(set.text("sizes")).unwrap_or_default());
    let mut all = rows(place, set);
    let mut done = Vec::new();
    let day = now.get(..10).unwrap_or(now);
    for r in said::rows(text, of, 4)
        .into_iter()
        .filter(|r| sizes.contains(&r[1]))
    {
        let step = &r[0];
        let sentence = since
            .iter()
            .rev()
            .find_map(|r| r["sentences"][step].as_str());
        let had = all.iter().position(|o| o["step"] == **step);
        let mut raised = had.map_or(json!([]), |i| all[i]["raised"].clone());
        let more = wanted.iter().find(|(s, m)| s == step && !m.is_empty());
        if let (Some(list), Some((_, more))) = (raised.as_array_mut(), more) {
            list.push(json!({"on": day, "more": more}));
        }
        let row = json!({"step": step, "accomplishes": sentence, "size": r[1], "per": r[2], "reason": r[3], "on": day, "raised": raised});
        match had {
            Some(i) => all[i] = row,
            None => all.push(row),
        }
        done.push(step.clone());
    }
    if done.is_empty() {
        return Ok(done);
    }
    all.sort_by_key(|r| r["step"].as_str().unwrap_or_default().to_owned());
    let lines: Vec<String> = all.iter().map(|r| format!("  {r}")).collect();
    let path = set.text("estimates");
    let at = karo_text::settings_dir::at(&place.tree, path);
    let text = format!("[\n{}\n]\n", lines.join(",\n"));
    std::fs::write(&at, text).map_err(|e| format!("{}: {e}", at.display()))?;
    // opened as a tool's commit: the filing takes any other for a fix made by hand, and stops on it for answers nobody has
    // PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit
    let msg = format!(
        "MSG=chore: the daily review's estimates: {} steps",
        done.len()
    );
    (place.make)(&["file-staged", &format!("FILES={path}"), &msg])?;
    Ok(done)
}
