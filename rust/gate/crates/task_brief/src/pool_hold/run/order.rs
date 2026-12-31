// PROCESS: BUILDER_SCHEDULING_POLICY.rank_order
// THE ORDER OF THE PRIORITY'S LIST, given to it at each write that puts a name on it. WHY AT THE WRITE: the first names of the list go first
// at every wait too, and those are read below the crate that knows a task's number (`karo_lane::pool_hold::first`). Whoever was put on it last
// went first before, whatever it saves.
//
// - The GM's own names, as they stand, one just put first at their head: marked with his words (`make prioritize NAMED=`, `make pool-start GM=`), filed
//   `PRIORITY=first`, which says that his words call it one, or quoting him in its line (`karo_queue::builder_queue::called_out`), less one whose filing
//   said that they do not (`karo_lane::pool_hold::named`).
// - The tasks that take a refused step out of every builder, the one of the most minutes a day first ([`removals`]).
// - The rest by their number, the higher first (`policy::place`), of two alike the older. A feature's form is no part of it here: that moves with
//   the trees held at the moment.
//
// What a name waits on stays ahead of it, and so goes with it. A name with no open box on the branch read has no number and stands last, as does one
// that another put on the list while this was read, until the next write.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use karo_gate_core::record::repo::git_show;
use karo_lane::pool_hold::named;
use karo_queue::builder_queue::called_out;
use karo_queue::builder_queue::policy::ahead::Lines;
use karo_queue::builder_queue::policy::place::{self, Worth};
use karo_queue::builder_queue::policy::{self, run};
use karo_records::features::{task_file, task_view, waits};
use serde_json::Value;

use crate::builder_tree::Pool;

// The list of builders' steps, whose rows name the tasks that take the refused ones out.
const STEPS: &str = "rust/gate/crates/checks/builder-steps.json";

// A task as the lists name it, `standalone S9` or `529 T05`, by the id its row gives, `S9` or `F529.T05`.
#[must_use]
pub fn listed(id: &str) -> String {
    match id.split_once('.') {
        Some((feature, task)) => format!("{} {task}", feature.trim_start_matches('F')),
        None => format!("standalone {id}"),
    }
}

// Each task that a refused row of the steps' list `text` names, the one whose rows take the most minutes a day first.
// PROCESS: BUILDER_STEP_WEIGHED.refused_taken_out_next
fn removals(text: &str) -> Vec<String> {
    let whole: Value = serde_json::from_str(text).unwrap_or_default();
    let mut minutes: BTreeMap<String, f64> = BTreeMap::new();
    for r in whole["steps"].as_array().into_iter().flatten() {
        let stands = r["judged"]["verdict"] == "refuse" && r["state"] != "out";
        if let Some(task) = r["task"].as_str().filter(|_| stands) {
            *minutes.entry(listed(task)).or_default() +=
                r["minutes_day"].as_f64().unwrap_or_default();
        }
    }
    let mut out: Vec<(String, f64)> = minutes.into_iter().collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.into_iter().map(|(name, _)| name).collect()
}

// The type in the own file of a task just filed, `name` under the tree at `root`, which no branch holds yet.
fn type_in(root: &Path, name: &str) -> Option<String> {
    let (key, id) = name.split_once(' ')?;
    let dir = karo_gate_task_base::place::spec_dir(root, key)?;
    let text = task_view::own_text(&dir, id);
    task_file::read(&format!("{id}.md"), &text).ok()?.work_type
}

// Why a name stands where it does.
enum Why {
    Own,
    Removal(usize),
    // Its number, and what it is made of.
    Number(u64, String),
}

// What places each name, read before the lists are locked, since git takes seconds under load.
pub struct Order {
    why: BTreeMap<String, Why>,
    // What each waits on, of the names read.
    waits: BTreeMap<String, Vec<String>>,
}

impl Order {
    // The places of `names` in `p`'s clone, their lines read through `lines`; `filed` is one just filed, from the tree at its path.
    pub fn read(
        p: &Pool,
        lines: &mut Lines<'_>,
        names: &BTreeSet<String>,
        filed: Option<(&Path, &str)>,
    ) -> Self {
        let policy = policy::read(&p.clone).policy;
        let points = policy.points.unwrap_or_default();
        let mut marked = named::filed(&p.common, named::FILED_FIRST);
        marked.extend(named::read(&p.common).into_iter().map(|n| n.name));
        let off = named::filed(&p.common, named::PUT_OFF);
        let steps = git_show(&p.clone, *karo_text::names::STAGING, STEPS).unwrap_or_default();
        let removals = removals(&steps);
        let split = |n: &String| {
            let (key, id) = n.split_once(' ')?;
            Some((key.to_owned(), id.to_owned()))
        };
        lines.keys = names.iter().filter_map(split).map(|(k, _)| k).collect();
        let age = |n: &String| split(n).and_then(|(_, id)| place::filed(&id));
        let newest = names.iter().filter_map(age).max().unwrap_or(0);
        let mut out = Self {
            why: BTreeMap::new(),
            waits: BTreeMap::new(),
        };
        for name in names {
            let Some((key, id)) = split(name) else {
                // a lane repair, which the ranking puts before every list
                out.why.insert(name.clone(), Why::Own);
                continue;
            };
            let title = lines.boxed(&key, &id).map(|(_, t)| t);
            let quoted = |t: &String| !called_out::quoted(t).is_empty() && !off.contains(name);
            let own = marked.contains(name) || title.as_ref().is_some_and(quoted);
            if own {
                out.why.insert(name.clone(), Why::Own);
            } else if let Some(n) = removals.iter().position(|r| r == name) {
                out.why.insert(name.clone(), Why::Removal(n));
            } else if let Some(title) = title {
                let perf = waits::perf_tagged(&title);
                let new = filed.filter(|(_, f)| f == name);
                let worth = match new.and_then(|(root, _)| type_in(root, name)) {
                    Some(types) => Worth::of(&title, &types, perf),
                    None => run::worth_of(&p.clone, &key, &id, &title, perf),
                };
                let (n, said) = worth.number(&points, age(name).map_or(0, |n| newest - n));
                out.why.insert(name.clone(), Why::Number(n, said));
            }
            let ahead = lines.ahead(&key, &id).into_iter();
            let ahead = ahead.map(|(k, w, _)| format!("{k} {w}"));
            out.waits.insert(name.clone(), ahead.collect());
        }
        out
    }

    // `names` in their order (the module's doc).
    #[must_use]
    pub fn of(&self, names: Vec<String>) -> Vec<String> {
        let mut by: Vec<(usize, &String)> = names.iter().enumerate().collect();
        by.sort_by_key(|(at, n)| {
            let (slot, number, within) = match self.why.get(*n) {
                Some(Why::Own) => (0, 0, *at),
                Some(Why::Removal(nth)) => (1, 0, *nth),
                Some(Why::Number(number, _)) => (2, *number, 0),
                None => (3, 0, *at),
            };
            let (key, id) = n.split_once(' ').unwrap_or(("", n));
            let digits: String = id.chars().filter(char::is_ascii_digit).collect();
            let older = digits.parse::<u64>().unwrap_or_default();
            (slot, Reverse(number), within, key, older, id)
        });
        let by: Vec<&String> = by.into_iter().map(|(_, n)| n).collect();
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for n in &by {
            self.put(n, &by, &mut seen, &mut out);
        }
        out
    }

    // `name` onto `out` behind what it waits on of the names `by`, each once.
    fn put<'a>(
        &self,
        name: &'a String,
        by: &[&'a String],
        seen: &mut BTreeSet<&'a String>,
        out: &mut Vec<String>,
    ) {
        if !seen.insert(name) {
            return;
        }
        if let Some(waits) = self.waits.get(name) {
            for w in by.iter().filter(|w| waits.contains(**w)) {
                self.put(w, by, seen, out);
            }
        }
        out.push(name.clone());
    }

    // Why `name` stands where it does, as a reader is told it.
    #[must_use]
    pub fn said(&self, name: &str) -> String {
        match self.why.get(name) {
            Some(Why::Own) => "the GM's own, ahead of the rest".to_owned(),
            Some(Why::Removal(_)) => {
                "it takes a refused step out, behind the GM's own alone".to_owned()
            }
            Some(Why::Number(_, said)) => format!(
                "by its {said}, behind the GM's own; make prioritize NAMED=\"<the GM's words>\" marks one of his"
            ),
            None => "last, its line on no branch read yet".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
