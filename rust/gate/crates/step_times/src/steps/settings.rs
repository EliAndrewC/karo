// The settings, `.settings/step-times.json`: what the logs' lines are called as steps, and every limit a flag is raised and ended by. Whatever
// belongs to one project stands there, so that the program holds no name of any.
// PROCESS: PROCESS_REVIEWED_DAILY.wide_gap_flagged

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

pub const FILE: &str = ".settings/step-times.json";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Settings {
    // The sizes an estimate may give, the smallest first, each with its top in seconds.
    pub sizes: Vec<(String, f64)>,
    // The estimates' file, under the tree.
    pub estimates: String,
    // The rows in the lane's directory whose field `nothing` names steps that were found rightly slower, at the time of their `run`.
    pub answers: String,
    // Where the open tasks' files stand on the branch that is worked on.
    pub open_tasks: String,
    // How many days the first run reads back.
    pub fill_days: i64,
    // The runs a day is judged by, at the least.
    pub runs: usize,
    // The slowdown by the machine's load past which a run is not judged.
    pub trusted: f64,
    // A step that has not run for so many days bears no flag.
    pub gone_days: i64,
    // By the field that [`Events::amounts`] count, the power of its amount by which a run may take longer than the estimate for one: 1 where none stands, as
    // for work done one after another, and less where it goes side by side. Each was measured (F537.T30): at 0.6 sixty crates may take 8 times the time of
    // two, and not 30.
    pub grows: BTreeMap<String, f64>,
    pub above: Above,
    pub below: Below,
    pub slower: Slower,
    pub tail: Tail,
    pub in_common: Common,
    pub unestimated: Unestimated,
    pub events: Events,
    pub hooks: Hooks,
    // The stage that each tier of the lane's checks is.
    pub stages: BTreeMap<String, String>,
    // The steps whose seconds lie in other steps too, so that they are in no total.
    pub in_another: Vec<String>,
}

// Times the top of the size: raised at `raised` on `days` of the last `of` judged days, ended under `ended`.
#[derive(Debug, Deserialize)]
pub struct Above {
    pub raised: f64,
    pub ended: f64,
    pub days: usize,
    pub of: usize,
}

// Raised at `sizes` sizes under, on the days of [`Above`]; ended by as many days running past `ended` times the top of that size, so that a step on the line between
// two sizes does not come and go.
#[derive(Debug, Deserialize)]
pub struct Below {
    pub sizes: usize,
    pub ended: f64,
}

// Raised at `raised` times the `week` days before, of which `week_least` were judged, where a day loses `loses` seconds; ended under `ended` times.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Slower {
    pub raised: f64,
    pub ended: f64,
    pub week: i64,
    pub week_least: usize,
    pub loses: f64,
}

// Raised by `runs` runs in the last `days` days that took `times` the median and more than the step was estimated to take, however little they lose;
// ended when those days hold none, though they hold runs enough to be judged by.
#[derive(Debug, Deserialize)]
pub struct Tail {
    pub times: f64,
    pub runs: usize,
    pub days: i64,
}

// What slow runs have in common: a value that `slow` of them share and no more than `all` of all runs do.
#[derive(Debug, Deserialize)]
pub struct Common {
    pub slow: f64,
    pub all: f64,
}

// Which steps without an estimate are named: those that hold `share` of the time of the last `days` days, and those that run often.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Unestimated {
    pub share: f64,
    pub runs_a_day: usize,
    pub days: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Events {
    // The lines that are no step, `<source> <step>`, and the calls, `call make:<command>`; a `*` stands for any words.
    pub leave_out: Vec<String>,
    pub each: Each,
    pub apart: Apart,
    // The step whose line is of a whole command, written by each program that the command starts.
    pub whole: String,
    // The commands that one run of is followed over many calls: their time is from the first line of a run to its last.
    pub followed: Vec<String>,
    // The step before a followed run's first line and the one after its last, which name no run.
    pub about: (String, String),
    // The amount an estimate may be for, in the form of [`Events::leave_out`], the field of a line that counts it, and how many of those one such amount is
    // at the most: a run of twenty crates is ten of `a task of one or two crates`.
    pub amounts: BTreeMap<String, (String, f64)>,
    pub worked: WorkedBy,
    pub named: Named,
    pub mixed: Mixed,
    // The fields that slow runs are compared by.
    pub in_common: Vec<String>,
}

// What tells how many of `field` a whole command worked on where its own line does not: the lines of these `steps`, each by its name alone or as `<command>:<step>`. A stage's line names no
// command: it is the first of `stages` whose field the line has, an empty one being had by all.
#[derive(Debug, Deserialize)]
pub struct WorkedBy {
    pub field: String,
    pub steps: Vec<String>,
    pub stages: Vec<(String, String)>,
    pub built: Built,
}

// What a build's line says it compiled, where it has not the field of [`WorkedBy`]: the list `field` holds an object for each thing made, with its
// `name` and the reason `why` it was made. One made only because of another, its reason in one of the forms `only`, is not counted.
#[derive(Debug, Deserialize)]
pub struct Built {
    pub field: String,
    pub name: String,
    pub why: String,
    pub only: Vec<String>,
}

// The other thing that a command works on, whose lines name one each: a line of `step` names it in `field`, and the amounts count them as `as`.
#[derive(Debug, Deserialize)]
pub struct Named {
    pub step: String,
    pub field: String,
    #[serde(rename = "as")]
    pub called: String,
}

// The whole commands `steps` that are of two kinds of work. One whose command has a line of a step in `with` is the second kind, a step of its own: `<step>-<as>`.
#[derive(Debug, Deserialize)]
pub struct Mixed {
    pub steps: Vec<String>,
    pub with: Vec<String>,
    #[serde(rename = "as")]
    pub called: String,
}

// The step told apart by what stands in one of its fields: `<as>:<each>`, unless the line has the field `unless`.
#[derive(Debug, Deserialize)]
pub struct Each {
    pub step: String,
    pub field: String,
    #[serde(rename = "as")]
    pub called: String,
    pub unless: String,
}

// The steps, by the forms of [`Events::leave_out`], whose lines are of different work each, told apart by what `field` says: `<command>:<field's words>`.
#[derive(Debug, Deserialize)]
pub struct Apart {
    pub steps: Vec<String>,
    pub field: String,
}

// The events whose every run keeps its whole time, and those whose every guard keeps its own; of any other the guards count their times.
#[derive(Debug, Deserialize)]
pub struct Hooks {
    pub whole: Vec<String>,
    pub guards: Vec<String>,
}

impl Events {
    // Whether `of`, in the form of [`Events::leave_out`], is no step.
    #[must_use]
    pub fn leaves_out(&self, of: &str) -> bool {
        self.leave_out.iter().any(|f| fits(f, of))
    }
}

impl Settings {
    // # Errors
    // The file could not be read, or lacks a field.
    pub fn read(tree: &Path) -> Result<Self, String> {
        let at = karo_text::settings_dir::at(tree, FILE);
        let text = std::fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        Self::of(&text)
    }

    fn of(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("{FILE}: {e}"))
    }

    // The tree's settings; where this program cannot read them, those on `branch`, and the words that say so. The lane's runner has the build of that
    // branch and stands in a tree ahead of it, so a field that a change took out is missing there until the change is on `branch` too.
    // PROCESS: PROCESS_REVIEWED_DAILY.run_after_a_days_tasks
    //
    // # Errors
    // Neither could be read: why the tree's could not.
    pub fn read_or_of(
        tree: &Path,
        branch: &str,
        git: &dyn Fn(&[&str]) -> Result<String, String>,
    ) -> Result<(Self, Option<String>), String> {
        let why = match Self::read(tree) {
            Ok(set) => return Ok((set, None)),
            Err(why) => why,
        };
        let theirs = git(&["show", &format!("{branch}:{FILE}")]).and_then(|t| Self::of(&t));
        match theirs {
            Ok(set) => Ok((
                set,
                Some(format!("{why}: the settings on {branch} were read instead")),
            )),
            Err(_) => Err(why),
        }
    }
}

// Whether `name` is of the form `form`, in which a `*` stands for any words. Each part is looked for once, at its first place, which leaves the most for
// those after it: a form of two `*` tried at every pair of places took some 76 s of a reading's 240, a million lines being asked (S3564).
#[must_use]
pub fn fits(form: &str, name: &str) -> bool {
    let Some((head, rest)) = form.split_once('*') else {
        return form == name;
    };
    let (middle, tail) = rest.rsplit_once('*').unwrap_or(("", rest));
    let left = name.strip_prefix(head).and_then(|n| n.strip_suffix(tail));
    left.is_some_and(|mut left| {
        middle.split('*').all(|part| {
            let after = left.split_once(part).map(|(_, after)| after);
            left = after.unwrap_or_default();
            after.is_some()
        })
    })
}

// What a step was estimated to take: its size's place among the sizes, the amount it is for in its own words, and the one of [`Events::amounts`] that
// counts it, where one does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Estimate {
    pub size: usize,
    pub per: String,
    pub amount: Option<String>,
}

// The estimate that `step` is held to: what a guard was estimated to take holds for each event it is told by.
#[must_use]
pub fn estimate_of<'a>(
    estimates: &'a BTreeMap<String, Estimate>,
    step: &str,
) -> Option<&'a Estimate> {
    let guard = || {
        let (guard, _) = step.strip_prefix("hook:")?.rsplit_once(':')?;
        estimates.get(&format!("hook:{guard}"))
    };
    estimates.get(step).or_else(guard)
}

// The estimates by step, and the words on what of the file does not hold. A file that is not there yet holds none.
#[must_use]
pub fn estimates(tree: &Path, set: &Settings) -> (BTreeMap<String, Estimate>, Vec<String>) {
    let at = karo_text::settings_dir::at(tree, &set.estimates);
    let Ok(text) = std::fs::read_to_string(at) else {
        let none = format!(
            "{} is not there: no step is held to an estimate",
            set.estimates
        );
        return (BTreeMap::new(), vec![none]);
    };
    let rows: Vec<Value> = match serde_json::from_str(&text) {
        Ok(rows) => rows,
        Err(e) => return (BTreeMap::new(), vec![format!("{}: {e}", set.estimates)]),
    };
    let (mut out, mut faults) = (BTreeMap::new(), Vec::new());
    for r in rows {
        let word = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
        match set.sizes.iter().position(|(name, _)| *name == word("size")) {
            Some(size) => {
                let per = word("per");
                let amount = set.events.amounts.keys().find(|f| fits(f, &per)).cloned();
                out.insert(word("step"), Estimate { size, per, amount });
            }
            None => faults.push(format!(
                "{}: `{}` has no size of the settings",
                set.estimates,
                word("step")
            )),
        }
    }
    (out, faults)
}
