// The model a run-list builder is started on. The knob `builder-model` is read at each start and resume (`super::run`):
//
// - `session`: no `--model` is passed, so every builder runs on the session's model.
// - `measurements-on-sonnet`: a builder whose tasks are all plain measurements ([`plain`]) runs on Sonnet, every other on the
//   session's. The GM asked for it ahead of a trial (S2591); S2582 reads how it went.
//   A task marked [`MECHANICAL`] in its own file runs on Sonnet too, under this value and each below (S2864): it moves files, renames, or
//   repeats a change whose pattern is settled. It is told after its brief what such builders left out ([`MARKED`]). S3007 reads how it goes.
// - `small-by-turns`: that, and a trial (S2596): of the tasks whose filing shows a small change to tooling ([`small`]), one whose first
//   id has a 1 for its second binary digit (2 and 3 of every four ids) is started on Sonnet, any other on the session's model. The
//   last binary digit, odd or even, is the effort trial's (`super::effort`), so neither trial's arms lean to one of the other's.
// - `small-on-sonnet`: every such task on Sonnet, for when the trial says so.
//
// A builder whose whole work is to mend failing tests, lint findings or untested lines is started on Sonnet by a setting of its own,
// whatever this one says ([`mends`]). Any other that mends a red (a repair; a batch's fix-up, which `super::builder` starts) is given
// none. A plain
// measurement that [`STOPS`] Sonnet builders have worked on goes to the session's model, a small change or a marked task after one builder. The
// dispatch line keeps the model in its field [`FIELD`], and a trial task's arm in [`ARM`]: its file may read otherwise by the time the trial is read.
// A Sonnet builder runs at the knob [`EFFORT_KNOB`]'s effort, whatever `builder-effort` says.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named

use std::path::Path;

use karo_gate_plan::plan::questions::MEASUREMENT;
use karo_lane::lane_wake::silent::repair_of;
use karo_lane_facts::knobs::{clone_of, value};
use karo_records::features::lookup::{task, At};
use karo_records::features::task_file::{self, TaskFile};
use serde_json::Value;

use super::run::restart::{feature_ids, is};
use super::run::{stop, DISPATCHED};

// The setting's name.
pub const KNOB: &str = "builder-model";
// The dispatch line's field that keeps the model.
pub const FIELD: &str = "model";
// The cheaper model.
// no setting: the harness's name for the model the setting `builder-model`'s values speak of
pub const SONNET: &str = "sonnet";
// The setting of every Sonnet builder's effort, apart from `builder-effort` so that the effort trial tries the session's model alone.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
pub const EFFORT_KNOB: &str = "sonnet-builder-effort";
// Its default: the GM's for the small changes' trial and the plain measurements.
// no setting: the default of the setting above, which `make tiers SET=` moves
pub const EFFORT: &str = "medium";
// The dispatch line's field that keeps the arm of a small change's first builder, [`SONNET`] or [`SESSION`].
pub const ARM: &str = "small_trial";
// The field of a task's own file that marks it mechanical, `mechanical: yes`; which tasks are marked is said by
// docs/process/question-lists/overhaul.md.
pub const MECHANICAL: &str = "mechanical";
// What such a builder is told after its brief: the three ways ten of them went wrong, built again on Sonnet
// (docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2027-01-02/s2868-ten-built-again/results.md).
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial
pub const MARKED: &str = "\nTHIS TASK IS MARKED MECHANICAL, and ten such tasks tried on your model went wrong in three ways (S2868). Before the hand-in:\n1. SEARCH AGAIN, over the whole tree, for the old path, for the bare file name, and for each name that moved: code, tests, comments, manifests, every `CLAUDE.md` and guide page, and the pages and lists under `docs/` and `.settings/`. Each place that speaks of the tree as it is now follows the move, a table of files too; a dated record of a past day stays.\n2. WHAT WATCHES IT: each check, guard, launcher, list and test that picks files by folder or by name, or lifts a line out of a file you changed. See that it still sees the thing in its new place, and run the tests that read it, in other crates too.\n3. WHO READS ITS ANSWER: where another program now gives the answer, or none may come, name each caller and what it then does. None may skip a step, refuse or permit where it did not before.\nA choice that neither the title nor its example settles: stop there and say which, changing nothing for it. Say in your report what 2 and 3 found.\n";
// The arm on the session's model.
const SESSION: &str = "session";
// How many Sonnet builders of a plain measurement may end with it still to do before the session's model takes it: the GM's.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
const STOPS: usize = 2;

// What a builder is started on: its model, none where it is the session's, and its task's arm of the trial, none where it is in none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Start {
    pub model: Option<&'static str>,
    pub arm: Option<&'static str>,
    // What it is told of when to give the work back, where it mends failing tests, lint findings or untested lines ([`mends`]).
    pub mends: Option<&'static str>,
    // What it is told where its tasks are marked as mechanical work ([`MARKED`]).
    pub marked: Option<&'static str>,
}

// The effort a Sonnet builder is started at in the clone whose git common directory is `common` ([`EFFORT_KNOB`]); the default where
// the record does not read.
#[must_use]
pub fn effort(common: &Path) -> &'static str {
    effort_by(common, EFFORT_KNOB, EFFORT)
}

// The effort that the setting `knob` names in the clone of `common`; `default` where the record does not read.
fn effort_by(common: &Path, knob: &str, default: &'static str) -> &'static str {
    let set = value(&clone_of(common), knob).unwrap_or_default();
    let words = ["low", "medium", "high", "xhigh", "max"];
    words.into_iter().find(|w| *w == set).unwrap_or(default)
}

// What the builder of the run list's `name` (`standalone S12`, `499 T26,T27`) is started on in `tree`, which its brief took, in the
// clone whose git common directory is `common`, the lane's log being `lines`.
#[must_use]
pub fn of(common: &Path, tree: &Path, lines: &[Value], name: &str) -> Start {
    if let Some(told) = mending(common, tree, lines, name) {
        return Start {
            model: Some(SONNET),
            arm: None,
            mends: Some(told),
            marked: None,
        };
    }
    let state = value(&clone_of(common), KNOB).unwrap_or_default();
    let small_too = matches!(state.as_str(), "small-by-turns" | "small-on-sonnet");
    if repair_of(name).is_some() || !(small_too || state == "measurements-on-sonnet") {
        return Start::default();
    }
    let (feature, ids) = feature_ids(name);
    let all = |fits: fn(&TaskFile) -> bool, on: Option<&str>, most: usize| {
        ids.split(',').all(|id| {
            read(tree, &format!("{feature} {id}")).is_some_and(|t| fits(&t))
                && builders(lines, (feature, id), on) < most
        })
    };
    if all(plain, Some(SONNET), STOPS) {
        return Start {
            model: Some(SONNET),
            arm: None,
            mends: None,
            marked: None,
        };
    }
    // before the trial's arms are dealt, so that a marked task is in neither
    if all(mechanical, None, 1) {
        return Start {
            model: Some(SONNET),
            arm: None,
            mends: None,
            marked: Some(MARKED),
        };
    }
    // one builder before it, on either model, leaves a small change on the session's: a task's price then belongs to its first one's arm
    if !small_too || !all(small, None, 1) {
        return Start::default();
    }
    if state == "small-on-sonnet" || second_bit(ids) {
        Start {
            model: Some(SONNET),
            arm: Some(SONNET),
            mends: None,
            marked: None,
        }
    } else {
        Start {
            model: None,
            arm: Some(SESSION),
            mends: None,
            marked: None,
        }
    }
}

// What the builder of `name` is told where the setting starts it on Sonnet: a repair [`mends::repair`] takes, or tasks that each mend
// tests and have had no builder.
fn mending(common: &Path, tree: &Path, lines: &[Value], name: &str) -> Option<&'static str> {
    if let Some(r) = repair_of(name) {
        return mends::repair(common, lines, r);
    }
    let (feature, ids) = feature_ids(name);
    let tasks = mends::on(common)
        && ids.split(',').all(|id| {
            read(tree, &format!("{feature} {id}")).is_some_and(|t| mends::mends_tests(&t))
                && builders(lines, (feature, id), None) == 0
        });
    tasks.then_some(mends::GIVE_BACK)
}

// Whether the second binary digit of the first of `ids` is 1. No decimal digit but the last alternates fast enough: tasks filed in one
// ten are alike, and by the tens digit the halves differed by 21% in price before the trial.
fn second_bit(ids: &str) -> bool {
    let first = ids.split(',').next().unwrap_or_default();
    let number: String = first.chars().filter(char::is_ascii_digit).collect();
    number.parse::<u64>().is_ok_and(|n| n / 2 % 2 == 1)
}

// The file of the task `name` in `tree`; none where it stands as a line of a list, which says no sort.
fn read(tree: &Path, name: &str) -> Option<TaskFile> {
    let word = name.strip_prefix("standalone ").unwrap_or(name);
    let path = tree.join(task(At::Tree(tree), word).ok()?.path);
    let text = std::fs::read_to_string(&path).ok()?;
    task_file::read(path.file_name()?.to_str()?, &text).ok()
}

// Whether `t` is a plain measurement: its first type is Measurement, its kind is `docs`, so that it lands no code (no new tool and
// no repair), and the heading of its question list says `one figure` or `quick count` and nothing beside it (an analysis and a
// comparison are sorts of their own, docs/process/question-lists/measurements.md).
fn plain(t: &TaskFile) -> bool {
    let types = t.work_type.as_deref().unwrap_or_default();
    let first = types.split(',').next().unwrap_or_default().trim();
    let docs = t.other("kind").is_some_and(|k| k.starts_with("docs/"));
    let heading = format!(" Questions: {MEASUREMENT}, ");
    let sort = t.text.lines().find_map(|l| {
        let (_, rest) = l.strip_prefix("### ")?.split_once(&heading)?;
        // `quick count: 11` names a question it is asked besides
        rest.split([':', '(']).next().map(str::trim)
    });
    first == MEASUREMENT && docs && matches!(sort, Some("one figure" | "quick count"))
}

// Whether `t` is marked as mechanical work. The mark alone says it, whatever its kind, its rule or its title.
fn mechanical(t: &TaskFile) -> bool {
    t.other(MECHANICAL) == Some("yes")
}

// Whether the filing of `t` shows a small change to tooling: its kind `local`, its rule served or none (one it changes or adds, or has not
// settled, is not), its first type no Measurement, nothing waiting on it (`blocking`), and its title of no red to mend. Of 244 such
// tasks begun 2026-12-26 to 28, 201 were small by their sections (docs/process/audits/small-changes-on-sonnet.md).
fn small(t: &TaskFile) -> bool {
    let field = |key: &str| t.other(key).unwrap_or_default();
    let rule = field("rule");
    let red = ["is red", "are red", "stands red", "stand red"];
    field("kind") == "local/tooling"
        && (rule.starts_with("serves ") || rule.starts_with("none"))
        && field("blocking") != "yes"
        && !t
            .work_type
            .as_deref()
            .unwrap_or_default()
            .starts_with(MEASUREMENT)
        && !red.iter().any(|r| t.words().contains(r))
}

// How many builders the task `id` of `feature` has had in `lines`, alone or beside others: those started on the model `on`, or all.
// One the session stopped is left out, since that is no stop of its own.
fn builders(lines: &[Value], (feature, id): (&str, &str), on: Option<&str>) -> usize {
    let its = |l: &&Value| {
        let (f, ids) = feature_ids(l["task"].as_str().unwrap_or_default());
        is(l, DISPATCHED)
            && on.is_none_or(|m| l[FIELD] == m)
            && f == feature
            && ids.split(',').any(|i| i == id)
            && stop::of(lines, l).is_none()
    };
    lines.iter().filter(its).count()
}

pub mod mends;

#[cfg(test)]
mod tests;
