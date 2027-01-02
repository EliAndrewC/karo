// THE ONE TASK OF A FIGURE OF THE SESSION'S OWN ([`FIGURES`]): past its limit the figure has one task, for its largest cause, and while that task is
// open or not yet on `develop` a look adds its figure and asks nobody. Before, each look wrote a note into an old task that nobody worked (S1864).
//
// The reader names the cause and [`super::answers`] has it filed. The task is known by its header, so nothing is kept of it but what a look saw:
// `held`, the task that a figure past its limit waits on; `landed`, the look that first saw the task closed on `develop`, whose hours lie on both sides
// of that and which judges nothing; `after`, whether the first look past that one found the figure back within its limit. If it is not, the
// reader is asked for the next largest cause.
// PROCESS: TARGET_TIME_RATCHETED.past_figure_worked

use std::fmt::Write as _;
use std::path::Path;

use karo_lane_facts::watch_filing::{of_look, waiting, Filing};
use serde_json::{json, Value};

use super::answers::{is_id, CAUSE};
use super::limits::Limit;
use super::{finished, git, page, refusals, turns, whole};

pub const FIGURES: [&str; 3] = [turns::NAME, refusals::NAME, refusals::REPEATS];

// The mark of the one task that `figure` has: the two of the Stops share theirs.
#[must_use]
pub fn mark(figure: &str) -> String {
    of_look(if figure == refusals::REPEATS {
        refusals::NAME
    } else {
        figure
    })
}

// Where the task of a figure stands.
pub(super) enum Task {
    // none was ever filed
    None,
    // the filing waits for promotion's runner
    Waits,
    Open(String),
    // closed on `staging` alone
    Lands(String),
    Closed(String),
}

// Whether `answer`, a reader's to a figure, named a cause, which files the figure's task.
fn caused(answer: &Value) -> bool {
    answer.as_str().is_some_and(|a| a.starts_with(CAUSE))
}

// The newest task for `figure`, by its header on the branch that filings go to.
fn task(common: &Path, figure: &str) -> Result<Task, String> {
    marked(common, &mark(figure))
}

// The newest task whose header says `mark`, which holds no sign that a pattern reads.
pub(super) fn marked(common: &Path, mark: &str) -> Result<Task, String> {
    let own = |f: &Filing| f.mark == mark && f.into.is_empty();
    if waiting(common).iter().any(own) {
        return Ok(Task::Waits);
    }
    let rev = finished::branch(common);
    let words = ["ls-tree", "-r", "--name-only", &rev, "--", "specs"];
    let files = git(common, &words)?;
    // quoted where the mark holds what YAML would refuse bare
    let line = format!("^watch: [\"']?{mark}[\"']?$");
    // it ends on 1 where no file has the line
    let words = ["grep", "-n", "-E", &line, &rev, "--", "specs"];
    let found = git(common, &words).unwrap_or_default();
    let of_line = |l: &str| {
        let path = l.split(':').nth(1)?;
        let id = path.rsplit('/').next()?.strip_suffix(".md")?;
        is_id(id).then(|| id.to_owned())
    };
    let number = |id: &String| id[1..].parse::<u64>().unwrap_or(0);
    let Some(id) = found.lines().filter_map(of_line).max_by_key(number) else {
        return Ok(Task::None);
    };
    Ok(if !page::is_closed(&files, &id) {
        Task::Open(id)
    } else if page::is_closed(&page::closed_files(common), &id) {
        Task::Closed(id)
    } else {
        Task::Lands(id)
    })
}

// Sets each figure of the look `row` against its task: one past its limit leaves `past` while its task stands, its figure added to an open one.
//
// # Errors
// Git's own words, or a filing that could not be written.
pub fn held(
    common: &Path,
    row: &mut Value,
    limits: &[Limit],
    before: &[Value],
) -> Result<(), String> {
    for limit in limits.iter().filter(|l| FIGURES.contains(&&*l.name)) {
        let figure = limit.name.as_str();
        let value = whole(row, figure);
        let past = !row["past"][figure].is_null();
        let landed = |id: &String| before.iter().any(|r| r["landed"][figure] == **id);
        let known = |id: &String| {
            let by = |r: &Value, f: &str| r["held"][f]["task"] == **id || caused(&r["answers"][f]);
            let shares = |f: &&str| mark(f) == mark(figure);
            before
                .iter()
                .any(|r| FIGURES.iter().filter(|f| shares(f)).any(|f| by(r, f)))
        };
        let told = |id: &String| before.iter().any(|r| r["after"][figure]["task"] == **id);
        let (id, state) = match task(common, figure)? {
            Task::None => continue,
            Task::Waits => (String::new(), "waits to be filed"),
            Task::Open(id) => (id, "is open"),
            Task::Lands(id) => (id, "is not yet on develop"),
            // one closed before the look filed any cause, as S2126 was, landed long ago
            Task::Closed(id) if !landed(&id) && !known(&id) => continue,
            Task::Closed(id) if !landed(&id) => {
                row["landed"][figure] = json!(id);
                (id, "reached develop within these hours")
            }
            Task::Closed(id) => {
                if value.is_some() && !told(&id) {
                    row["after"][figure] = json!({"task": id, "back": !past});
                }
                continue;
            }
        };
        let Some(value) = value.filter(|_| past) else {
            continue;
        };
        if let Some(of) = row["past"].as_object_mut() {
            of.remove(figure);
        }
        row["held"][figure] = json!({"task": id, "state": state});
        if state == "is open" {
            let utc = row["utc"].as_str().unwrap_or_default();
            let note = Filing {
                key: format!("pace-{figure}-{utc}"),
                mark: mark(figure),
                title: format!("{figure} is past its limit still"),
                note: format!(
                    "the look of {utc}: {figure} {value:.1}, past {}",
                    limit.at(0)
                ),
                into: id,
                ..Filing::default()
            };
            let kept = note.keep(common);
            kept.map_err(super::unfiled)?;
        }
    }
    Ok(())
}

// The last task for `figure` that a look of `rows` saw on `develop`.
#[must_use]
pub fn last<'a>(rows: &'a [Value], figure: &str) -> Option<&'a str> {
    let mut all = rows.iter().rev();
    all.find_map(|r| r["landed"][figure].as_str())
}

// What the look `row` says of the tasks, "" where nothing.
#[must_use]
pub fn line(row: &Value) -> String {
    let mut out = String::new();
    for figure in FIGURES {
        let (held, after) = (&row["held"][figure], &row["after"][figure]);
        if let Some(state) = held["state"].as_str() {
            let id = held["task"].as_str().unwrap_or_default();
            let _ = write!(out, "  {figure} is past its limit, its task {id} {state}");
        }
        if let Some(id) = after["task"].as_str() {
            let is = if after["back"] == true {
                "back within"
            } else {
                "still past"
            };
            let _ = write!(out, "  {figure} is {is} its limit after {id}");
        }
    }
    out
}
