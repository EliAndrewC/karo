// PROCESS: FEATURE_TASK_CAP.late_task_split_out, FEATURE_TASK_CAP.moved_only_at_close
// WHICH TASKS OF A FEATURE COME MUCH LATER THAN THE REST OF IT, the one test of the filing and the hold, which move such a task to the
// standalone tasks, and of the look at a feature that has nothing left to work ([`Look::left`]).
//
// A task is LATE ([`Wait::Late`]) where the clock or a switch says so: its own `(waits: <time>)` or its hold ends [`DAYS`] or more from now, it
// is of a category on hold, or it waits on an open task that is late. It is only HELD ([`Wait::Held`]) where its hold is on the session, a
// question of the GM's or another feature: no tool can tell how long that is, so nothing is moved for it, and the look alone names it.
// Anything else is no wait: a hold on a run list, a pause, the filings, a price, a build or a lane batch, and a wait on a task that can be worked.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use karo_records::features::lookup::{self, At, Which};
use karo_records::features::open_work;
use karo_records::features::task_file::{self, TaskFile};
use karo_records::features::tasks::id_key;
use karo_records::features::{closed_by_status, shape, task_view, waits};
use karo_text::names::STANDALONE;

use super::category::{self, Category};
use super::on::{self, Cond};
use super::{holding, recorded, Held};

// How many days off a wait's end is for its task to come much later than the rest of its feature: a GUESS, set against the ten features
// closed before 2026-12-31, which took 0.1 to 3.5 days from their first commit to their last.
// PROCESS: GUESS
pub const DAYS: u64 = 3;

// Why a task waits for something that is not soon, in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wait {
    Late(String),
    Held(String),
}

impl Wait {
    #[must_use]
    pub fn why(&self) -> &str {
        match self {
            Self::Late(why) | Self::Held(why) => why,
        }
    }
}

// Whether the time `at`, epoch seconds, is [`DAYS`] or more from now.
#[must_use]
#[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
pub fn far(at: u64) -> bool {
    at as f64 - karo_os::iso::now() >= (DAYS * 86_400) as f64
}

// What the waits of the tasks in one tree are read from.
pub struct Look {
    root: PathBuf,
    held: Vec<Held>,
    categories: Vec<Category>,
}

impl Look {
    // Over the tree at `root`, by the holds under the git common directory `common`, none where it has none.
    #[must_use]
    pub fn new(root: &Path, common: Option<&Path>) -> Self {
        Self {
            root: root.to_path_buf(),
            held: common.map_or_else(Vec::new, recorded),
            categories: common.map_or_else(Vec::new, category::standing),
        }
    }

    // Why `task`, filed or about to be, waits for something not soon; none where it does not.
    #[must_use]
    pub fn wait(&self, task: &TaskFile) -> Option<Wait> {
        self.followed(task, &mut BTreeSet::new())
    }

    // [`Self::wait`], the tasks `seen` on the way passed over, so that two that wait on each other end.
    fn followed(&self, task: &TaskFile, seen: &mut BTreeSet<String>) -> Option<Wait> {
        if !seen.insert(task.id.clone()) {
            return None;
        }
        if let Some(at) = waits::until(&task.words()).filter(|at| far(*at)) {
            return Some(Wait::Late(format!(
                "it waits until {}",
                karo_os::iso::utc(at)
            )));
        }
        let work = open_work::of_task(task);
        if let Some(c) = self.categories.iter().find(|c| c.takes(&work)) {
            return Some(Wait::Late(format!(
                "the category {} is on hold ({} lifts it)",
                c.name,
                c.lifts()
            )));
        }
        let own = holding(&self.held, &work.name).and_then(of_hold);
        if let Some(Wait::Late(_)) = own {
            return own;
        }
        let on = task.waits_on.iter().filter_map(|id| {
            let on = self.open(id)?;
            let wait = self.followed(&on, seen)?;
            let why = format!("it waits on {}: {}", on.id, wait.why());
            Some(match wait {
                Wait::Late(_) => Wait::Late(why),
                Wait::Held(_) => Wait::Held(why),
            })
        });
        let mut on: Vec<Wait> = on.collect();
        let late = on.iter().position(|w| matches!(w, Wait::Late(_)));
        late.map(|at| on.swap_remove(at))
            .or(own)
            .or_else(|| on.into_iter().next())
    }

    // The open task `id` names, by its own file; none for a feature, and for a task that is finished or stands nowhere.
    fn open(&self, id: &str) -> Option<TaskFile> {
        let found = lookup::task(At::Tree(&self.root), id).ok()?;
        let text = std::fs::read_to_string(self.root.join(&found.path)).ok()?;
        let name = found.path.rsplit('/').next()?;
        found.open.then(|| task_file::read(name, &text).ok())?
    }

    // Whether the feature at `d` has work beside `task` that does not come much later too: an open task or a done one, `open_alone` asking for an
    // open one.
    #[must_use]
    pub fn other_work(&self, d: &Path, task: &str, open_alone: bool) -> bool {
        let files = task_view::of_dir(d);
        let mut others = files
            .iter()
            .filter(|f| id_key(task_view::own_id(f)) != id_key(task));
        others.any(|f| {
            let late = |t: &TaskFile| matches!(self.wait(t), Some(Wait::Late(_)));
            (f.open || !open_alone) && f.task.as_ref().is_ok_and(|t| !late(t))
        })
    }

    // Task `task` of the feature at `d` and each open one there that waits on it, straight or by another, in that order: as late as it is.
    #[must_use]
    pub fn with_waiters(d: &Path, task: &str) -> Vec<String> {
        let files = task_view::of_dir(d);
        let open: Vec<_> = files.iter().filter(|f| f.open).collect();
        let own = open
            .iter()
            .filter(|f| id_key(task_view::own_id(f)) == id_key(task));
        let mut all: Vec<_> = own.copied().collect();
        let mut at = 0;
        while let Some(on) = all.get(at).copied() {
            let waits = |f: &&&task_file::Listed| {
                let t = f.task.as_ref();
                !all.contains(*f) && t.is_ok_and(|t| t.waits_on.iter().any(|w| w == on.id()))
            };
            let more: Vec<_> = open.iter().filter(waits).copied().collect();
            all.extend(more);
            at += 1;
        }
        all.iter()
            .map(|f| task_view::own_id(f).to_owned())
            .collect()
    }

    // The open tasks of the feature at `d`, each with why it waits, where every one waits for something not soon and the feature has a task
    // done. None where one can be worked, and where none is open.
    fn left(&self, d: &Path) -> Option<Vec<(String, String)>> {
        let files = task_view::of_dir(d);
        let (open, done): (Vec<_>, Vec<_>) = files.iter().partition(|f| f.open);
        if open.is_empty() || (done.is_empty() && !d.join("tasks-done.md").is_file()) {
            return None;
        }
        let waiting = open.iter().map(|f| {
            let id = task_view::own_id(f);
            let wait = self.wait(f.task.as_ref().ok()?)?;
            Some((id.to_owned(), wait.why().to_owned()))
        });
        waiting.collect()
    }
}

// Why the hold `h` keeps its task from being soon, where it does.
fn of_hold(h: &Held) -> Option<Wait> {
    if let Some(at) = h.until.filter(|at| far(*at)) {
        let end = karo_os::iso::utc(at);
        return Some(Wait::Late(format!("held until {end} ({})", h.reason)));
    }
    let long = |w: &String| {
        matches!(
            on::read(w),
            Some(Cond::Session | Cond::Gm(_) | Cond::GmWord | Cond::Feature(_))
        )
    };
    let on = h.on.iter().find(|w| long(w))?;
    Some(Wait::Held(format!("held on {on} ({})", h.reason)))
}

// The feature of the hand-in `h` and its tasks.
fn of_hand_in(h: &crate::lane_log::HandIn) -> (&String, &Vec<String>) {
    (&h.feature, &h.tasks)
}

// The keys of the tasks of feature `num` that a builder's tree of the pool or a hand-in waiting on the lane holds, by the git common
// directory `common`: another feature's task is named `<feature>:T<n>` there.
#[must_use]
pub fn at_work(common: &Path, num: &str) -> BTreeSet<String> {
    let trees = karo_text::builder_pool::read(common);
    let lane = crate::lane_wake::Reading::new(common.to_path_buf());
    let trees = trees.iter().map(|t| (&t.feature, &t.tasks));
    let waiting = lane.waiting().iter().map(of_hand_in);
    let mut out = BTreeSet::new();
    for (feature, tasks) in trees.chain(waiting) {
        let own = feature.split('-').next().unwrap_or_default();
        for task in tasks {
            let (f, id) = task.split_once(':').unwrap_or((own, task));
            if f == num {
                out.insert(id_key(id));
            }
        }
    }
    out
}

// A feature with nothing left to work: its name, the ids of its open tasks, and what is said of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Idle {
    pub name: String,
    pub ids: Vec<String>,
    pub said: String,
}

// Each open feature of the tree at `root` whose every task left waits for something not soon ([`Look::left`]), with the command that closes it.
// Nothing closes by itself: whether the feature's goal is met is for the reader to say.
// PROCESS: FEATURE_TASK_CAP.moved_only_at_close
#[must_use]
pub fn idle(root: &Path, common: Option<&Path>) -> Vec<Idle> {
    let look = Look::new(root, common);
    let open = lookup::features(At::Tree(root), Which::Open).unwrap_or_default();
    let of = |f: lookup::Feature| {
        let d = root.join(&f.path);
        let number = f.name.split('-').next()?;
        let left = look.left(&d)?;
        // the lane is read for a feature that waits alone
        let at_work = common.map_or_else(BTreeSet::new, |c| at_work(c, number));
        let worked = left.iter().any(|(id, _)| at_work.contains(&id_key(id)));
        if worked || closed_by_status(&d).unwrap_or(true) {
            return None;
        }
        let each: Vec<String> = left
            .iter()
            .map(|(id, why)| format!("{id}, {why}"))
            .collect();
        let gate = shape::of(&d).ok().flatten().and_then(|now| now.phase());
        let gate = gate.map_or_else(String::new, |phase| {
            format!(
                "make feature-shape F={number} GATE=1 (its phase `{phase}` is not ended), then "
            )
        });
        let said = format!(
            "{} has nothing left to work now: {}. Where its goal is met, close it, and tell the GM without asking: {gate}make task-move F={number} TO={STANDALONE}, which moves what is left out with its holds, and make file-staged MSG=\"<subject>\". Leave it open where that is what the feature was made for",
            f.name,
            each.join("; ")
        );
        Some(Idle {
            name: f.name,
            ids: left.into_iter().map(|(id, _)| id).collect(),
            said,
        })
    };
    open.into_iter().filter_map(of).collect()
}

#[cfg(test)]
mod tests;
