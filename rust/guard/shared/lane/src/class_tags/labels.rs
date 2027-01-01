// PROCESS: BUILDER_SCHEDULING_POLICY.label_weighted
// PROCESS: BUILDER_SCHEDULING_POLICY.status_line_bug_next
// THE LABELS OF A TASK AND THEIR WEIGHTS: a label names one thing a task affects (the status line, the TTT report), and the GM sets how
// early its tasks come by giving it a weight, with no task, build or landing.
//
// THE RECORD: the labels there are and the weights they start with are the settings file [`LABELS`]. What a command sets is a line of
// [`FILE`] in the git common directory, never committed, with who set it, when and in whose words; a later line stands before an earlier
// one, and any line before the settings file. A line that does not read is said and left out, the others kept.
//
// WHICH A TASK CARRIES: those its file's field [`FIELD`] names (`labels: status-line, ttt-report`, or `none`). A task with no such field is read
// by [`Labels::worked_out`] at each ranking, so that one filed before a label was added comes under it too.
//
// WHAT A WEIGHT DOES ([`Weight`]): the task's number is multiplied by it, or it is `next`, which ranks the task right behind `[blocking]`
// work whatever its number. A label's bugs may have a weight of their own, which stands in place of the label's. Of several labels the one
// with the largest weight holds. So a larger weight never puts a task later.

use std::io::Write as _;
use std::path::Path;

use karo_records::features::{line_tags, task_words};
use karo_text::settings_file::{entries, LABELS};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// The weights and labels set by command, a JSON object a line, in the git common directory.
pub const FILE: &str = "task-labels.jsonl";
// The field of a task's file.
pub const FIELD: &str = "labels";
// The field's word for a task that carries none.
pub const NONE: &str = "none";
// The most a number may be multiplied by. A GUESS, a knob: the points of the least and the largest kind are 4 apart, so any order can be
// had far below it, and what is to come before every number is `next`.
// PROCESS: GUESS
const MOST: f64 = 1000.0;

// A weight, the larger the sooner: a multiplier in thousandths, so that it compares as a whole number, or `next`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Weight {
    Times(u32),
    Next,
}

impl Weight {
    // What a label with no weight weighs: it changes nothing.
    // PROCESS: NONE
    pub const ONE: Self = Self::Times(1000);

    // The weight `text` says: `2`, `0.5` or `next`.
    //
    // # Errors
    // What it may be, where it is none.
    pub fn of(text: &str) -> Result<Self, String> {
        let text = text.trim();
        if text == "next" {
            return Ok(Self::Next);
        }
        let n = text.parse().ok().filter(|n| (0.0..=MOST).contains(n));
        let n: f64 = n.ok_or_else(|| {
            format!("`{text}` is no weight: a number from 0 to {MOST}, or `next` (right behind [blocking] work)")
        })?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "from 0 to a million, as filtered above"
        )]
        Ok(Self::Times((n * 1000.0).round() as u32))
    }
}

impl std::fmt::Display for Weight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Times(n) => write!(f, "{}", f64::from(*n) / 1000.0),
            Self::Next => f.write_str("next"),
        }
    }
}

// A weight as it was set: the GM's words, who recorded them and when (the last two empty for one of the settings file).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Set {
    pub weight: Weight,
    pub words: String,
    pub who: String,
    pub utc: String,
}

// One label.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Label {
    pub name: String,
    pub names: Vec<String>,
    pub files: Vec<String>,
    pub weight: Option<Set>,
    pub bugs: Option<Set>,
}

impl Label {
    // Its weight for a task, `bug` where that is a `[bugfix]`.
    #[must_use]
    pub fn weighs(&self, bug: bool) -> Weight {
        let own = self.bugs.as_ref().filter(|_| bug);
        own.or(self.weight.as_ref())
            .map_or(Weight::ONE, |s| s.weight)
    }
}

// The labels a task carries as its line has them, and whether it is a bug: what [`Labels::heaviest`] weighs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carried {
    pub label: String,
    pub bug: bool,
}

// What a task's line says of its labels: those it carries, and those it names only past its opening clause, where a title says what it saw
// and not what it is about - so it may be about them or not.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    pub labels: Vec<String>,
    pub in_doubt: Vec<String>,
}

// Every label there is, in the record's order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Labels(pub Vec<Label>);

impl Labels {
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&Label> {
        self.0.iter().find(|l| l.name == name)
    }

    fn entry(&mut self, name: &str) -> &mut Label {
        let at = self.0.iter().position(|l| l.name == name);
        let at = at.unwrap_or_else(|| {
            self.0.push(Label {
                name: name.to_owned(),
                ..Label::default()
            });
            self.0.len() - 1
        });
        &mut self.0[at]
    }

    // The labels of the task whose line after its id is `title`, by the files it names and its title's opening clause.
    #[must_use]
    pub fn worked_out(&self, title: &str) -> Found {
        let words = line_tags::words(title).to_lowercase();
        // a title filed since the description became a field of its own has no colon, and the whole of it is the clause
        let own = task_words::parted(&words).0;
        let opening = own.split(": ").next().unwrap_or_default();
        let mut found = Found::default();
        for l in &self.0 {
            let named = |text: &str| l.names.iter().any(|n| text.contains(&n.to_lowercase()));
            if named(opening) || l.files.iter().any(|f| title.contains(f.as_str())) {
                found.labels.push(l.name.clone());
            } else if named(&words) {
                found.in_doubt.push(l.name.clone());
            }
        }
        found
    }

    // The labels the task of the line `title` carries: its own field's, else those worked out.
    #[must_use]
    pub fn carried(&self, title: &str) -> Vec<Carried> {
        let bug = super::bugfix(title);
        let all = match line_tags::value(title, FIELD) {
            Some(field) => listed(field),
            None => self.worked_out(title).labels,
        };
        let of = |label| Carried { label, bug };
        all.into_iter().map(of).collect()
    }

    // The label of `carried` whose weight holds, the largest, and that weight; none where it is 1, which changes nothing.
    #[must_use]
    pub fn heaviest(&self, carried: &[Carried]) -> Option<(String, Weight)> {
        let weigh = |c: &Carried| Some((c.label.clone(), self.named(&c.label)?.weighs(c.bug)));
        let all = carried.iter().filter_map(weigh);
        all.reduce(|a, b| if b.1 > a.1 { b } else { a })
            .filter(|(_, w)| *w != Weight::ONE)
    }

    // The label by which the task of the line `title` ranks right behind `[blocking]` work, if any.
    #[must_use]
    pub fn next(&self, title: &str) -> Option<String> {
        let heaviest = self.heaviest(&self.carried(title));
        heaviest.filter(|(_, w)| *w == Weight::Next).map(|(l, _)| l)
    }

    // Each word of `field` that is no label, where it is not [`NONE`] alone.
    #[must_use]
    pub fn unknown(&self, field: &str) -> Vec<String> {
        let mut all = listed(field);
        all.retain(|l| self.named(l).is_none());
        all
    }
}

// The labels a field's `value` names, [`NONE`] naming none.
#[must_use]
pub fn listed(value: &str) -> Vec<String> {
    let all = value.split(',').map(str::trim);
    all.filter(|l| !l.is_empty() && *l != NONE)
        .map(str::to_owned)
        .collect()
}

// One line of the record: a label with what it sets of it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Row {
    #[serde(alias = "name")]
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bugs: Option<String>,
    // the GM's words, dated
    #[serde(alias = "note")]
    pub words: String,
    pub who: String,
    pub utc: String,
}

// Is `name` a label's name: small letters, digits and `-`?
fn is_name(name: &str) -> bool {
    let part = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    !name.is_empty() && name != NONE && name.bytes().all(part)
}

impl Labels {
    // `row` taken in, or why it cannot be, nothing of it taken.
    //
    // # Errors
    // A name that is no label's, a weight that is none or that no words stand behind, and a weight of a label there is not.
    pub fn take(&mut self, row: &Row) -> Result<(), String> {
        if !is_name(&row.label) {
            return Err(format!(
                "`{}` is no label's name: small letters, digits and `-`",
                row.label
            ));
        }
        let weight = row.weight.as_deref().map(Weight::of).transpose()?;
        let bugs = row.bugs.as_deref().map(Weight::of).transpose()?;
        if weight.or(bugs).is_some() && row.words.trim().is_empty() {
            return Err("a weight stands on the GM's words, dated, and none are given".to_owned());
        }
        if row.names.is_none() && row.files.is_none() && self.named(&row.label).is_none() {
            return Err(format!("there is no label `{}`", row.label));
        }
        let set = |weight| Set {
            weight,
            words: row.words.clone(),
            who: row.who.clone(),
            utc: row.utc.clone(),
        };
        let own = self.entry(&row.label);
        own.names = row.names.clone().unwrap_or(std::mem::take(&mut own.names));
        own.files = row.files.clone().unwrap_or(std::mem::take(&mut own.files));
        own.weight = weight.map(set).or(own.weight.take());
        own.bugs = bugs.map(set).or(own.bugs.take());
        Ok(())
    }
}

// The labels of the clone at `clone`, its git common directory `common`, and each entry left out with why ("" for none).
#[must_use]
pub fn read(clone: &Path, common: &Path) -> (Labels, String) {
    let (mut out, mut why) = (Labels::default(), Vec::new());
    // PROCESS: TASK_TICK_BRANCH.waits_read_develop
    let text = karo_os::newest::text(clone, LABELS).unwrap_or_default();
    let set = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    let mut all: Vec<(&str, Result<Value, String>)> = Vec::new();
    match entries(&text) {
        Ok(held) => {
            let own = held.get("label").and_then(Value::as_array);
            all.extend(own.into_iter().flatten().map(|v| (LABELS, Ok(v.clone()))));
        }
        Err(e) => why.push(format!("{LABELS} does not parse: {e}")),
    }
    let lines = set.lines().filter(|l| !l.trim().is_empty());
    all.extend(lines.map(|l| (FILE, serde_json::from_str(l).map_err(|e| e.to_string()))));
    for (n, (file, row)) in all.into_iter().enumerate() {
        let row = row.and_then(|v| serde_json::from_value::<Row>(v).map_err(|e| e.to_string()));
        if let Err(e) = row.and_then(|r| out.take(&r)) {
            why.push(format!(
                "{file}: {e} (entry {} of the labels, left out)",
                n + 1
            ));
        }
    }
    (out, why.join("\n"))
}

// `row` added to the record under `common`.
//
// # Errors
// The file's path and the write's error.
pub fn add(common: &Path, row: &Row) -> Result<(), String> {
    let _lists = crate::pool_hold::lock::taken(common)?;
    let path = common.join(FILE);
    let line = serde_json::to_string(row).unwrap_or_default() + "\n";
    let mut open = std::fs::OpenOptions::new();
    let file = open.create(true).append(true).open(&path);
    file.and_then(|mut f| f.write_all(line.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests;
