// PROCESS: FILE_LINE_CAP.split_into_directory
// PROCESS: BUILDER_SCHEDULING_POLICY.policy_record
// The record read: its classes, its points, the features' forms and the labels, as one policy, the default where it is absent or malformed.

use std::collections::BTreeMap;
use std::path::Path;

use karo_text::settings_file::{entries, POLICY};

use super::{forms, labels, place};

// The record, relative to the clone's top.
pub const FILE: &str = POLICY;
// A class of task ranked before every feature's other work.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Class {
    Perf,
    Bugfix,
    // A task that ranks as blocking ([`ranks_blocking`]): above every class the record names, never a record line.
    Blocking,
    // A `[detection]` box: above blocking, first after an owed repair, never a record line.
    Detection,
    // A task whose label weighs `next` ([`labels::Weight::Next`]): right after blocking, never a record line.
    Next,
    // A task of a feature whose form is `first`: after those, above every class the record names; a form, no class line.
    First,
    // A measurement, where the record names the class: after a feature `first`, ahead of perf.
    Measurement,
}

impl Class {
    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Measurement => "measurement",
            Self::Perf => "perf",
            Self::Bugfix => "bugfix",
            Self::Blocking => "blocking",
            Self::Detection => "detection",
            Self::Next => "next by its label",
            Self::First => "first",
        }
    }
}

// A feature's form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Form {
    // Every task after the showstoppers, ahead of every class and form.
    First,
    All,
    Floor(usize),
    Share,
}

// The policy as read.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Policy {
    // The class lines, in the record's order.
    pub classes: Vec<Class>,
    // Each named feature's form, by its key.
    pub features: BTreeMap<String, Form>,
    // The points of the number, by which work ranks where the record names no class; none where it names one, or `none`.
    #[serde(default)]
    pub points: Option<place::Points>,
    // The labels a task may carry, with their weights.
    #[serde(default)]
    pub labels: labels::Labels,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            classes: Vec::new(),
            features: BTreeMap::new(),
            points: Some(place::Points::default()),
            labels: labels::Labels::default(),
        }
    }
}

impl Policy {
    // The form of the feature keyed `key`.
    #[must_use]
    pub fn form(&self, key: &str) -> Form {
        self.features.get(key).copied().unwrap_or(Form::Share)
    }
}

// One line as a class or a feature's form, or why it is neither; `classed` says a class line came before (`class none` one too).
pub(super) fn line(p: &mut Policy, raw: &str, classed: &mut bool) -> Result<(), String> {
    let (head, note) = raw.split_once(" note=").unwrap_or((raw, ""));
    if note.trim().is_empty() {
        return Err(
            "it carries no note=<the GM's words, dated>: only his words set the policy".to_owned(),
        );
    }
    let words: Vec<&str> = head.split_whitespace().collect();
    match words[..] {
        ["class", c] => {
            let class = match c {
                "perf" => Some(Class::Perf),
                "bugfix" => Some(Class::Bugfix),
                "measurement" if *classed => return Err("class measurement is the first class line: it ranks right after a feature `first`, ahead of every other class (477 T649, 501 T23)".to_owned()),
                "measurement" => Some(Class::Measurement),
                "none" => None,
                "blocking" => return Err("class blocking is no record line: a [blocking] task ranks above every class by the GM's standing rule (461 T228), whatever the record says".to_owned()),
                "detection" => return Err("class detection is no record line: a [detection] task ranks first after an owed repair by the GM's rule of 2026-12-16 (477 T626), whatever the record says".to_owned()),
                _ => return Err(format!("`{c}` is no class (measurement, perf, bugfix, none)")),
            };
            if *classed && (class.is_none() || p.classes.is_empty()) {
                return Err("class none stands alone: no other class line beside it".to_owned());
            }
            if class.is_some_and(|k| p.classes.contains(&k)) {
                return Err(format!("class {c} is given twice"));
            }
            *classed = true;
            p.classes.extend(class);
        }
        [key, ..] if karo_text::names::is_key(key) => {
            return Err(format!(
                "a feature's form is not kept in git: make feature-rank F={key} FORM=<first|all|floor <n>|share> WORDS=\"<the GM's words, dated>\", and drop the line"
            ))
        }
        _ => {
            return Err("no line of the policy (class <measurement|perf|bugfix|none>)".to_owned())
        }
    }
    Ok(())
}

// The TOML record's text as a policy: its `class` tables in their order, each judged as the line it stands for.
//
// # Errors
// Why the text does not parse; else every malformed entry, one each: `<file> entry <n>: <why>: <the entry>`.
pub fn parse(text: &str) -> Result<Policy, String> {
    let all = entries(text).map_err(|why| format!("{FILE} does not parse: {why}"))?;
    let mut lines = Vec::new();
    let (mut errors, mut points) = (Vec::new(), place::Points::default());
    for (key, held) in &all {
        if key == "points" {
            match place::Points::of(held) {
                Ok(p) => points = p,
                Err(why) => errors.push(format!("{FILE} [points]: {why}")),
            }
            continue;
        }
        let Some(classes) = held.as_array().filter(|_| key == "class") else {
            lines.push(format!("{key} note={held}"));
            continue;
        };
        lines.extend(classes.iter().map(|c| {
            let said = |k: &str| c[k].as_str().unwrap_or_default();
            format!("class {} note={}", said("name"), said("note"))
        }));
    }
    let mut p = Policy {
        classes: Vec::new(),
        points: None,
        ..Policy::default()
    };
    let mut classed = false;
    for (i, l) in lines.iter().enumerate() {
        if let Err(why) = line(&mut p, l, &mut classed) {
            errors.push(format!("{FILE} entry {}: {why}: {l}", i + 1));
        }
    }
    if !classed {
        p.points = Some(points);
    }
    if errors.is_empty() {
        Ok(p)
    } else {
        Err(errors.join("\n"))
    }
}

// The policy a reader ranks by, and why it is the default where it is.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Read {
    pub policy: Policy,
    // Empty where the record was read; else the record's errors (the default ranks meanwhile).
    pub why: String,
    // The record is absent: the default ranks.
    pub absent: bool,
}

// The record of the clone at `clone` ([`FILE`]) with the features' forms kept beside the pool ([`forms`]), the default where it is absent or malformed (the module's doc).
#[must_use]
pub fn read(clone: &Path) -> Read {
    let mut r = read_classes(clone);
    let (features, why) = forms::read(&super::super::common_of(clone));
    r.policy.features = features;
    let (labels, wrong) = labels_of(clone);
    r.policy.labels = labels;
    r.why = [r.why, why, wrong].join("\n").trim().to_owned();
    r
}

// The labels of the clone at `clone` with their weights, and each entry that does not read ([`labels::read`]), read once a ranking.
#[must_use]
pub fn labels_of(clone: &Path) -> (labels::Labels, String) {
    crate::builder_queue::memo::kept("task labels", clone, || {
        labels::read(clone, &super::super::common_of(clone))
    })
}

// [`FILE`]'s class lines alone, the default where it is absent or malformed.
pub(super) fn read_classes(clone: &Path) -> Read {
    // PROCESS: TASK_TICK_BRANCH.waits_read_develop
    let Some(text) = karo_os::newest::text(clone, FILE) else {
        return Read {
            absent: true,
            ..Read::default()
        };
    };
    match parse(&text) {
        Ok(policy) => Read {
            policy,
            ..Read::default()
        },
        Err(why) => Read {
            why: format!("{why}\nthe default policy ranks until it is mended (the number at its built-in points, every feature share)"),
            ..Read::default()
        },
    }
}
