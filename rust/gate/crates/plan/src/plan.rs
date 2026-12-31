// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`
//
// A plan's decisions are reviewed before its tasks are ticked. A plan is written after the spec's verdict, so without a review of its own a
// plan decision that narrows the spec would reach ticked tasks and main unchecked; and every exception takes an independent check
// (`docs/process/feature-work/part-1.md`). So `make tick` asks this before it ticks, and the push asks it over the features its delta
// touches. Both take `PLAN_REVIEW_OK="<reason>"`.
//
// Where each rule is held: `PLAN_REVIEWED_BEFORE_TICK.tick_held` and `PLAN_REVIEWED_BEFORE_TICK.escape_when_held` ([`tick_gate_in`]),
// `PLAN_REVIEWED_BEFORE_TICK.push_held` (`push`, for `scripts/gates/plan-gate.sh`), `PLAN_REVIEWED_BEFORE_TICK.tick_scope` and
// `PLAN_REVIEWED_BEFORE_TICK.push_scope` (`status::scope::cited_scope`, `status::scope::push_scope`),
// `PLAN_REVIEWED_BEFORE_TICK.blocks_judged` (`status`), `PLAN_REVIEWED_BEFORE_TICK.reviewer_records` (`record`) and
// `PLAN_REVIEWED_BEFORE_TICK.builder_tier` ([`tier_review_owed`]).
//
// `make tick` and `make task-start` ask it in process (`karo-gate tick`, `karo-gate task-start`, the task gate's crate).

mod approach;
pub use approach::tooling_line;
mod bundle;
pub mod checklist;
mod cited_rules;
pub use cited_rules::unanswered as cited_rules_unanswered;
mod decide;
pub use decide::LINT_REFUSED;
use decide::{decide, plan_delta, slim};
mod defer;
mod elsewhere;
pub mod filed;
pub mod folded;
pub mod hand_fix;
pub mod histories;
mod history;
mod inside;
pub use inside::{
    box_suffix, builds, built_inside, built_inside_box, carried, standalone_builds, Host,
};
mod lint;
mod list_parts;
pub use lint::red_exit_unrouted;
mod members;
mod once;
pub use once::held_reads;
mod procedure;
pub mod questions;
mod record;
pub mod rule;
mod rule_first;
pub mod rule_history;
pub use rule_first::alone::{answers_now as rule_answers, owed as rule_unjudged};
pub use {
    bundle::rounds_of,
    record::{feature_task, task_ids, Accepted},
};
pub mod read_by_another;
mod request;
mod second;
pub use second::owed as second_read_owed;
mod sections;
mod show;
mod small;
pub mod speed_aims;
pub use show::{decision, decision_in, heading, headings_in, task_section};
mod split;
mod status;
mod task;
pub mod template;
mod tier;
pub use tier::{tier_review_owed, tier_review_owed_for};
mod verbs;
use verbs::{approach_verb, door, record_verb};

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use karo_base::{escape, sha256};
use karo_os::log::{civil, write as log_write, Entry};
use karo_records::features::review_record;
use serde_json::{json, Value};

pub use history::blobs;
use history::History;
use members::{bundle_members, bundle_refusal};
pub use procedure::{
    gate_in as procedure_gate_in, procedure_of, AS as PROCEDURE_ROW, HAND_IN_MARK,
};
use record::Stop;
use sections::{blocks, digest, task_sections};
use status::owed;
pub use status::{unwritten, Shared};
use task::resolve;
pub use task::{newly_held, standalone_held, touched_features, unreviewed};

pub use karo_gate_core::plan::*;

const BUNDLES: &str = "/tmp/karo-check";

fn clock() -> (i64, u32, u32, u64, u64, u64) {
    civil(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
}

pub(super) fn today() -> String {
    let (y, m, d, ..) = clock();
    format!("{y:04}-{m:02}-{d:02}")
}

pub(super) fn now_utc() -> String {
    let (y, mo, d, h, mi, s) = clock();
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn reply(stdout: String, stderr: String, code: i32) -> crate::Reply {
    crate::Reply {
        stdout,
        stderr,
        code,
    }
}

fn said(text: impl Into<String>) -> crate::Reply {
    reply(text.into(), String::new(), 0)
}

fn fail(text: impl Into<String>, code: i32) -> crate::Reply {
    reply(String::new(), text.into(), code)
}

// One entry in the guard census.
fn guard_log(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = log_write(&Entry {
        guard: "plan-gate",
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

// What the plan gate held when an escape was honored, as its record carries it: each feature, its rule and the blocks listed (their
// headings; none where the plan or its record is missing).
fn held_row(feature: &str, rule: &str, blocks: &[String]) -> Value {
    json!({"feature": feature, "rule": rule, "blocks": blocks})
}

// The reason is kept in the run records' store (`karo_records::records`, the clone's `karo-records/bypass-log/`), which `make audit` lists
// and `scripts/state-sync.sh` carries; a tree with no git directory records nothing. `held` is what the plan gate listed where
// `PLAN_REVIEW_OK` was honored ([`held_row`]): the reason is the session's wording, often a standing one carried from push to push that
// names a cause the gate never had, so a reader classifies an escape by `held`. `task` is the task a tick asked for (none at a push, which
// asks no one task): the place names only the feature, so without it `make audit` could not count a tick's escapes by the task that owned
// what was held.
fn bypass_record(root: &Path, place: &str, why: &str, held: Option<Value>, task: Option<&str>) {
    if !karo_check_rounds::checks::common_dir(root).is_dir() {
        return;
    }
    let (y, mo, d, h, mi, s) = clock();
    let dir = karo_records::records::log_dir(root, karo_records::records::BYPASS)
        .join(format!("{y:04}-{mo:02}"));
    let _ = std::fs::create_dir_all(&dir);
    let commit = git_line(root, &["rev-parse", "--short", "HEAD"]);
    let mut entry = json!({"utc": now_utc(), "target": format!("plan-gate {place}"), "commit": commit, "why": why});
    if let Some(held) = held {
        entry["held"] = held;
    }
    if let Some(task) = task {
        entry["task"] = json!(task);
    }
    let mut out = Vec::new();
    let mut writer = serde_json::Serializer::with_formatter(
        &mut out,
        serde_json::ser::PrettyFormatter::with_indent(b"  "),
    );
    let _ = serde::Serialize::serialize(&entry, &mut writer);
    let name = format!(
        "{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z-{}.json",
        &sha256::hex(why.as_bytes())[..6]
    );
    let _ = std::fs::write(
        dir.join(name),
        String::from_utf8_lossy(&out).into_owned() + "\n",
    );
}

// Whether `make tick` may tick `task`, and what to print. The plan is judged for the task's own section and what it cites
// ([`status::tick_held`]). Where the gate holds something and `escaped` is a reason, the bypass is recorded with what was held; where it
// holds nothing, an escape is told to go.
#[must_use]
pub fn tick_gate(
    spec_dir: &Path,
    root: &Path,
    escaped: Option<&str>,
    task: &str,
) -> (bool, String) {
    tick_gate_in(spec_dir, root, escaped, task, None)
}

// [`tick_gate`], the plan's task-free reading kept in `shared` for every task asked through it, so that a landing's first pass reads its
// feature's plan once, not once a task; what each task is told, and what the gate logs and records for it, is the same either way.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.escape_when_held`
#[must_use]
pub fn tick_gate_in(
    spec_dir: &Path,
    root: &Path,
    escaped: Option<&str>,
    task: &str,
    shared: Option<&Shared>,
) -> (bool, String) {
    let Some((rule, reason, blocks)) = status::tick_held(spec_dir, &[task], shared) else {
        // An escape the gate has nothing to honor is dropped, never recorded: the tick proceeds on the gate's own answer, so no reason is
        // asked of it and nothing is written to the guard log or the bypass records.
        let dropped = escaped.filter(|e| !e.is_empty());
        let said = dropped.map_or("", |_| {
            "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK"
        });
        return (true, said.to_owned());
    };
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let Some(why) = escaped.filter(|e| !e.is_empty()) else {
        guard_log("blocked", &format!("{name}: {reason}"), rule);
        return (false, format!("tick: refused - {name}'s plan decisions have no current CLEAR review (feature 243).\n  {reason}\n  A case that is genuinely exempt: PLAN_REVIEW_OK=\"<reason>\", which is recorded."));
    };
    if !escape::enough(why.trim()) {
        guard_log("blocked", why, "PLAN_REVIEW_OK-no-reason");
        return (false, "tick: PLAN_REVIEW_OK needs a REASON, not just a value - two words and eight characters.".to_owned());
    }
    // ESCAPE RECORDED HERE: PLAN_REVIEW_OK as tick
    guard_log("escaped", &format!("{name}: {why}"), "plan-review-ok");
    let held = json!([held_row(&task::home_of(spec_dir), rule, &blocks)]);
    bypass_record(root, &format!("tick {name}"), why, Some(held), Some(task));
    (
        true,
        format!("tick: plan gate BYPASSED - {why} (recorded in the bypass records - `make audit` lists them)"),
    )
}

fn stop_reply(prefix: &str, stop: Stop) -> crate::Reply {
    match stop {
        Stop::Declined(why) => fail(format!("{prefix}: {why}\n"), 2),
        Stop::Refused(why) => fail(format!("{prefix}: refused - {why}\n"), 1),
    }
}

// Where a verb's spec directory is, or the refusal saying it is not exactly one.
fn dir_of(feature: &str, root: &Path, prefix: &str) -> Result<PathBuf, crate::Reply> {
    resolve(feature, root)
        .ok_or_else(|| fail(format!("{prefix}: no single feature {feature}\n"), 2))
}

fn parse_file(path: &str) -> Result<Value, Stop> {
    let text = std::fs::read_to_string(path).map_err(|e| Stop::Refused(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| Stop::Refused(e.to_string()))
}

// The cohort's trigger for part B of the active task (`approach::owe_in_flight`).
#[must_use]
pub fn owe_in_flight(root: &Path, trigger: &str, part: &str) -> Option<String> {
    approach::owe_in_flight(root, trigger, part, None)
}

// Why `make tick` may not tick `task` for its approach, or None: `host` the task whose section it is built inside, whose Approach answers
// for it; `part_a` false where no section is owed, so that only what a trigger owes is asked.
// PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick
// PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
#[must_use]
pub fn approach_refusal(
    spec_dir: &Path,
    root: &Path,
    task: &str,
    host: Option<&str>,
    part_a: bool,
) -> Option<String> {
    approach::refusal_of(spec_dir, root, task, host, part_a)
}

// What the tick asks of a change's size: whether its hand-in is a small change, and the code lines of a tree's work and of one commit.
pub use small::{
    code_lines, commit_lines, not_small, reviewed_from, size_note, small_change, tree_lines,
};

// The plan's finished sections moved to plan-done.md; the task ids moved.
#[must_use]
pub fn archive_finished(dir: &Path) -> Vec<String> {
    task::archive(dir, None)
}

// What the tick's wording check asks of a section, and of its filing checklist.
pub use checklist::{
    answered as checklist_answered, beside_code, code_among, lands_code, says_small_change,
};
pub use sections::wording_only as section_wording_only;
pub use status::section_blocked;

// What a push over `range` holds at the review tier in force, as the bypass record carries it ([`held_row`]): the push verb's own choice -
// at `builder` [`task::push_held`]'s rows with their blocks, past it the tier review's rows for the lane's `batch`
// ([`tier_review_owed_for`]), none of a block. Read from `push_held` at every tier, an honored `PLAN_REVIEW_OK` would be recorded against
// holds the gate never applied, and `make audit` would list the wrong ones.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
fn push_holds(root: &Path, range: &str, batch: Option<&str>) -> Vec<Value> {
    let tier = karo_lane_facts::knobs::review_tier_at(root);
    if tier.at_builder() {
        return task::push_held(root, range, "HEAD")
            .iter()
            .map(|(feature, rule, _, blocks)| held_row(feature, rule, blocks))
            .collect();
    }
    tier_review_owed_for(root, tier, batch)
        .iter()
        .map(|(row, rule, _)| held_row(row, rule, &[]))
        .collect()
}

// The usage line `answer` gives for words it does not take, the three verbs `karo_gate_plan_procedure` answers above it among them.
pub(super) const USAGE: &str = "usage: karo-gate plan owed <dir> | push [range] | record | record-task | record-task-second | record-rule | record-blocks | hand-fix keep <commit> <answers> | hand-fix keep-landed <commit> | hand-fix bundle <commit> | hand-fix record <commit> <json> --as <who> | delta | archive | slim | decide | decided | section-sha | split <feature> | plan-split <feature> | section <feature> <task[,task]> [--cited] [--lists[=<part>]] (or a heading's opening text in place of the tasks) | arbiter-accept | approach | door | procedure-close <feature> <task> <format> <triage> [<ruled trigger>] | procedure-take <feature> <task> | procedure-sort <ident> <verdict> <new> | procedure-apply <ident> <verdict> | shape <feature> [end] | cited-rules [<landed tasks>]\n";

#[expect(
    clippy::too_many_lines,
    reason = "one arm a verb, each delegating; it stood at the limit before 451 T501 added `section`"
)]
fn answer(
    words: &[String],
    root: &Path,
    out_root: &Path,
    stdin: &mut dyn Read,
    env: defer::Env<'_>,
) -> crate::Reply {
    let verb = words.first().map_or("", String::as_str);
    let n = words.len();
    match (verb, n) {
        ("door", _) => door(&words[1..]),
        ("approach", _) => approach_verb(&words[1..], root, env),
        ("arbiter-accept", 3) => match dir_of(&words[1], root, "arbiter-accept") {
            Err(r) => r,
            Ok(dir) => match record::arbiter_accept(&dir, &words[2], None) {
                Ok(named) => said(format!(
                    "arbiter-accept: {} block(s) of {}'s plan recorded CLEAR on {}\n{}",
                    named.blocks.len(),
                    dir.file_name().unwrap_or_default().to_string_lossy(),
                    words[2],
                    named.rules_said()
                )),
                Err(stop) => stop_reply("arbiter-accept", stop),
            },
        },
        ("decided", 4) => {
            let why = task::task_refusal(Path::new(&words[1]), &words[2], &words[3]);
            reply(
                if why.is_empty() {
                    why.clone()
                } else {
                    format!("{why}\n")
                },
                String::new(),
                i32::from(!why.is_empty()),
            )
        }
        ("decided", 1 | 2) => {
            let why = task::decision_refusal(Path::new(words.get(1).map_or(".", String::as_str)));
            reply(
                if why.is_empty() {
                    why.clone()
                } else {
                    format!("{why}\n")
                },
                String::new(),
                i32::from(!why.is_empty()),
            )
        }
        // Each file is read once a call: decide writes none of the files it reads - its bundle goes under the bundles root, its escape to
        // the guard log.
        ("decide" | "section-sha", 3) => once::held(|| decide(words, root, out_root, env)),
        ("record" | "record-blocks", 5) if words[3] == "--as" => record_verb(words, root),
        ("record-task" | "record-task-second" | "record-rule" | "record-second", 6)
            if words[4] == "--as" =>
        {
            record_verb(words, root)
        }
        ("section", 3..=5) => show::cli(words, root),
        // A request.md past the md-size bar is cut into request/ parts, whole dated sections each.
        ("request-split", 2) => {
            let Some(dir) = resolve(&words[1], root).filter(|d| d.join("request.md").is_file())
            else {
                return fail(
                    format!(
                        "request-split: no single feature {} with a request.md\n",
                        words[1]
                    ),
                    2,
                );
            };
            split::request(&dir)
        }
        // The open plan's roll-over: a plan.md past the md-size bar has its oldest open sections moved into plan/ parts.
        ("plan-split", 2) => {
            let Some(dir) = resolve(&words[1], root).filter(|d| d.join("plan.md").is_file()) else {
                return fail(
                    format!(
                        "plan-split: no single feature {} with a plan.md\n",
                        words[1]
                    ),
                    2,
                );
            };
            split::open_plan(&dir)
        }
        ("slim" | "archive" | "delta" | "split", 2) => {
            let Some(dir) =
                resolve(&words[1], root).filter(|d| karo_records::features::spec_dir::has_plan(d))
            else {
                return fail(
                    format!("{verb}: no single feature {} with a plan.md\n", words[1]),
                    2,
                );
            };
            match verb {
                "slim" => slim(&dir),
                // The feature's finished records - plan-done.md, tasks-done.md, the plan review's closed entries and the report - cut into
                // parts under archive/, plan.md's finished sections moved out first. It can be run again: a flat tail written since is
                // folded in after the parts.
                "split" => split::split(&dir),
                "archive" => {
                    let ids = task::archive(&dir, None);
                    let list = if ids.is_empty() {
                        "none finished".to_owned()
                    } else {
                        ids.join(", ")
                    };
                    let name = dir.file_name().unwrap_or_default().to_string_lossy();
                    // Folded into parts and staged, as the tick does both.
                    // PROCESS: PLAN_READ_BY_SECTION.cut_when
                    if let Err(why) = karo_records::features::archive::fold(&dir, false)
                        .and_then(|_| karo_records::features::archive::stage(&dir))
                    {
                        return fail(format!("plan-archive: {why}\n"), 1);
                    }
                    said(format!(
                        "plan-archive: {} task section(s) moved to {name}/plan-done.md: {list}\n",
                        ids.len()
                    ))
                }
                // Each file is read once a call: plan-delta writes none of the files it reads.
                _ => once::held(|| plan_delta(&dir, out_root, env)),
            }
        }
        ("owed", 2) => match owed(Path::new(&words[1])) {
            Some((rule, reason)) => reply(format!("{rule}\t{reason}\n"), String::new(), 1),
            None => said(""),
        },
        ("push", 1 | 2) => {
            // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
            let range = words
                .get(1)
                .cloned()
                .unwrap_or_else(|| karo_gate_core::delta_base::range(root));
            // The builder's plan reviews, or past its tier the tier's review and the procedure close-outs.
            let found = procedure::push_rows(root, &range);
            let lines: Vec<String> = found
                .iter()
                .map(|(f, rule, reason)| format!("{f}\t{rule}\t{reason}\n"))
                .collect();
            let lines = lines.concat();
            reply(lines, String::new(), i32::from(!found.is_empty()))
        }
        _ => hand_fix::cli(words, root, out_root)
            .or_else(|| speed_aims::cli(words, root))
            .or_else(|| questions::shape::cli(words, root))
            .or_else(|| cited_rules::cli(words, root))
            .unwrap_or_else(|| fail(USAGE, 2)),
    }
}

// Whether `task` of `spec_dir` runs a procedure that replaces the plan review, its close-out recorded or not: the hand-in, the tick and the
// tier's batched review leave such a task out (the builder-stop guard reads the same for itself, in `builder_stop_hooks.rs`).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
#[must_use]
pub fn replaces_plan_review(spec_dir: &Path, task: &str) -> bool {
    procedure::replaces_review(spec_dir, task)
}

// The active task's feature directory, which the claims carry asks for.
#[must_use]
pub fn active_feature(root: &Path) -> Option<PathBuf> {
    task::active_task(root).0
}

// A spec directory from a feature's number or name.
#[must_use]
pub fn resolve_feature(feature: &str, root: &Path) -> Option<PathBuf> {
    resolve(feature, root)
}

// [`approach_ruled`] for a ruling filed in `home`: a red gate's that names its landing's `tasks` owes part B in `home` by those of them
// still open, never by the clone's active task; any other as [`approach_ruled`].
#[must_use]
pub fn approach_ruled_for(
    root: &Path,
    trigger: &str,
    home: &Path,
    tasks: &[String],
) -> Option<String> {
    approach::ruled_for(root, trigger, home, tasks, None)
}

#[must_use]
pub fn approach_ruled(root: &Path, trigger: &str) -> Option<String> {
    approach::ruled(root, trigger, None)
}

// The round arbiter's accept as the plan's verdict: the blocks recorded CLEAR, for `karo-gate arbiter`, which has just written the ruling
// this reads.
#[must_use]
pub fn arbiter_accept_listed(dir: &Path, trigger: &str) -> Accepted {
    record::arbiter_accept(dir, trigger, None).unwrap_or_default()
}

// [`record::nit::arbiter_nit`], for `karo-gate arbiter nit`.
//
// # Errors
// A section that holds more than the fix, or the record that could not be written.
pub fn arbiter_nit_listed(
    dir: &Path,
    trigger: &str,
    old: &str,
    new: &str,
) -> Result<Vec<String>, String> {
    record::nit::arbiter_nit(dir, trigger, old, new)
}

// `karo-gate plan <verb> ...`.
pub fn cli(words: &[String], root: &Path) -> crate::Reply {
    answer(
        words,
        root,
        Path::new(BUNDLES),
        &mut std::io::stdin(),
        &environment,
    )
}

// A variable of the process's environment, as `DEFER_FORM_OK` reaches the binary from make's command line.
fn environment(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[cfg(test)]
mod tests;
