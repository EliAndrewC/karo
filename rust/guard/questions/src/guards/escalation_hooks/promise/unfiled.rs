// A TURN ENDED ON FILINGS NOT FILED: the coordinating session's Stop is held while its tree holds commits `staging` lacks, or
// uncommitted edits and new files among those it keeps (`karo_paths::coordinator`), and no filing runs. A filing waits on nothing, yet a session tends to put it
// off, so the block names the `make file-staged` to run; `make stop-pass RULE=unfiled WHY=` (`owed::stop_pass`) passes the hold over
// the lines it named, recorded, and asks again for others. No owed item passes it: a filing waits on nothing, so `make owe` refuses one.
//
// WHAT IS UNFILED: a commit of `HEAD` whose change `staging` lacks (git's patch id, or by content, [`held`], so one replayed onto
// `staging` beside other boxes is filed), merges aside; and a changed or new file `make file-staged` would commit as the
// coordinator's, a new one by its `FILES=` ([`new_files`]). Another file's edit is an agent's draft, which the filing leaves where it stands. A TREE LEFT BEHIND: with none of
// those, a tree whose own commits `staging` holds but whose HEAD lacks `staging`'s tip - a filing that could not move it - is held
// too where uncommitted files stop its checkout (`karo_paths::behind`), naming them and the `make file-staged FILES=` that files them.
// SAID ONCE ([`said_already`]): the hold over the same lines is not said again in the session until the GM writes. A session that can
// run neither the filing nor `make stop-pass`, as at the usage cap, was told the same 21 times in 3 minutes (2026-12-30).
// A FILING THAT STOPPED ([`unfiled::stopped`]): the hold over its commits gives its reason, and for [`STOP_S`] no later Stop names them
// again, whatever else changes: the same filing would stop the same way (2027-01-01, twice in 6 minutes). Other work is held as ever, the
// reason with it, since it goes by that same filing.
// WHAT PASSES:
// - a commit a filing HELD BACK, whose directory owes its FAITHFUL or its closing: the filing keeps the tree's place in [`KEPT`]
//   (`rust/gate/crates/land_filing/src/file_staged/kept_ref.rs`), so what that ref holds has been through a filing;
// - a FILING RUNNING: a background shell of one of [`FILERS`], or of a script that makes one; a detached make of one, or the gate's own program at one,
//   standing in the tree; or another process holding the tree's commit lock ([`LOCK`]);
// - what a running AGENT THAT COMMITS THERE ([`AGENTS`]) writes, its own to file at its end ([`Agent::owns`]): its feature's
//   directory, the records and saved measurements - never the coordinator's own work beside it;
// - what was made since a HELPER OF THE DESK now at work began ([`unfiled::helper_since`]), which files as it goes: 30 minutes at most, and held
//   at the first Stop after its end. The session is told of it at its next call, and again as more is made, since work of its own may stand among it.
// The coordinator's tree is the layout's, judged wherever in the repository the session stands as its turn ends (a `cd` switches
// nothing off), in the develop branch layout and while filings go to `staging`.

use std::path::Path;

use karo_text::regex::Lazy;
use serde_json::Value;

use super::super::gm_wrote_at;
use super::{carried, get, holds, re, read_state, short, write_fields, Hit, Turn};
use karo_base::listed;
use karo_base::make;
use karo_base::state::field;
use karo_check_rounds::checks::git_stdout;
use karo_hooks::protocol::Event;
use karo_lane::quiet_job::untold;
use karo_lane::unfiled;
use karo_lane_facts::builder_brief::live::prompt;
use karo_os::log;
use karo_os::session::Session;
use karo_os::sha1;
use karo_os::tool;
use karo_paths::behind;
use karo_paths::coordinator;
use karo_records::features::spec_dir;
use karo_text::layout::{Layout, Shape};

// The escalation state's field of the hold last said ([`said_already`]).
const SAID: &str = "unfiled_said";
// The state's fields of the helpers' work the session was last told of, by its lines, and of the stopped filing last said, by its start and
// when it was said.
const HELPER: &str = "unfiled_helper";
const STOP: &str = "unfiled_stop";
// How long a stopped filing said once is not said again: whoever has it has had its time by then, and the hold stands as for any work.
// PROCESS: GUESS
const STOP_S: f64 = 3600.0;
// The make targets that file the tree onto `staging`.
const FILERS: [&str; 4] = ["file-staged", "task-add", "task-withdraw", "tick"];
// The agents that edit and commit in the coordinator's tree, each filing at its end.
const AGENTS: [&str; 2] = ["spec-cycle", "spec-amend"];
// The tree's place beside a filing that held a directory back (`land_filing`'s `kept_ref::REF`), and the tree's commit lock
// (`reviews`' `clone_lock::NAME`): written out here because the guard reaches neither crate.
const KEPT: &str = "refs/worktree/karo-file-staged-kept";
const LOCK: &str = "karo-clone-commit.lock";

// Whether a listed background task is a shell that files the tree.
fn files(task: &Value) -> bool {
    let command = field(task, "command");
    let run = make::targets(command);
    FILERS.iter().any(|t| run.contains(*t)) || carried::scripted(command, &FILERS)
}

// A running agent that commits in the tree: its feature's directory name up to the number's dash (`494-`).
struct Agent {
    feature: Option<String>,
}

// The feature an agent works: the number its description opens with, else the first its prompt names (`FEATURE=496`, `specs/496-`).
static FEATURE: Lazy = Lazy::new(
    |t| t.contains(char::is_numeric),
    || {
        let (from, to) = (r"(?i)(?:^\s*|\b", r"|\bfeature[ =:]+)(\d{3})\b");
        re(&[from, spec_dir::PATTERN, to].concat())
    },
);

impl Agent {
    // The listed background task `task` as one of [`AGENTS`], none where it is no such agent: its kind, description and prompt
    // read in its entry and beside the session's `transcript`.
    fn of(task: &Value, transcript: &str) -> Option<Self> {
        let at = Path::new(transcript).with_extension("").join("subagents");
        let file = |end: &str| at.join(format!("agent-{}{end}", field(task, "id")));
        let meta = std::fs::read_to_string(file(".meta.json")).unwrap_or_default();
        let meta: Value = serde_json::from_str(&meta).unwrap_or_default();
        let is = |a: &str| field(task, "agent_type") == a || field(&meta, "agentType") == a;
        AGENTS.into_iter().find(|a| is(a))?;
        let prompt = prompt(&file(".jsonl"));
        let brief = format!("{}\n{prompt}", field(&meta, "description"));
        let found = FEATURE.captures(&brief);
        let number = found.and_then(|c| c.get(1).map(|m| m.as_str().to_owned()));
        let feature = number.map(|n| format!("{n}-"));
        Some(Self { feature })
    }

    // Whether `path` is this agent's own to write and file.
    fn owns(&self, path: &str) -> bool {
        let within = spec_dir::feature_of(path);
        let own = |f: &String| within.is_some_and(|(name, _)| name.starts_with(f));
        self.feature.as_ref().is_some_and(own)
            || karo_text::logs_dir::holds(path)
            || karo_text::measurements::unit(path).is_some()
    }
}

// Whether another process holds `tree`'s commit lock; one that cannot be asked is held by none.
fn locked(tree: &Path) -> bool {
    let own = git_stdout(tree, &["rev-parse", "--absolute-git-dir"]);
    let taken = tool::flock_within(&Path::new(&own).join(LOCK), 0.0);
    if let Ok(Some(asked)) = &taken {
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor
        let _ = tool::flock(asked, "-u");
    }
    matches!(taken, Ok(None))
}

// An unfiled commit or file: its line, when it was made, and the commit's id, "" for a file.
struct Open {
    line: String,
    at: f64,
    sha: String,
}

// The changed file `path` of `tree`, made when it was last written; a removed one when the nearest folder left above it was.
fn of_file(tree: &Path, path: &str) -> Open {
    let at = tree.join(path);
    let there = at.ancestors().find_map(|p| p.symlink_metadata().ok());
    let wrote = there.and_then(|m| m.modified().ok());
    let since = wrote.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    Open {
        line: format!("  {path}"),
        at: since.map_or(0.0, |d| d.as_secs_f64()),
        sha: String::new(),
    }
}

// The commits of `tree`'s HEAD whose change `staging` lacks, newest first, those [`KEPT`] holds left out, and those whose every
// path one of `agents` owns.
fn commits(tree: &Path, agents: &[Agent]) -> Vec<Open> {
    let out = git_stdout(
        tree,
        &[
            "log",
            "--no-merges",
            "--cherry-pick",
            "--right-only",
            "--name-only",
            "--format=%x00%ct %h %s",
            karo_project::text("refs/heads/{branches.staging}...HEAD"),
        ],
    );
    // [`KEPT`]'s are taken out after the patch ids are compared: excluded in that walk, they would take `staging`'s copy of a
    // commit with them, and HEAD's would read as unfiled (S3540)
    let kept = git_stdout(tree, &["rev-parse", "--verify", "-q", KEPT]);
    let past_kept = (!kept.is_empty())
        .then(|| git_stdout(tree, &["log", "--format=%h", "HEAD", &format!("^{kept}")]));
    out.split('\0')
        .filter_map(|one| one.split_once('\n'))
        .filter_map(|(head, paths)| {
            let (at, subject) = head.split_once(' ')?;
            let mut each = paths.lines().filter(|p| !p.is_empty());
            let sha = subject.split_whitespace().next().unwrap_or_default();
            let filed = past_kept
                .as_ref()
                .is_some_and(|past| !past.lines().any(|p| p == sha));
            let open = !filed && !each.all(|p| owned(agents, p)) && !held::held(tree, sha);
            open.then(|| Open {
                line: format!("  {}", short(subject)),
                at: at.parse().unwrap_or_default(),
                sha: sha.to_owned(),
            })
        })
        .collect()
}

// Whether `path` is one of `agents`' own to write and file.
fn owned(agents: &[Agent], path: &str) -> bool {
    agents.iter().any(|a| a.owns(path))
}

// The tracked files of `tree` changed since its HEAD that the coordinator keeps, but those one of `agents` owns. Git is asked of the
// paths they can stand at alone: over the whole tree it looks at every file, 42,847 on 2026-12-26, 1.4 s where the machine had dropped
// them from its memory, against some 2,700 files here.
fn edits(tree: &Path, agents: &[Agent]) -> Vec<String> {
    let mut args = vec!["diff", "--no-renames", "--name-only", "HEAD", "--"];
    args.extend(coordinator::PATHSPECS);
    let out = git_stdout(tree, &args);
    out.lines()
        .filter(|p| coordinator::kept_path(p) && !owned(agents, p))
        .map(str::to_owned)
        .collect()
}

// The files of `tree` git does not track yet that the coordinator keeps, a new task's above all, but those one of `agents` owns: a diff
// names tracked files alone, so [`edits`] never lists one. A file of a feature HEAD does not hold is left out, since it may be the
// draft of a feature still being written, which a filing leaves for the same reason (`land_filing`'s `new_kept`).
fn new_files(tree: &Path, agents: &[Agent]) -> Vec<String> {
    let mut found = karo_base::untracked::under(tree, &[]);
    found.retain(|p| coordinator::kept_path(p) && !owned(agents, p));
    if found.iter().any(|p| spec_dir::feature_of(p).is_some()) {
        let held = spec_dir::all_at(tree, "HEAD");
        let of_held = |p: &String| held.iter().any(|f| Path::new(p).starts_with(f));
        found.retain(|p| spec_dir::feature_of(p).is_none() || of_held(p));
    }
    found
}

// A tree left behind `staging` (the module's doc): where `staging`'s tip is not under HEAD, HEAD has commits `staging` lacks by
// ancestry, and no filing held a directory back ([`KEPT`]), the line naming the uncommitted files that stop its checkout and the
// command that files them; none where no file stops it (the next filing moves it) or every one is a running agent's own.
fn left_behind(tree: &Path, agents: &[Agent]) -> Option<(String, String)> {
    let staging = karo_project::text("refs/heads/{branches.staging}");
    let ask = |args: &[&str]| git_stdout(tree, args);
    if !ask(&["rev-parse", "--verify", "-q", KEPT]).is_empty()
        || ask(&["rev-parse", "--verify", "-q", staging]).is_empty()
        || ask(&["rev-list", "--count", &format!("{staging}..HEAD")]) == "0"
        || ask(&["rev-list", "--count", &format!("HEAD..{staging}")]) == "0"
    {
        return None;
    }
    let stopping = behind::stopping(tree, staging);
    if stopping.iter().all(|p| owned(agents, p)) {
        return None;
    }
    let line = format!(
        "  the tree is behind staging and these uncommitted files stop its move onto staging's tip: {}",
        stopping.join(", ")
    );
    Some((line, behind::command(&stopping)))
}

// Whether the hold over `line` was said already in this session since the GM last wrote; where it was not, it is marked as said now.
// Whatever stops the session from filing, the words tell it nothing new until the lines change or the GM writes.
// PROCESS: COORDINATOR_KEPT_AWAKE.wait_for_conditions
fn said_already(line: &str, event: &Event, clone: &Path) -> bool {
    let of = |k: &str| field(&event.input, k);
    let gm = gm_wrote_at(of("transcript_path"));
    let key = sha1::hex(format!("{}\n{gm}\n{line}", of("session_id")).as_bytes());
    let said = get(&read_state(clone), SAID) == key;
    if !said {
        write_fields(clone, &[(SAID, key)]);
    }
    said
}

// Has the session told that `theirs` is left to the helper at work, once for the same lines: what it makes itself after the first saying is
// told too.
fn left_to_helper(theirs: &[String], clone: &Path, common: &Path) {
    let key = sha1::hex(theirs.join("\n").as_bytes());
    if theirs.is_empty() || get(&read_state(clone), HELPER) == key {
        return;
    }
    write_fields(clone, &[(HELPER, key)]);
    let shown = listed::capped_kept(theirs, "  ", common);
    untold::tell(common, "unfiled", &format!("left to a helper of the desk at work in the coordinator's tree, which files what it makes:\n{shown}\nOnly where one of these is your own: file it now. What is left at the helper's end holds your Stop"));
}

// Of `open`, the commits that the stopped filing `stop` was to file, each's id; none where there was none.
fn tried(tree: &Path, open: &[Open], stop: Option<&unfiled::Stopped>) -> Vec<String> {
    let Some(stop) = stop.filter(|_| open.iter().any(|o| !o.sha.is_empty())) else {
        return Vec::new();
    };
    let staging = karo_project::text("^refs/heads/{branches.staging}");
    let all = git_stdout(tree, &["log", "--format=%h", staging, &stop.head]);
    let has = |o: &&Open| all.lines().any(|sha| sha == o.sha);
    open.iter().filter(has).map(|o| o.sha.clone()).collect()
}

// Whether the stopped filing `stop` was said within [`STOP_S`] of `now`.
fn stop_said(stop: &unfiled::Stopped, clone: &Path, now: f64) -> bool {
    let said = get(&read_state(clone), STOP);
    let at = said.strip_prefix(&format!("{} ", stop.since));
    at.and_then(|t| t.parse::<f64>().ok())
        .is_some_and(|t| now - t < STOP_S)
}

// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the owed and under-way rules).
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
pub(crate) fn rule(
    _: &[Hit],
    _: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let layout = Layout::of(clone)?;
    if layout.shape() != Shape::Layout {
        return None;
    }
    let tree = layout.coordinator();
    let input = &event.input;
    let listed = input.get("background_tasks").and_then(Value::as_array);
    let tasks: Vec<&Value> = listed.into_iter().flatten().collect();
    if tasks.iter().any(|t| files(t)) {
        return None;
    }
    // a filing the session sends runs as a quiet job, which shows no make while it waits its turn or between two of them; asked
    // before any git run, since it is a look at the processes alone
    let proc = carried::proc();
    if karo_lane::quiet_job::running(layout.common(), &proc)
        || carried::makes(&proc, &tree, &FILERS)
        || carried::shells(&proc, field(input, "session_id"))
            .iter()
            .any(|text| carried::runs(text, &FILERS))
    {
        return None;
    }
    let transcript = field(input, "transcript_path");
    let each = tasks.iter().filter_map(|t| Agent::of(t, transcript));
    let agents: Vec<Agent> = each.collect();
    let now = karo_os::iso::now();
    let helper = unfiled::helper_since(layout.common(), &proc, now);
    let mut theirs: Vec<String> = Vec::new();
    let mut ours = |o: &Open| {
        let left = helper.is_some_and(|t| o.at >= t);
        theirs.extend(left.then(|| o.line.clone()));
        !left
    };
    let mut open = commits(&tree, &agents);
    open.retain(&mut ours);
    let (mut edits, mut new) = (edits(&tree, &agents), new_files(&tree, &agents));
    for files in [&mut edits, &mut new] {
        files.retain(|p| ours(&of_file(&tree, p)));
    }
    left_to_helper(&theirs, clone, layout.common());
    let passed =
        |lines: &str, by: &str| log::fire("unfiled", "permitted", lines, by, input, session);
    if !theirs.is_empty() {
        passed(&theirs.join(";"), "helper");
    }
    let own = git_stdout(&tree, &["rev-parse", "--absolute-git-dir"]);
    let stop = unfiled::stopped(Path::new(&own));
    let tried = tried(&tree, &open, stop.as_ref());
    let said = stop.as_ref().is_some_and(|s| stop_said(s, clone, now));
    if said {
        open.retain(|o| !tried.contains(&o.sha));
        if !tried.is_empty() {
            passed(&tried.join(";"), "stop-said");
        }
    }
    let mut open: Vec<String> = open.into_iter().map(|o| o.line).collect();
    let mut command = if edits.is_empty() && new.is_empty() {
        "make file-staged COMMITTED=1".to_owned()
    } else {
        // a filing takes a new file under `specs/` only where it is named
        let make = if new.is_empty() {
            "make file-staged MSG=\"<subject>\"".to_owned()
        } else {
            behind::command(&new)
        };
        format!("{make} (it commits the files listed, then files every commit)")
    };
    open.extend(edits.iter().chain(&new).map(|p| format!("  {p}")));
    if open.is_empty() && theirs.is_empty() && !(said && !tried.is_empty()) {
        if let Some((line, moves)) = left_behind(&tree, &agents) {
            open.push(line);
            command = moves;
        }
    }
    if open.is_empty() || locked(&tree) {
        return None;
    }
    let shown = listed::capped_kept(&open, "  ", layout.common());
    let hit = Hit {
        rule: "unfiled",
        phrase: String::new(),
        line: open.join(";"),
        said: shown.clone(),
    };
    if !holds("unfiled", &[&hit], event, session, clone) {
        return None;
    }
    if said_already(&hit.line, event, clone) {
        passed(&hit.line, "said-once");
        return None;
    }
    log::fire("unfiled", "blocked", &hit.line, "unfiled", input, session);
    // whatever is left to file goes by the filing that stopped, so its reason is given at every hold till one goes well
    let run = match stop {
        Some(stop) => {
            if !said {
                write_fields(clone, &[(STOP, format!("{} {now}", stop.since))]);
            }
            format!("The last filing stopped: {}\nAny filing here stops so again until that is mended. Where an owed item or a helper has the mend (make owed), leave it; else mend it, then: {command}", stop.why)
        }
        None => format!("Run it now, without waiting for any check or gate: {command}"),
    };
    Some(format!("FILINGS NOT FILED: no filing runs, and the coordinator's tree holds work of yours to file:\n{shown}\n{run}\nMust it stay? make stop-pass RULE=unfiled WHY=\"<2+ words, under 100 characters>\", nothing of it in the message."))
}

mod held;

#[cfg(test)]
mod tests;
