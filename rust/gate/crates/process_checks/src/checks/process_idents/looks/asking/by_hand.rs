// THE FIGURES AN AGENT READS, of two kinds. One that a command printed past its line, or whose command gave no number, is checked before a
// task is filed: whether the count is right, whether chance or a later change explains it, and whether it is the change's doing. And one that
// no command prints is read once, at the second look or, where that was passed over, at the third; past its line it is checked the same way.
// A figure within its line by its command is given to nobody.
//
// A few changes are asked about at a time, one asking after the other: damage first, then the other misses, then the rest, each
// the longest looked at first. Of a figure in words the newest look alone is read; a command's miss is checked though a later look was taken. What is found
// is written into the look's own record. A miss that stands files a task, and so does a command that gave no number where the agent had none
// either: nobody would hear of it otherwise. A figure in words that nobody could read ends there and files none. Nor does a true miss that is
// not worth its mend (`by_hand/worth.rs`).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at

use std::fmt::Write as _;

use karo_lane_facts::machine_load;
use serde_json::{json, Value};

use super::super::kept::{self, moved, ASKED, ENDED, IDLE, READ};
use super::super::take::{rows, utc, World, RECORDS};
use super::super::{left_to_agent, line, words, FIGURES, READ_AT, SMALL};
use super::page::{every, since, title};
use super::{count, day_of, failing, keep, open, why};
use crate::checks::process_idents::DIR;

mod worth;

// How many changes one agent is given.
// PROCESS: GUESS
const BATCH: usize = 8;
// How many agents in a UTC day may end with no answer before a task is filed and no more are asked that day.
// PROCESS: GUESS
const TRIES: u64 = 3;
// How many letters of a later change's title the page shows.
// PROCESS: GUESS
const TITLE: usize = 300;
// How long a look's figures may stand unread before the change is counted as missed.
// PROCESS: GUESS
const LATE_S: f64 = 172_800.0;
// What a figure stands as where nothing it could have counted has happened since the change.
const NOTHING: &str = "nothing";
// What a figure past its line stands as where chance, or something other than the change, put it there.
const CHANCE: &str = "chance";
const OTHER: &str = "other";
// What a figure stands as that nobody could read.
const UNREAD: &str = "unread";
// How long a figure no agent could read is counted.
// PROCESS: NONE - a week
const WEEK_S: f64 = 604_800.0;

// Whether the figure `f` was printed by a command, and its miss is still to be checked.
fn unchecked(f: &Value) -> bool {
    f["checked"] == false
}

// Whether the figure `name` of the look `r` waits for an agent.
fn unread(r: &Value, name: &str) -> bool {
    let f = &r["figures"][name];
    let by_agent = left_to_agent(f) && f["stands"] == "unjudged";
    unchecked(f) || (by_agent && count(r, "look") >= READ_AT as u64)
}

// One look of each change that has figures for an agent, what cannot wait first. Of a change with several such looks it is the oldest whose
// miss is unchecked, so that a later look neither hides a miss nor takes the answer from the agent at work on it.
fn waiting(w: &World) -> Vec<Value> {
    let is =
        |r: &Value, what: &dyn Fn(&Value) -> bool| FIGURES.iter().any(|n| what(&r["figures"][n]));
    let mut all = every(w);
    all.retain(|r| is(r, &unchecked));
    all.sort_by_key(|r| words(r, "utc").to_owned());
    let mut newest = since(w, "");
    newest.retain(|r| FIGURES.iter().any(|n| unread(r, n)));
    newest.sort_by_key(|r| words(r, "utc").to_owned());
    all.append(&mut newest);
    let mut had = std::collections::BTreeSet::new();
    all.retain(|r| had.insert((words(r, "task").to_owned(), words(r, "rule").to_owned())));
    let damage = |f: &Value| unchecked(f) && f["stands"] == "damage";
    all.sort_by_key(|r| (!is(r, &damage), !is(r, &unchecked)));
    all
}

// The figures an agent read are taken, and the next few changes given to one.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at
pub fn pass(w: &World) -> Result<String, String> {
    let mut v = kept::read(w.common, READ);
    if open(&v) {
        return Ok(String::new());
    }
    let today = day_of(w.now);
    let mut said = String::new();
    if words(&v, "state") == ENDED {
        said = taken(w, &mut v)?;
        kept::write(w.common, READ, &v)?;
    }
    let failed = if words(&v, "day") == today {
        count(&v, "failed")
    } else {
        0
    };
    let mut next = waiting(w);
    next.truncate(BATCH);
    if failed >= TRIES || next.is_empty() {
        return Ok(said);
    }
    let at = karo_text::names::lane_dir(w.common).join("looks-read.md");
    std::fs::write(&at, page(w, &next)).map_err(|e| format!("{}: {e}", at.display()))?;
    let about: Vec<Value> = next
        .iter()
        .map(|r| json!({"task": r["task"], "rule": r["rule"], "look": r["look"]}))
        .collect();
    let more = [
        ("prompt", json!(format!("Read {} whole. It names figures to be measured, and the form of the answer. Measure them and answer in that form alone.", at.display()))),
        ("about", json!(about)),
        ("day", json!(today)),
        ("failed", json!(failed)),
        ("why", Value::Null),
    ];
    kept::write(w.common, READ, &moved(&v, ASKED, w.now, &more))?;
    Ok(format!(
        "{said}process-looks: {} change(s) whose figures an agent is to read\n",
        next.len()
    ))
}

// The answers of the agent whose asking is `v`: each figure of a change it was given settled in its look's record, and what is past its line
// or could not be read left to be filed. An agent that answered nothing leaves its changes to the next.
fn taken(w: &World, v: &mut Value) -> Result<String, String> {
    let reply = std::fs::read_to_string(words(v, "log")).unwrap_or_default();
    let given: Vec<Value> = rows(&reply).filter(Value::is_object).collect();
    let same = |a: &Value, b: &Value| ["task", "rule"].iter().all(|k| words(a, k) == words(b, k));
    let about = v["about"].as_array().cloned().unwrap_or_default();
    // a look taken since, or one settled by a pass that was cut short, is no longer this agent's
    let mut looks = waiting(w);
    looks.retain(|r| about.iter().any(|a| same(a, r) && a["look"] == r["look"]));
    if !looks.is_empty() && !given.iter().any(|a| looks.iter().any(|r| same(a, r))) {
        let failed = count(v, "failed") + 1;
        if failed == TRIES {
            keep(
                w,
                &failing(
                    &format!("figures unread {}", words(v, "day")),
                    "the agent that reads the looks' figures gives no answer",
                    &format!(
                        "{TRIES} agents asked on {} read none; the last one's output is {}, {}",
                        words(v, "day"),
                        words(v, "log"),
                        why(v)
                    ),
                ),
            )?;
            // a command's miss waits no longer for its check
            looks.retain(|r| FIGURES.iter().any(|n| unchecked(&r["figures"][n])));
            for r in &mut looks {
                for name in FIGURES {
                    if unchecked(&r["figures"][name]) {
                        r["figures"][name] = settled(w, r, name, &Value::Null)?;
                    }
                }
            }
            if !looks.is_empty() {
                write(w, &looks)?;
            }
        }
        let more = [
            ("failed", json!(failed)),
            ("failures", json!(count(v, "failures") + 1)),
        ];
        *v = moved(v, IDLE, w.now, &more);
        return Ok("process-looks: the figures an agent was to read were not read\n".to_owned());
    }
    let mut read = 0;
    for r in &mut looks {
        for name in FIGURES {
            if unread(r, name) {
                let of = |a: &&Value| same(a, r) && words(a, "figure") == name;
                let answer = given.iter().find(of).unwrap_or(&Value::Null);
                r["figures"][name] = settled(w, r, name, answer)?;
                read += 1;
            }
        }
    }
    if !looks.is_empty() {
        write(w, &looks)?;
    }
    *v = moved(v, IDLE, w.now, &[("failed", json!(0))]);
    Ok(format!(
        "process-looks: {read} figure(s) settled by an agent\n"
    ))
}

// Whether the load may stand as the reason why the figure `f` was not judged: it did move, or the power cap did, and a miss would be no damage that goes on, as for a
// figure a tool reads (`clock.rs`).
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load
fn excusable(f: &Value) -> bool {
    let load = &f["load"];
    let moved = machine_load::moved(load["times"].as_f64()).is_some();
    f["ongoing"] != true && (moved || load["cap_times"].is_number())
}

// The figure `name` of the look `r` as the answer `a` has it, filed where its miss stands.
fn settled(w: &World, r: &Value, name: &str, a: &Value) -> Result<Value, String> {
    let how = words(a, "how");
    let mut f = r["figures"][name].clone();
    let by_command = unchecked(&f);
    let was = words(&f, "stands").to_owned();
    let stands = match words(a, "stands") {
        _ if how.is_empty() => UNREAD,
        "good" => "good",
        "far" if f["ongoing"] == true => "damage",
        "missed" | "far" => "missed",
        // a 0 says nothing where what is counted had no chance to happen: neither good nor a miss
        NOTHING => NOTHING,
        CHANCE => CHANCE,
        OTHER => OTHER,
        SMALL if worth::answered(a) => SMALL,
        // let go with no evidence: the miss it was found to be
        SMALL => "missed",
        "cannottell" if excusable(&f) => "cannottell",
        _ => UNREAD,
    };
    // what a command counted stands where no agent could say otherwise
    let stands = if by_command && stands == UNREAD {
        was.clone()
    } else {
        stands.to_owned()
    };
    if by_command {
        f["checked"] = if how.is_empty() {
            json!("no answer")
        } else {
            json!(true)
        };
        f["was"] = json!(was);
        f["counted"] = a["value"].clone();
    } else {
        f["value"] = a["value"].clone();
    }
    f["stands"] = json!(stands);
    f["how"] = json!(how);
    f["read"] = json!(utc(w.now));
    if a["checks"].is_object() {
        f["checks"] = a["checks"].clone();
    }
    if a["worth"].is_object() {
        f["worth"] = a["worth"].clone();
    }
    if ["missed", "damage"].contains(&stands.as_str()) || (by_command && stands == UNREAD) {
        let look = usize::try_from(count(r, "look")).unwrap_or(0);
        w.missed(r, (look, name), &f, stands == "damage")?;
    }
    Ok(f)
}

// The figures of `looks` written into their records on `staging`, every other line as it was, and a line found too strict into its trigger.
fn write(w: &World, looks: &[Value]) -> Result<(), String> {
    let staging = karo_os::work_base::handed_in(w.tree);
    let mut files: Vec<(String, String)> = Vec::new();
    for r in looks {
        let (ident, rule) = words(r, "rule").split_once('.').unwrap_or_default();
        let path = format!("{DIR}/{ident}/{RECORDS}");
        let at = files
            .iter()
            .position(|(p, _)| *p == path)
            .unwrap_or_else(|| {
                files.push((path.clone(), w.at(staging, &path)));
                files.len() - 1
            });
        let line = |l: &str| {
            let mut own: Value = serde_json::from_str(l).unwrap_or(Value::Null);
            let this = own["look"] == r["look"]
                && words(&own, "task") == words(r, "task")
                && words(&own, "rule") == rule;
            if !this {
                return format!("{l}\n");
            }
            own["figures"] = r["figures"].clone();
            format!("{own}\n")
        };
        files[at].1 = files[at].1.lines().map(line).collect();
        let path = format!("{DIR}/{ident}/ident.json");
        let at = files.iter().position(|(p, _)| *p == path);
        let had = at.map_or_else(|| w.at(staging, &path), |i| files[i].1.clone());
        let now = worth::lines_put_right(had.clone(), r, (words(r, "task"), rule));
        if now != had {
            match at {
                Some(i) => files[i].1 = now,
                None => files.push((path, now)),
            }
        }
    }
    let names: Vec<String> = looks
        .iter()
        .map(|r| format!("{} look {}", words(r, "task"), r["look"]))
        .collect();
    let subject = format!(
        "process-looks: figures of {} read (make process-looks)",
        names.join(", ")
    );
    w.commit(&files, &subject)
}

// The title `is` with its file behind it, cut to what tells one change from another: one filed by a tool may be a page long.
fn short(is: &str) -> String {
    let (said, file) = is.rsplit_once(" (").unwrap_or((is, ""));
    if said.chars().count() <= TITLE {
        return is.to_owned();
    }
    let said: String = said.chars().take(TITLE).collect();
    format!("{said}... ({file}")
}

// What the page says of the figure `f`: its words, or what its command gave.
fn asked(f: &Value) -> String {
    if left_to_agent(f) {
        return words(f, "by_hand").to_owned();
    }
    let gave = if f["value"].is_null() {
        format!("gave no number that `{}` matches", words(f, "figure"))
    } else {
        format!("gave {} by `{}`", f["value"], words(f, "figure"))
    };
    let before = match &f["before"] {
        Value::Null => String::new(),
        b => format!("; before the change it was {b}"),
    };
    let error = match &f["error"] {
        Value::Null => String::new(),
        e => format!("; its standard error is {e}"),
    };
    let beside: Vec<&str> = f["beside"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let beside = if beside.is_empty() {
        String::new()
    } else {
        format!("; {} was to move it too", beside.join(", "))
    };
    format!(
        "CHECK IT: `make {}` {gave}, a miss being {}{before}{error}{beside}",
        words(f, "ran"),
        line(f)
    )
}

// The page of the looks `all`: what is asked, the form of the answer, and each change's figures.
fn page(w: &World, all: &[Value]) -> String {
    let mut out = format!("# Read these figures

Each change below to how this project works has landed. Before it was built it named the figures it would be judged by. Those below are of two
kinds. One that no command prints you measure as its words say, and judge by the line they give; \"the session\" in them is you. One whose
command put it past its line, or gave no number, you check by the four questions. Write, build and change nothing.

A figure past its line, of either kind, is a miss only when these four are answered, in this order; stop at the first that settles it:

1. `count`: is the count right? Look at two or three of the cases it finds: a case that the figure does not mean is not one. Where the true
   count is within the line, answer `good`.
2. `chance`: were there enough occasions since the landing, or could chance alone have put so few past the line? If it could, answer `chance`.
3. `mended`: did a later change mend it? See `Later changes to its rule` below. Where one did, judge the count since then.
4. `cause`: is it the change's doing? Where something else plainly put it there, such as an outage or another change, answer `other` and name it.
   A figure that was to fall and did not is the change's.

{}
- The repository is `{}`; its git common directory, `<git common dir>`, is `{}`, with the lane's logs in `karo-lane/`.
- Count only what happened after the change reached `develop`, at the time given. A time in the figure's words, such as \"over the last 7 days\",
  never reaches back past it: count from the landing or from that time's start, whichever is later. What came before is only what the count is
  compared with: it may stand in `how`, never in `value`. What the words count as it stands, lines of a file say, is counted as it stands now.
- A case that a build from before the change made is none of the change's: the shared tools move to a new build minutes after `develop` does, and
  took 28 once. Where a count past its line rests on cases of the first hour, look up when they moved, and leave out of `value` those a tool made
  before that, named in `how`. `~/.cache/l7r-tools/running.log` has a line a move, with its time, the commit left and the commit taken; for a time
  before its first line, find in `build.log` beside it the first `develop's <commit> is the tools' build` whose commit holds the change: they
  moved shortly before the time in the `building` line after it. Where neither log says, count the case.
- This is the only time a figure that no command prints is read, but for one you answer `small`. Judge what has come since the landing, or answer `nothing` where no occasion did.
- A change with `Later changes to its rule` below was followed by them. Where a count is past its line, look whether one of them set out to mend the
  trouble that the figure counts: read its task, for a title may not say. If one did, count from the time the last such change reached `develop`:
  that count is `value` and is judged, and `how` names the change and the count from before it. One made for something else moves nothing, and
  a case since the mend is a miss as ever.
- Give no estimate.
- Each change names its decision's card. Read it before you count: it says what the figure's words mean, such as which files are guard files. A
  commit's subject or a file's name does not say it.
- You have about 25 minutes for all of them, and what you have not answered by then is lost. Spend no more than 2 or 3 on one figure.

## Your reply

Your last message is one line of JSON for each figure and nothing else, `task`, `rule` and `figure` as they stand below:

    {{\"task\": \"S1\", \"rule\": \"SOME_DECISION.some_rule\", \"figure\": \"works\", \"stands\": \"good\", \"value\": 0, \"how\": \"<the command, or the files and what was counted in them>\"}}
    {{\"task\": \"S2\", \"rule\": \"SOME_DECISION.some_rule\", \"figure\": \"works\", \"stands\": \"missed\", \"value\": 4, \"how\": \"<...>\", \"checks\": {{\"count\": \"<a few words>\", \"chance\": \"<...>\", \"mended\": \"<...>\", \"cause\": \"<...>\"}}, \"worth\": {{\"always\": \"<...>\", \"still\": \"<...>\", \"cost\": \"<...>\", \"line\": \"<...>\"}}}}

`stands` is one of:

- `good`: on the right side of its line, or its words give no line.
- `missed`: past its line, the miss stands after the first four questions, and it is worth a task by the four after them. `how` then names a
  case or two, `checks` holds the first four answers and `worth` the others.
- `far`: worth a task as `missed` is, and at twice its line or more, at half of it or less where it must stay above, or past a line of 0.
- `small`: a miss that stands, and is not worth a task. `how`, `checks` and `worth` as for `missed`, and `line_to` in `worth` where the line is
  too strict. With one of the four answers of `worth` left out, a task is filed all the same.
- `chance`, `other`: past its line, but settled by question 2 or question 4. `how` says what shows it.
- `nothing`: no occasion for what it counts has come since the change: refusals of a check's edits, say, while no check ran. A 0 is then
  neither good nor a miss. Ask it of every 0. `how` names the log that shows the occasions, and the last one's time. Where one did come, judge the count.
- `cannottell`: a time whose load stands beside it below, where that load moved and could alone have put it on this side of its line. Not
  for one far past its line, nor one marked as ongoing damage. Also, however far it is, a time beside which TWO POWER CAPS stands: a miss where
  the cap is the lower one now, or a pass where it is the higher, since the processor ran at another speed. Times you read yourself under two
  caps are never set against each other: read both at one cap, or say `cannottell` and name the two.
- `unread`: it could not be measured. `how` says why. `value` is null.

## The figures
", worth::questions(), w.tree.display(), w.common.display());
    for r in all {
        let (task, rule) = (words(r, "task"), words(r, "rule"));
        let ident = rule.split('.').next().unwrap_or_default();
        let is = title(w, task).unwrap_or_else(|| "no task's file is of it".to_owned());
        let _ = write!(
            out,
            "\n### {task}, `{rule}`, look {}\n\nOn `develop` since {}. Its card: `{DIR}/{ident}/CLAUDE.md`. The task: {is}\n\n",
            r["look"],
            words(r, "start")
        );
        let start = karo_os::iso::parse(words(r, "start")).unwrap_or(w.now);
        let later = w.later(&w.standing(ident), r, start);
        if !later.is_empty() {
            out.push_str("Later changes to its rule:\n\n");
            for (t, o) in later {
                let is = title(w, words(&o, "task")).unwrap_or_default();
                let _ = writeln!(
                    out,
                    "- {}, on `develop` since {}: {}",
                    words(&o, "task"),
                    utc(t),
                    short(&is)
                );
            }
            out.push_str("\nIts figures:\n\n");
        }
        for name in FIGURES.into_iter().filter(|n| unread(r, n)) {
            let f = &r["figures"][name];
            let mark = if f["ongoing"] == true {
                " (ongoing damage)"
            } else {
                ""
            };
            let _ = writeln!(out, "- `{name}`{mark}: {}", asked(f));
            let load = words(&f["load"], "said");
            if !load.is_empty() {
                let _ = writeln!(out, "  - Its load: {load}");
            }
        }
    }
    out
}

// For `make process-looks COUNT=1`: the changes whose newest look has a figure nobody has judged, be it that it stands unread past [`LATE_S`]
// or that an agent could not read it within [`WEEK_S`]; the figures an agent judged; and those that had nothing to count.
pub fn counted(w: &World) -> String {
    let within =
        |r: &Value, s: f64| karo_os::iso::parse(words(r, "utc")).is_some_and(|t| w.now - t <= s);
    let late = waiting(w).iter().filter(|r| !within(r, LATE_S)).count();
    let failed = |r: &&Value| {
        within(r, WEEK_S)
            && FIGURES.iter().any(|n| {
                let f = &r["figures"][n];
                f["read"].is_string() && f["stands"] == UNREAD
            })
    };
    let failed = since(w, "").iter().filter(failed).count();
    let staging = karo_os::work_base::handed_in(w.tree);
    let files = format!("{DIR}/*/{RECORDS}");
    let all = w.git(&["grep", "-h", "-F", "\"read\":", staging, "--", &files]);
    let standing = |as_one_of: &[&str]| -> usize {
        rows(&all)
            .map(|r| {
                let own = FIGURES.iter().filter(|n| {
                    let f = &r["figures"][**n];
                    f["read"].is_string() && as_one_of.contains(&words(f, "stands"))
                });
                own.count()
            })
            .sum()
    };
    let read = standing(&["good", "missed", "damage", CHANCE, OTHER, SMALL]);
    let nothing = standing(&[NOTHING]);
    let small = standing(&[SMALL]);
    // of a command's misses, those an agent checked and those of them it let go
    let (mut checked, mut let_go) = (0, 0);
    for f in rows(&all).flat_map(|r| FIGURES.map(|n| r["figures"][n].clone())) {
        if f["checked"] == true {
            checked += 1;
            let_go += usize::from(!["missed", "damage", UNREAD].contains(&words(&f, "stands")));
        }
    }
    format!(
        "UNREAD {} READ {read} NOTHING {nothing} CHECKED {checked} LETGO {let_go} SMALL {small}",
        late + failed
    )
}

#[cfg(test)]
mod tests;
