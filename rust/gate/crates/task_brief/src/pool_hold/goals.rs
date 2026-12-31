// PROCESS: `POOL_TREES_KEPT_BUSY.out_of_work_checked`
// `karo-gate goals`: the goals the GM set, in their own words, each with the features and tasks that serve it and how one sees that it is
// reached; and the check of them that is owed when the work runs out (`docs/process/question-lists/out-of-work.md`).
//
// `make goals` prints of each goal what a program can tell: its open tasks by what keeps them, and what each of those waits on, to the end of
// the chain. `GOAL="<words>" BY="532 S2117" SEEN="<how>"` keeps one, or changes the one of those words; `DROP=<n>` takes one off;
// `ANSWER="1: reached, <what was seen>; 2: open, <what it still needs>"` writes down the check, and prints what the GM is told of it.
//
// They stand in a file of their own and not in the designated work's: that record ends with the week, and `WORK=` sets it anew, while a goal
// stands until it is reached or the GM withdraws it. `make designate GOAL=` is another thing, the words its tasks are searched by.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use karo_queue::builder_queue::policy::designated::names;
use karo_queue::builder_queue::policy::goal::{startable, Serving};
use karo_queue::builder_queue::policy::run::{feature, mark, Mark};
use karo_queue::builder_queue::{memo, policy};
use karo_records::features::lookup::{dead_waits, is_feature_id, is_task_id};
use serde::{Deserialize, Serialize};

use crate::builder_tree::{pool, refused, Pool};
use crate::reply;

// The record, in the git common directory.
pub const FILE: &str = "pool-goals.json";
// The checklist, from the root.
pub const PAGE: &str = "docs/process/question-lists/out-of-work.md";
// How many tasks one reason names before the rest are counted.
// PROCESS: GUESS
const NAMED: usize = 8;

// One goal.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Goal {
    pub words: String,
    // The features and tasks that serve it, named as the designated work names them.
    pub by: Vec<String>,
    // How one sees that it is reached.
    pub seen: String,
    #[serde(default)]
    pub reached: bool,
    // What the last check found of it.
    #[serde(default)]
    pub found: String,
}

// The goals kept, when they were last checked, and what was answered where none was kept.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Goals {
    pub goals: Vec<Goal>,
    #[serde(default)]
    pub checked: String,
    #[serde(default)]
    pub none: String,
}

impl Goals {
    // The last check's result in one sentence, as the GM is told it.
    #[must_use]
    pub fn result(&self) -> String {
        if self.goals.is_empty() {
            return format!("no goal is kept; checked {}: {}", self.checked, self.none);
        }
        let each = self.goals.iter().map(|g| {
            let how = if g.reached { "reached" } else { "open" };
            format!("\"{}\" {how}, {}", g.words, g.found)
        });
        let each: Vec<String> = each.collect();
        format!("the goals, checked {}: {}", self.checked, each.join("; "))
    }
}

// The goals kept under `common`; none where nothing readable is there.
#[must_use]
pub fn read(common: &Path) -> Goals {
    let text = std::fs::read_to_string(common.join(FILE)).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

// `goals` written under `common`, whole or not at all.
//
// # Errors
// The file's path and why it could not be written.
pub fn write(common: &Path, goals: &Goals) -> Result<(), String> {
    let at = common.join(FILE);
    let scratch = common.join(format!("{FILE}.{}.tmp", std::process::id()));
    std::fs::write(&scratch, serde_json::json!(goals).to_string() + "\n")
        .and_then(|()| std::fs::rename(&scratch, &at))
        .map_err(|e| format!("{}: {e}", at.display()))
}

// `karo-gate goals` from `cwd`, its words read from `GOALS_GOAL`, `_BY`, `_SEEN`, `_DROP` and `_ANSWER`.
#[must_use]
pub fn cli(cwd: &Path) -> Reply {
    let var = |k: &str| std::env::var(format!("GOALS_{k}")).unwrap_or_default();
    run(cwd, &var, &karo_gate_core::record::repo::utc_now())
}

// The verb over the clone of `cwd` at `utc`, its words by `var`.
fn run(cwd: &Path, var: &dyn Fn(&str) -> String, utc: &str) -> Reply {
    let p = match pool(cwd) {
        Ok(p) => p,
        Err(no) => return refused(format!("goals: {no}\n")),
    };
    let word = |k: &str| var(k).trim().to_owned();
    let was = read(&p.common);
    let mut now = was.clone();
    let turned = match (word("GOAL"), word("DROP"), word("ANSWER")) {
        (g, d, a) if [&g, &d, &a].iter().filter(|w| !w.is_empty()).count() > 1 => {
            Err("GOAL=, DROP= and ANSWER= each go alone".to_owned())
        }
        (g, _, _) if !g.is_empty() => kept(&p, &mut now, &g, (&word("BY"), &word("SEEN"))),
        (_, d, _) if !d.is_empty() => dropped(&mut now, &d),
        (_, _, a) if !a.is_empty() => answered(&mut now, &a, utc),
        _ => Ok(String::new()),
    };
    let said = match turned {
        Ok(said) => said,
        Err(why) => return refused(format!("goals: {why}; nothing written\n")),
    };
    if now != was {
        if let Err(e) = write(&p.common, &now) {
            return reply(String::new(), format!("goals: not written - {e}\n"), 1);
        }
    }
    let out = if said.is_empty() {
        listed(&p, &now)
    } else {
        said
    };
    reply(out, String::new(), 0)
}

// The goal of `words` kept in `goals`, served `by` and `seen` so; one of the same words is changed, and is open again.
fn kept(
    p: &Pool,
    goals: &mut Goals,
    words: &str,
    (by, seen): (&str, &str),
) -> Result<String, String> {
    if seen.is_empty() {
        return Err(
            "a goal says how one sees that it is reached: SEEN=\"<how>\" beside GOAL=".to_owned(),
        );
    }
    let by = names(by)?;
    for n in &by {
        let there = if n.contains(' ') {
            mark(&p.clone, n) != Mark::Absent
        } else {
            feature(&p.clone, n).is_some()
        };
        if !there {
            return Err(format!("BY= names {n}, which is no task or feature here"));
        }
    }
    let goal = Goal {
        words: words.to_owned(),
        by,
        seen: seen.to_owned(),
        ..Goal::default()
    };
    match goals.goals.iter_mut().find(|g| g.words == words) {
        Some(g) => *g = goal,
        None => goals.goals.push(goal),
    }
    Ok(format!(
        "goals: kept, {} in all - make goals lists them\n",
        goals.goals.len()
    ))
}

// The goal numbered `n` taken off `goals`.
fn dropped(goals: &mut Goals, n: &str) -> Result<String, String> {
    let at = at(goals, n)?;
    let gone = goals.goals.remove(at);
    Ok(format!(
        "goals: \"{}\" taken off; those after it move up one number\n",
        gone.words
    ))
}

// The place in `goals` of the number `n`, from 1.
fn at(goals: &Goals, n: &str) -> Result<usize, String> {
    let of = n.trim().parse::<usize>().ok();
    let of = of.and_then(|n| n.checked_sub(1));
    of.filter(|i| *i < goals.goals.len())
        .ok_or_else(|| format!("{} is no goal's number (make goals)", n.trim()))
}

// The check of `goals` as `ANSWER=` gives it, each goal not yet reached answered; what the GM is told.
fn answered(goals: &mut Goals, answer: &str, utc: &str) -> Result<String, String> {
    if goals.goals.is_empty() {
        answer.clone_into(&mut goals.none);
    } else {
        let mut said = BTreeSet::new();
        for part in answer.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            let form = || {
                format!("ANSWER=\"{part}\" is not \"<n>: reached|open, <what was seen>\", several between `;`")
            };
            let (n, rest) = part.split_once(':').ok_or_else(form)?;
            let i = at(goals, n)?;
            let (how, found) = rest.split_once(',').ok_or_else(form)?;
            let (how, found) = (how.trim(), found.trim());
            if !["reached", "open"].contains(&how) || found.is_empty() {
                return Err(form());
            }
            goals.goals[i].reached = how == "reached";
            found.clone_into(&mut goals.goals[i].found);
            said.insert(i);
        }
        let left = goals.goals.iter().enumerate();
        let left = left.filter(|(i, g)| !g.reached && !said.contains(i));
        let left: Vec<String> = left.map(|(i, _)| (i + 1).to_string()).collect();
        if !left.is_empty() {
            return Err(format!(
                "the check answers every goal not yet reached: {} not answered",
                left.join(", ")
            ));
        }
    }
    utc.clone_into(&mut goals.checked);
    Ok(format!(
        "goals: the check is written down; tell the GM: {}\n",
        goals.result()
    ))
}

// Each goal with what a program can tell of it.
fn listed(p: &Pool, goals: &Goals) -> String {
    let _memo = memo::Scope::begin();
    let mut out = String::new();
    if goals.goals.is_empty() {
        out.push_str("goals: none kept - GOAL=\"<the GM's words>\" BY=\"<feature or task> ...\" SEEN=\"<how one sees it is reached>\" keeps one\n");
    }
    if goals.goals.iter().any(|g| !g.reached) {
        let queue = Queue::read(p);
        for (i, g) in goals.goals.iter().enumerate() {
            told(&mut out, i + 1, g, &queue);
        }
    } else {
        for (i, g) in goals.goals.iter().enumerate() {
            head(&mut out, i + 1, g);
        }
    }
    if !goals.checked.is_empty() {
        let _ = writeln!(out, "goals: last checked {}", goals.checked);
    }
    let _ = writeln!(out, "goals: this is what the lists say, not whether a goal is reached: {PAGE} says how to look, ANSWER= writes it down");
    out
}

fn head(out: &mut String, n: usize, g: &Goal) {
    let _ = writeln!(
        out,
        "goals: {n}. \"{}\" - {}",
        g.words,
        if g.reached {
            format!("reached: {}", g.found)
        } else {
            format!("reached when: {}", g.seen)
        }
    );
}

// The goal `g`, its open tasks by what keeps each, and what those wait on.
fn told(out: &mut String, n: usize, g: &Goal, q: &Queue) {
    head(out, n, g);
    if g.reached {
        return;
    }
    let (mut open, mut done, mut nowhere) = (Vec::new(), 0, Vec::new());
    for name in &g.by {
        if !name.contains(' ') {
            match feature(q.clone, name) {
                Some(all) => open.extend(all.iter().map(|(id, _)| format!("{name} {id}"))),
                None => nowhere.push(name.clone()),
            }
            continue;
        }
        match mark(q.clone, name) {
            Mark::Open => open.push(name.clone()),
            Mark::Ticked => done += 1,
            Mark::Absent => nowhere.push(name.clone()),
        }
    }
    let by = if g.by.is_empty() {
        "no task or feature is named for it".to_owned()
    } else {
        format!("{} open", open.len())
    };
    let _ = writeln!(out, "goals:   {by}, {done} of the tasks named done");
    if !nowhere.is_empty() {
        let _ = writeln!(out, "goals:   in no list here: {}", nowhere.join(", "));
    }
    let seen: BTreeSet<String> = open.iter().cloned().collect();
    let ahead = q.grouped(out, "", open);
    let mut ahead: Vec<String> = ahead.into_iter().filter(|n| !seen.contains(n)).collect();
    let mut seen = seen;
    while !ahead.is_empty() {
        seen.extend(ahead.iter().cloned());
        let next = q.grouped(out, "waited on: ", std::mem::take(&mut ahead));
        ahead = next.into_iter().filter(|n| !seen.contains(n)).collect();
    }
}

// The queue as the ranking has it.
struct Queue<'a> {
    clone: &'a Path,
    ranking: policy::Ranking,
    // Each task that waits on what is nowhere, with that said.
    dead: BTreeMap<String, String>,
}

impl<'a> Queue<'a> {
    fn read(p: &'a Pool) -> Self {
        let dead = dead_waits(&p.clone).into_iter();
        let dead = dead.filter_map(|d| {
            Some((
                named(&d.task)?,
                format!(
                    "can never start: its waits-on names {}, which is nowhere here",
                    d.on
                ),
            ))
        });
        Self {
            clone: &p.clone,
            ranking: policy::ranked(&p.clone, ""),
            dead: dead.collect(),
        }
    }

    // The tasks `all` under what keeps each, a line a reason; the tasks and features the reasons name as waited on.
    fn grouped(&self, out: &mut String, lead: &str, all: Vec<String>) -> Vec<String> {
        let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let (tasks, whole): (Vec<String>, Vec<String>) =
            all.into_iter().partition(|n| n.contains(' '));
        for f in whole {
            let left = feature(self.clone, &f).map_or(0, |o| o.len());
            by.entry(format!("a feature with {left} open tasks"))
                .or_default()
                .push(f);
        }
        let (open, gone): (Vec<String>, Vec<String>) = tasks
            .into_iter()
            .partition(|n| mark(self.clone, n) == Mark::Open);
        if !gone.is_empty() {
            by.insert("done, or in no list here".to_owned(), gone);
        }
        let open = open.into_iter().map(|name| Serving {
            name,
            title: String::new(),
            waits: None,
        });
        for s in startable(open.collect(), &self.ranking) {
            let why = self.dead.get(&s.name).cloned().or(s.waits);
            let why = why.or_else(|| {
                self.passed(&s.name)
                    .map(|w| format!("could start, but is passed over: {w}"))
            });
            by.entry(why.unwrap_or_else(|| "can start".to_owned()))
                .or_default()
                .push(s.name);
        }
        let mut ahead = BTreeSet::new();
        for (why, names) in &by {
            let more = names.len().saturating_sub(NAMED);
            let more = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            let first: Vec<&str> = names.iter().take(NAMED).map(String::as_str).collect();
            let _ = writeln!(out, "goals:   {lead}{}{more} - {why}", first.join(", "));
            ahead.extend(names.iter().flat_map(|n| waited(n, why)));
        }
        ahead.into_iter().collect()
    }

    // Why the ranking passes `name` over.
    fn passed(&self, name: &str) -> Option<&str> {
        let is = |p: &&policy::Passed| {
            p.name
                .split_once(' ')
                .is_some_and(|(key, ids)| ids.split(',').any(|id| format!("{key} {id}") == name))
        };
        self.ranking.passed.iter().find(is).map(|p| p.why.as_str())
    }
}

// The reference `word` as the lists name it.
fn named(word: &str) -> Option<String> {
    names(word).ok()?.pop()
}

// What the task `name` waits on by the reason `why`; a bare `T2` is of its own feature.
fn waited(name: &str, why: &str) -> Vec<String> {
    // `held off until S1, S2 land` waits as `it waits on S1, S2` does
    let on = ["it waits on ", "held off until "].iter();
    let Some((_, on)) = on.filter_map(|w| why.split_once(w)).next() else {
        return Vec::new();
    };
    let key = name.split_once(' ').map_or(name, |(key, _)| key);
    let own = |w: &str| {
        let bare = w
            .strip_prefix('T')
            .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()));
        bare.then(|| named(&format!("{key} {w}"))).flatten()
    };
    let word = |w: &str| {
        let known = is_task_id(w) || is_feature_id(w);
        if known {
            named(w)
        } else {
            own(w)
        }
    };
    on.split([',', ' ', ':']).filter_map(word).collect()
}

#[cfg(test)]
mod tests;
