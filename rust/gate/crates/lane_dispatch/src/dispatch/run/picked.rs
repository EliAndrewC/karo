// The runner's walk: which task of the run list, or of the ranking, a free tree is given next.

use super::*;

// The run list's next task as `make builder-next` would hand it a free tree now: its name and its `make builder-brief` command,
// where the run list stands and the pick is one of its tasks; none otherwise. A task `back` names ([`held_back`]) is passed over.
// `keyed`, for builders on an API key with budget left, walks past a soft cap's pause (`crate::offer::runner_pause`).
#[must_use]
pub fn pick(common: &Path, back: &[String], keyed: bool) -> Option<(String, String)> {
    pick_beside(common, back, &[], keyed)
}

// [`pick`] with the sweep's starts `under` way beside it, each of which has its place ([`places`]).
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub(super) fn pick_beside(
    common: &Path,
    back: &[String],
    under: &[String],
    keyed: bool,
) -> Option<(String, String)> {
    let kept = karo_lane::lane_log::tail::on();
    pick_as(common, (back, under), keyed, kept)
}

// [`pick`], its walk kept where `kept`: the runner, which keeps its logs in memory, keeps its walk so too, and a poll that finds nothing
// changed walks nothing.
fn pick_as(
    common: &Path,
    (back, under): (&[String], &[String]),
    keyed: bool,
    kept: bool,
) -> Option<(String, String)> {
    let run = karo_lane::pool_hold::run::dispatching(common)?;
    let held = |p: &karo_queue::handout::Pick| holds(back, p);
    let walk = || crate::offer::free_verdict(common, &held, under, keyed);
    let verdict = if kept {
        let tree = crate::git::pool_tree(common);
        policy::kept::verdict(&tree, &ground(common, (back, under), keyed), walk)
    } else {
        walk()
    };
    of_verdict(verdict, &run)
}

// The name the runner's kept walk picks, for the offer's tests.
#[cfg(test)]
pub(crate) fn pick_kept(common: &Path, back: &[String]) -> Option<String> {
    pick_as(common, (back, &[]), false, true).map(|(n, _)| n)
}

// What a walk holding `back` back reads that the ranking's print does not hold (`policy::kept::verdict`): those names, the starts `under` way, whether the pool
// is paused for the runner, the builder count, which a living sampler lowers and raises, which trees stand on disk, and what the
// processes alive say, the trees held idle and the stopped builders to brief again. All else it reads is a file or a ref of the print.
fn ground(common: &Path, (back, under): (&[String], &[String]), keyed: bool) -> String {
    let trees = karo_text::builder_pool::read(common);
    let there: Vec<bool> = trees.iter().map(|t| t.tree.is_dir()).collect();
    let idle = karo_queue::handout::idle::held_idle_in(common, &super::super::proc(), &trees);
    let due: Vec<String> = stopped::due(common).iter().map(Stopped::name).collect();
    let paused = crate::offer::runner_pause(common, keyed);
    let builders = karo_queue::builder_queue::builders(Some(&crate::git::pool_tree(common)));
    format!("{back:?} {under:?} {paused:?} {keyed} {builders} {there:?} {idle:?} {due:?}")
}

// Whether the names `back` ([`held_back`]) hold back the pick `p`: a task by its `<feature> <task>`, a lane repair by its own
// name `<feature> <tasks> (repair <id>)`. The two never hold back each other: a repair of a task is not that task.
#[must_use]
pub fn holds(back: &[String], p: &karo_queue::handout::Pick) -> bool {
    if p.repair {
        let name = format!("{} {} (repair ", p.key, p.tasks.join(","));
        return back.iter().any(|b| b.starts_with(&name));
    }
    p.tasks
        .iter()
        .any(|t| back.contains(&format!("{} {t}", p.key)))
}

// What [`held_back`] compares: the coordinator's `HEAD` and `staging`'s tip under `common`, as `git rev-parse` prints them (a name
// it cannot read printed as given, so an unread pair still compares equal).
#[must_use]
pub fn heads(common: &Path) -> String {
    let tree = crate::git::pool_tree(common);
    let out =
        karo_gate_core::spawn::output(std::process::Command::new("git").arg("-C").arg(&tree).args(
            [
                "rev-parse",
                "HEAD",
                karo_project::text("refs/heads/{branches.staging}"),
            ],
        ));
    out.map(|o| {
        String::from_utf8_lossy(&o.stdout)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    })
    .unwrap_or_default()
}

// The back-off: the tasks of the lane's `lines` whose last [`REFUSED`] move under the run list set at `run` is under `retry_s`
// old at `now` (epoch seconds) and names the same `heads` as now; the rest are briefed again. A refusal no time clears
// ([`refused::STANDS`]) is held back until the heads move, whatever its age, since only an edit of the task's lines clears it.
//
// UNDER THE STAND-IN FOR A LIST (`karo_lane::pool_hold::run::STAND_IN`) a task refused more than [`FREE_TRIES`] times since its last
// builder started waits twice as long after each refusal, up to [`BACK_MAX_S`], whatever the heads do. A list names a few tasks, all
// wanted now; the ranking holds hundreds, `staging` moves every few minutes, and the tasks no brief takes would be asked again
// at each move before the walk came to one that can start.
#[must_use]
pub fn held_back(lines: &[Value], run: &str, now: f64, retry_s: f64, heads: &str) -> Vec<String> {
    // each task's last refusal, and how many there were since its last builder started
    let mut last: Vec<(&str, &Value, i32)> = Vec::new();
    let moved = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["run"] == run);
    for l in moved {
        let task = l["task"].as_str().unwrap_or_default();
        let at = last.iter().position(|(t, ..)| *t == task);
        if l["move"] == REFUSED {
            let n = at.map_or(0, |i| last.remove(i).2);
            last.push((task, l, n + 1));
        } else if let Some(i) = at.filter(|_| l["move"] == DISPATCHED) {
            last[i].2 = 0;
        }
    }
    let slow = run == karo_lane::pool_hold::run::STAND_IN;
    last.into_iter()
        .filter(|(_, l, n)| {
            let at = l["utc"].as_str().and_then(karo_os::iso::parse);
            let age = now - at.unwrap_or(0.0);
            let same = l["heads"] == heads;
            if slow && *n > FREE_TRIES {
                let wait = retry_s * 2_f64.powi(n - FREE_TRIES);
                return age < wait.min(BACK_MAX_S) || (same && l[refused::STANDS] == true);
            }
            same && (age < retry_s || l[refused::STANDS] == true)
        })
        .map(|(t, ..)| t.to_owned())
        .collect()
}

// How many refusals in a row a task of the ranking has before its wait grows ([`held_back`]): a refusal that a hand-in or another
// brief clears has cleared by then.
// PROCESS: GUESS
const FREE_TRIES: i32 = 3;
// The longest wait, in seconds, of a task of the ranking refused again and again: ten minutes, after which its refusal is said to the
// session too ([`refused::FREE_S`]), so that one put first of all is not left longer. A brief takes about half a minute, so four such
// tasks take a fifth of the sweeps' time.
// PROCESS: GUESS
const BACK_MAX_S: f64 = 600.0;

// The run list's pick of verdict `v` ([`listed`]), none for a verdict that is no idle one.
#[must_use]
pub fn of_verdict(v: Option<Verdict>, run: &Run) -> Option<(String, String)> {
    match v {
        Some(Verdict::Idle(i)) => listed(&i, run),
        _ => None,
    }
}

// The pick of `idle` where `run` lists it by name: the first task's brief. A lane repair the
// walk names is taken too, listed or not, since the ranking keeps every one owed ahead of the list. It goes by its name, as `477
// T455 (repair r492)` (`karo_queue::builder_queue::policy::run::runner_name`), the walk's `, a FRESH builder` dropped. The
// session's offers pass a repair over as the runner's while the runner lives, so one not taken here would have no one to start
// it.
#[must_use]
pub fn listed(idle: &Idle, run: &Run) -> Option<(String, String)> {
    let (name, cmd) = match idle.unlisted.first() {
        _ if idle.pick.repair => (
            idle.tasks.trim_end_matches(", a FRESH builder").to_owned(),
            idle.command.clone(),
        ),
        Some(u) => (u.tasks.clone(), u.command.clone()),
        None => (idle.tasks.clone(), idle.command.clone()),
    };
    let ours = idle.pick.repair || run.takes(&name);
    (ours && cmd.starts_with("make builder-brief ")).then_some((name, cmd))
}
