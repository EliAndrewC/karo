// The dispatch: a pick's brief run and its builder started, with the move it leaves.

use super::*;

// The dispatch (see the module's comment) of `pick` ([`pick`]'s) at `now`, where the run list stands: its brief is run and its
// builder started, with one [`DISPATCHED`] move. A brief refused or a start failed writes a [`REFUSED`] move naming the [`heads`]
// it was refused under and the `step` it stopped at. An `owed` line goes with it: for a refused brief once, when the task has
// been refused past [`refused::FREE_S`]; for a launch's end, its tree released or kept, each time ([`launch`]). That line is
// [`INFO`], since the runner tries again itself. `env` names the programs (`super::PROGRAM`, `super::builder::SHELL`). Nothing is
// done under a test with no program named (`super::program`). The move of a task whose tree is held already says how many builders the
// hold had before ([`stopped::BEFORE`]). Returns the lines written.
#[must_use]
pub fn next(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    pick: Option<(String, String)>,
) -> Vec<Value> {
    let (Some((name, cmd)), Some(run)) = (pick, karo_lane::pool_hold::run::dispatching(common))
    else {
        return Vec::new();
    };
    let Some(program) = super::super::program(env, crate::gate::exe().is_none()) else {
        return Vec::new();
    };
    // a lane repair is dispatched by one path: it is passed over while the path that filed it dispatches it, and once that has
    // (`pick` was read before either); the next sweep's walk reads it as the runner's
    let turn = repair_of(&name).map(|r| (r, one_path::turn(common, r, 0.0)));
    if let Some((r, held)) = &turn {
        if held.is_none()
            || karo_queue::builder_queue::repairs::runner_owned(common)
                .iter()
                .any(|o| o == r)
        {
            return Vec::new();
        }
    }
    let unstarted = |u: launch::Unlaunched| {
        let why = u.why;
        let mut mv = json!({"move": REFUSED, "task": name, "run": run.utc, "said": why, "heads": heads(common), "step": u.step});
        if u.step == launch::LAUNCH {
            mv["tries"] = json!(launch::TRIES);
        }
        if let Some(t) = &u.released {
            mv["released"] = json!(t.to_string_lossy());
        }
        // a launch's end (its tree released or kept) is said every time, a brief's refusal once, past the bound
        let stands = u.step == launch::BRIEF && karo_lane_facts::builder_brief::stands(&why);
        if stands {
            mv[refused::STANDS] = json!(true);
        }
        let stood = if u.step == launch::BRIEF {
            let Some(minutes) = refused::minutes_owed(common, env, now, (&run.utc, &name), stands)
            else {
                return Vec::from_iter(log::written(common, now, moves::MOVE, &mv));
            };
            mv[refused::TOLD] = json!(true);
            format!("has started no builder in {minutes:.0} minutes")
        } else {
            "did not start a builder".to_owned()
        };
        let then = if stands {
            "no time clears it, so it is passed over and the next tasks briefed: mend its task's line, or split it".to_owned()
        } else if run.stands_in() {
            format!("it tries it again itself, less often each time; brief it by hand: {cmd}")
        } else {
            format!("it tries it again a minute on, or at once once staging or the coordinator's HEAD moves; brief it by hand: {cmd}")
        };
        let line =
            format!("lane: the runner's brief of the run list's {name} {stood} - {why}; {then}");
        let owed = json!({"why": WHY, "task": name, "line": line, INFO: true});
        said(common, now, &owed, &mv)
    };
    // the task's briefing lock is held from before its brief to after its dispatch line, so that a hand brief of it between the
    // two is refused (`run_held::enter`); it is let go when this returns
    let briefing = launch::briefing(common, env, &name, karo_gate_task_base::run_held::BRIEFS);
    // and while a hand brief of it, or another command, has that lock, none is started
    if briefing.missed() {
        return unstarted(launch::Unlaunched::brief(resume::MISSED.to_owned()));
    }
    // read before the brief adds its own line
    let before = stopped::before(common, &name);
    let mut mv = match started(common, env, &program, (&name, &cmd), "") {
        Ok(mv) => mv,
        Err(why) => return unstarted(why),
    };
    if before > 0 {
        mv[stopped::BEFORE] = json!(before);
    }
    dispatched(common, now, mv, &run.utc)
}

// Runs the brief `cmd` of the run list's `name` ([`brief_as`]) and starts its builder in the block's tree as `program` on
// [`prompt`], with `then` (a RESUME line, [`resume`]) after it. Returns the [`DISPATCHED`] move's fields but its `run`, its brief
// command (`cmd`) among them, so the runner can brief it again; or why none started, and at which step. A launch that started
// nothing is tried once more. Then the tree the brief took is released, except one its task held before the brief, a resume's, or
// one a live builder works under this very hold ([`launch`]).
pub(super) fn started(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    program: &str,
    (name, cmd): (&str, &str),
    then: &str,
) -> Result<Value, launch::Unlaunched> {
    // the account is chosen before the brief takes a tree, so a refused one holds none
    let account = super::super::account::at_dispatch(common, env)
        .map_err(|why| launch::Unlaunched::brief(format!("refused: {why}")))?;
    if let Some(why) = super::super::account::research::refused(common, env, &account, name) {
        return Err(launch::Unlaunched::brief(format!("refused: {why}")));
    }
    let before = launch::held(common);
    let (block, tree) = brief_as(common, env, cmd, None)
        .map_err(|why| launch::Unlaunched::brief(format!("refused: {why}")))?;
    let mark = marker(name);
    let mut argv = command(program);
    argv.extend(super::super::builder::flags(env("HOME").as_deref(), &tree));
    let on = model::of(common, &tree, &log::read(common), name);
    let effort = match on.model {
        Some(_) if on.mends.is_some() => Some(model::mends::effort(common)),
        Some(_) => Some(model::effort(common)),
        None => effort::of(common, name),
    };
    argv.extend(
        effort
            .iter()
            .flat_map(|e| ["--effort".to_owned(), (*e).to_owned()]),
    );
    argv.extend(
        on.model
            .iter()
            .flat_map(|m| ["--model".to_owned(), (*m).to_owned()]),
    );
    let told = on.mends.or(on.marked).unwrap_or_default();
    let about = handed::about(&block, &tree);
    let fed = format!("{}{about}{told}{then}", prompt(&block, name));
    // launched under the pool's turn, refused where a live builder the runner launched works the tree
    let go = || super::super::alone::start(common, &tree, &mark, &argv, (&fed, &account));
    // tried once more where the first started nothing
    let sent = match go().or_else(|first| go().map_err(|second| (first, second))) {
        Ok(sent) => sent,
        Err((first, second)) => {
            let own = [&first, &second]
                .iter()
                .any(|u| launch::own_hold(common, &tree, u));
            let kept = launch::kept(!then.is_empty(), before.contains(&tree), own);
            let at = (block.as_str(), tree.as_path());
            return Err(launch::unlaunched(common, env, at, (&first, &second), kept));
        }
    };
    let report = report_of(common, &block).map(|p| p.to_string_lossy().into_owned());
    let mut mv = json!({"move": DISPATCHED, "task": name, "pid": sent.pid, "agent_log": sent.log.to_string_lossy(), FIELD: tree.to_string_lossy(), "marker": mark, "report": report, "cmd": cmd});
    if let Some(e) = effort {
        mv[effort::FIELD] = json!(e);
    }
    if let Some(m) = on.model {
        mv[model::FIELD] = json!(m);
    }
    if let Some(arm) = on.arm {
        mv[model::ARM] = json!(arm);
    }
    account.note(&mut mv);
    if let Some(one) = env(super::super::account::ONE) {
        mv[super::super::account::FIELD] = json!(one);
    }
    Ok(mv)
}

// The [`DISPATCHED`] move `mv` under the run list set at `run` written at `now`; the line written.
pub(super) fn dispatched(common: &Path, now: &str, mut mv: Value, run: &str) -> Vec<Value> {
    mv["run"] = json!(run);
    Vec::from_iter(log::written(common, now, moves::MOVE, &mv))
}
