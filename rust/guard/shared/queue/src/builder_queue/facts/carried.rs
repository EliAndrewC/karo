// WHAT A BRANCH HOLDS, CARRIED OVER ITS MOVES, in the lane's runner. A hand-in moves `staging` by a few commits, and each reading after it asked
// git again of every old commit that the open repairs name, a walk through the history (S3496). So what was asked of a branch is kept with the
// commit it stood at, and where it stands on from there the commits it gained are listed: one of those asked is held since, and no other
// answer can have changed. A branch that was set back is asked afresh.
// PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::held_as_told;

// What is told of one branch: the commit it stood at, the commits asked of it, and those it held.
#[derive(Clone, Default)]
struct Told {
    at: String,
    asked: BTreeSet<String>,
    held: BTreeSet<String>,
}

// By the repository and the branch. What is asked is what the lane's records name, which grow by a few commits a day.
static TOLD: Mutex<BTreeMap<(PathBuf, String), Told>> = Mutex::new(BTreeMap::new());

// A question of git, `None` where it failed.
type Git<'a> = &'a dyn Fn(&[&str]) -> Option<String>;

// [`super::held_by_each`] of `asks`, `git` answering.
pub(super) fn held(clone: &Path, git: Git, asks: &[(&str, Vec<&str>)]) -> Vec<BTreeSet<String>> {
    let common = crate::builder_queue::common_of(clone);
    let told = || TOLD.lock().unwrap_or_else(PoisonError::into_inner);
    let now: Vec<(String, Told)> = asks
        .iter()
        .map(|(rev, _)| {
            // a name that stands at no commit is asked by itself and not kept
            let at = karo_os::ref_tips::id(clone, rev).unwrap_or_default();
            let was = told().get(&(common.clone(), (*rev).to_owned())).cloned();
            let now = was.filter(|_| !at.is_empty()).and_then(|t| on(t, &at, git));
            let fresh = || Told {
                at,
                ..Told::default()
            };
            ((*rev).to_owned(), now.unwrap_or_else(fresh))
        })
        .collect();
    let new: Vec<(&str, Vec<&str>)> = asks
        .iter()
        .zip(&now)
        .map(|((rev, commits), (_, t))| {
            let new = commits.iter().copied().filter(|c| !t.asked.contains(*c));
            let at = if t.at.is_empty() { *rev } else { t.at.as_str() };
            (at, new.collect())
        })
        .collect();
    let (more, whole) = held_as_told(git, &new);
    let new: Vec<Vec<String>> = new
        .into_iter()
        .map(|(_, cs)| cs.into_iter().map(str::to_owned).collect())
        .collect();
    let now = now.into_iter().zip(new).zip(more).zip(asks);
    now.map(|((((rev, mut t), new), more), (_, commits))| {
        t.asked.extend(new);
        t.held.extend(more);
        let ours = commits.iter().filter(|c| t.held.contains(**c));
        let ours = ours.map(|c| (*c).to_owned()).collect();
        // what was made over a git that failed answers this ask alone
        if whole && !t.at.is_empty() {
            told().insert((common.clone(), rev), t);
        }
        ours
    })
    .collect()
}

// `t` as it is with its branch at `at`, by the commits it gained; none where it lost one, or git gave no answer.
fn on(mut t: Told, at: &str, git: Git) -> Option<Told> {
    if t.at == at {
        return Some(t);
    }
    let range = format!("{}...{at}", t.at);
    let said = git(&["rev-list", "--left-right", &range])?;
    let gained: Option<BTreeSet<&str>> = said.lines().map(|l| l.strip_prefix('>')).collect();
    let gained = gained?;
    // an ask may be a short name, and one of nothing is held by no branch
    let of = |c: &&String| {
        let next = gained.range(c.as_str()..).next();
        !c.is_empty() && next.is_some_and(|g| g.starts_with(c.as_str()))
    };
    let new: Vec<String> = t.asked.iter().filter(of).cloned().collect();
    t.held.extend(new);
    at.clone_into(&mut t.at);
    Some(t)
}

#[cfg(test)]
mod tests;
