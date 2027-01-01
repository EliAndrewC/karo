// A `develop` ahead of main by commits of its own that need a gate, landed with no hand-in: the snapshot holds no
// change, but its span holds an integrate repair's commit ([`super::review_only`]) or engine code
// (`karo_gate_tree::delta::is_engine`). It does not wait for the next hand-in's batch to carry them, since none may come.
//
// 1. Form. The `batch` line carries `"mode": "snapshot"`, `snapshot` D, `changes` empty, [`ALONE`] true, `engine` the engine paths
//    that `git diff origin/main D` names, and `review_only` the commits that are its own: the integrate repairs' and each
//    other commit of the span that touches an engine path, merges left out, in chain order. The rest are filings, which need no
//    gate, and a merge's diff is main's.
// 2. The gate: `make done` over the candidate, which is the lane's tree at D, with `origin/main` merged in where D does not hold it
//    (main may have moved since). It writes the attempt's file and one `run` line (`gate` `done`). A green
//    candidate is pushed to main (`crate::snapshot::direct::push`, never forced), the mirror is refreshed, main is taken into
//    `staging` ([`super::after_push`]), and the `landed` line (no hand-in, so nothing landed and no tick) and one `owed` line are
//    written. It is `make done` and not `make land` because a landing names the tasks it ticks, and nothing here is a task's; `make
//    done` is the gate that a landing runs.
// 3. A red - a merge of main that does not end clean, the gate's red, a push refused or failed - files one
//    `integrate` repair (`why` `main`, `red` or `push`; `units` what was found) and ends the batch, nothing landed. Its
//    `owed` line is [`super::filings::HELD`]'s for D, so the tip is held and said again each time [`super::HOLD_WAIT_S`] has
//    passed, until the repair reaches `develop` ([`unfixed`]). The builders' queue gives the repair out (`karo_queue::builder_queue::repairs`: its `alone`, or
//    `staged` for `main`), and its hand-in is one commit on `staging`, which the correctness tier carries onto `develop`.
//
// The gate and the repair are filed under the feature of the first integrate repair's `done` line (its `detail`'s first word), else
// under [`LANE`], since engine code with no hand-in names no feature.

use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::now_stamp;
use karo_gate_land_base::branches::short;
use karo_text::layout::log_path_in;
use serde_json::{json, Value};

use super::super::attempt::stopped_by;
use super::super::repeat;
use super::super::{
    attempt_file, fixup, git, in_tree, landed_line, spec_of, stopped, Attempt, Lane,
};
use super::{bring, filings, rev_list, ALONE, MODE, REVIEW_ONLY};
use crate::place::Place;
use crate::{batch, log};

mod step;

use step::{After, Ran};

// The hold after a red: the last batch formed alone, where it ended with nothing landed and its repair has not reached `d`; its id
// and why it holds. It is not tied to the exact tip that was red. Any move of `develop`, a plain filing or a taking of main, would
// then form a new batch over the same unfixed code, with another gate and a second repair for the one red. It
// holds:
//
// - while its repair is open as the queue reads it (`karo_queue::builder_queue::repairs::open`: unanswered, and the snapshot not on
//   `origin/main`);
// - while the repair is answered by a hand-in whose commit `d` does not hold yet, since the correctness tier has still to promote
//   it;
// - while `d` is the snapshot itself, where no file holds a repair of that batch.
//
// It is released by a `moot` line, by an answer that `d` holds, or by `origin/main` holding the snapshot, which another batch
// landed.
fn unfixed(l: &Lane, lane: &[Value], d: &str) -> Option<(String, String)> {
    let (id, snapshot) = step::last_red(lane)?;
    let coordinator = l.coordinator_tree();
    let entry = crate::repairs::read(l.common)
        .into_iter()
        .rev()
        .find(|e| e["batch"] == id.as_str())
        .and_then(|e| e["repair"].as_str().map(str::to_owned));
    let queue = karo_queue::builder_queue::repairs::open(l.common);
    let pool = log::pool(l.common);
    let held = |c: &str| super::holds(&coordinator, d, c);
    step::unfixed(&step::Last {
        landed: super::holds(
            &coordinator,
            karo_project::text("origin/{branches.main}"),
            &snapshot,
        ),
        here: snapshot == d,
        open: queue.iter().any(|x| Some(&x.id) == entry.as_ref()),
        reached: step::reached(&pool, entry.as_deref(), &held),
        entry,
        id,
    })
}

// Develop's own commits (step 1): those of `review`, and each commit of `origin/main..d` that is no merge and
// touches an engine path, in chain order.
fn own_commits(dir: &Path, d: &str, review: &[String]) -> Vec<String> {
    let span = format!(
        "origin/{main}..{d}",
        main = karo_project::text("{branches.main}")
    );
    let merges = rev_list(dir, &["--merges", &span]);
    let chain = rev_list(dir, &["--topo-order", "--reverse", &span]);
    let files = |c: &str| {
        let of = ["diff-tree", "--no-commit-id", "--name-only", "-r", c];
        git(dir, &of).1
    };
    step::own(chain, &merges, review, &files)
}

// The step over `develop`'s tip `d`, which holds no change but the integrate repairs' commits `review` or the engine paths `code`:
// held where its last such batch ended red, else its batch formed and run. True where a batch ran or `d` stands held.
//
// # Errors
//
// A line that could not be written, or the run's own.
pub(in crate::run) fn step(
    l: &Lane,
    d: &str,
    lane: &[Value],
    (review, code): (&[String], &[String]),
    current: bool,
) -> Result<bool, String> {
    if let Some((id, why)) = unfixed(l, lane, d) {
        return filings::hold(l, d, Some(&id), &why).map(|()| true);
    }
    let id = batch::next_id(lane);
    let moved = super::outrun(l, &id, current)?;
    form(l, d, &id, (review, code), moved)
}

// [`step`]'s forming and run of batch `id`, none where the runner's tree's tool has `moved` under it.
fn form(
    l: &Lane,
    d: &str,
    id: &str,
    (review, code): (&[String], &[String]),
    moved: bool,
) -> Result<bool, String> {
    if moved {
        return Ok(false);
    }
    let commits = own_commits(&l.coordinator_tree(), d, review);
    l.append(
        "batch",
        &json!({"batch": id, "mode": MODE, "snapshot": d, "changes": [], ALONE: true, "engine": code, REVIEW_ONLY: commits}),
    )?;
    run(l, id, d).map(|()| true)
}

// The landing lane's own feature, whose tooling the gate runs. It is closed, which stops neither: a gate reads its spec directory where
// that stands, and a repair is a line of the lane's log and no task of the feature.
const LANE: &str = "464";

// The feature that batch `id`'s gate and repair are filed under, as the name of its spec directory in `tree` where one is there.
fn feature(l: &Lane, tree: &Path, id: &str) -> String {
    let commits = batch_lines(l, id);
    let pool = log::pool(l.common);
    let named = step::named(&commits, &pool);
    let f = named.unwrap_or_else(|| LANE.to_owned());
    spec_of(tree, id, &f).unwrap_or(f)
}

// The run of batch `id` over `d` (steps 2 and 3), by the step that formed it or by a resume.
//
// # Errors
//
// A line that could not be written, a gate that could not start, or the lane's tree that could not be brought.
pub(in crate::run) fn run(l: &Lane, id: &str, d: &str) -> Result<(), String> {
    let own = batch_lines(l, id);
    let mut n = own.iter().filter(|x| x["event"] == "run").count();
    while !attempt(l, (id, d), &bring(l, id)?, &mut n)? {}
    Ok(())
}

// One attempt of batch `id` over `d` in `tree`, `n` the runs before it: the candidate made, D with main merged in where it does not
// hold it, then gated. False where another attempt is due, because the gate was refused and what stood in
// its way is gone.
fn attempt(l: &Lane, (id, d): (&str, &str), tree: &Path, n: &mut usize) -> Result<bool, String> {
    let s = super::red::Snap { id, d, tree };
    let merged = super::red::onto_main(tree, d);
    asked(l, &s, n, merged)
}

// An attempt over the candidate `s`, `merged` whether main is in it: the gate run, or the batch ended where main could not be merged.
fn asked(l: &Lane, s: &super::red::Snap, n: &mut usize, merged: bool) -> Result<bool, String> {
    if !merged {
        let _ = git(
            s.tree,
            &[
                "checkout",
                "-q",
                "--detach",
                karo_project::text("origin/{branches.main}"),
            ],
        );
        let what = format!(
            "git merge of origin/{main} into develop {}, aborted",
            short(s.d),
            main = karo_project::text("{branches.main}")
        );
        return ended(l, s, *n, "main", std::slice::from_ref(&what), &what);
    }
    *n += 1;
    let ran = gate(l, s, *n)?;
    gated(l, s, *n, &ran)
}

// The gate (step 2): `make done` over the candidate, its output the attempt's file, then read ([`read_gate`]).
fn gate(l: &Lane, s: &super::red::Snap, n: usize) -> Result<Ran, String> {
    let (id, tree) = (s.id, s.tree);
    let spec = feature(l, tree, id);
    let began = (l.now)();
    let (attempt, file, err) = attempt_file(l, id, n)?;
    let spec_dir = karo_gate_core::spec_dir::rel(tree, &spec);
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("KARO_LANE_BATCH", id),
    ];
    let content = repeat::content(tree);
    let t0 = now_stamp(SystemTime::now());
    let done = in_tree(tree, &["--no-print-directory", "done"], &env);
    let code = crate::ask::ended(done, (file, err));
    read_gate(l, s, n, (code, &attempt), (began, &t0, &content))
}

// The gate of attempt `n` that exited `code`, its output in `attempt`, begun at `began` (stamp `t0`) on `content`: its reds read, its `run` line.
fn read_gate(
    l: &Lane,
    s: &super::red::Snap,
    n: usize,
    (code, attempt): (i32, &Path),
    (began, t0, content): (f64, &str, &str),
) -> Result<Ran, String> {
    let (id, tree) = (s.id, s.tree);
    let t1 = now_stamp(SystemTime::now());
    let output = std::fs::read_to_string(attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(tree, &feature(l, tree, id), l.env));
    let place = Place::read(tree, &events);
    let ran = Ran {
        code,
        at: attempt.to_string_lossy().into_owned(),
        red: step::units(code, &events, (t0, &t1), &place, &output),
        output,
    };
    let minutes = (((l.now)() - began) / 6.0).round() / 10.0;
    let mut line = json!({"batch": id, "n": n, "set": [], "code": code, "minutes": minutes, "attempt": ran.at, "red": ran.red, "gate": "done"});
    repeat::name_ran_on(&mut line, content);
    l.append("run", &line)?;
    Ok(ran)
}

// What attempt `n`'s gate `ran` comes to ([`step::after`]): the push, a repair, the runner's stop, or (false) another attempt.
fn gated(l: &Lane, s: &super::red::Snap, n: usize, ran: &Ran) -> Result<bool, String> {
    let (id, at) = (s.id, ran.at.as_str());
    match step::after(ran) {
        After::Killed => stopped(
            l,
            id,
            format!("lane: batch {id}: make done ended with no exit code at attempt {n} (it could not start, or was killed) - the runner stopped, the batch open: {at}"),
        ),
        After::Refused(stop) => answered(stopped_by(l, (id, s.tree), n, &stop, at)),
        After::Red(units) => ended(l, s, n, "red", &units, at),
        After::Green => pushed(l, s, n, crate::snapshot::direct::push(s.tree, "HEAD")),
    }
}

// A gate refused by its lock or by the floor of free disk space is no red, and no repair is filed. `by` is how `stopped_by`
// answered it: false, the candidate to be gated again, once the lock's holder has ended or trees dropped have given space; else the
// stop.
fn answered(by: Result<Attempt, String>) -> Result<bool, String> {
    by.map(|_| false)
}

// What `push`, step 2's push of the green candidate, comes to: the mirror, the taking of main and the batch's end. A push refused
// or failed is step 3's.
fn pushed(
    l: &Lane,
    s: &super::red::Snap,
    n: usize,
    push: Result<(), String>,
) -> Result<bool, String> {
    let (id, tree) = (s.id, s.tree);
    let failed = push.is_err();
    let mut line = json!({"batch": id, "set": [], "code": i32::from(failed)});
    if failed {
        line["failed"] = json!(true);
    }
    l.append("push", &line)?;
    if let Err(e) = push {
        let what = format!("git push of the candidate: {e}");
        return ended(l, s, n, "push", std::slice::from_ref(&e), &what);
    }
    // PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
    let mirror = crate::snapshot::direct::mirror(&l.coordinator_tree());
    let _ = git(tree, &["reset", "-q", "--hard"]);
    super::after_push(l, id, tree)?;
    fixup::ended(l, id);
    let lines = batch_lines(l, id);
    let (mut fields, _, minutes, n) = landed_line(&lines, id, &[], n);
    fields[ALONE] = json!(true);
    fields["mirror"] = json!(mirror.is_ok());
    if let Err(e) = mirror {
        fields["mirror_why"] = json!(e);
    }
    l.append("landed", &fields)?;
    let line = format!(
        "lane: batch {id} moved main to develop {} - develop's own commits with no hand-in, gated ({n} run(s), {minutes} minutes beside the builders; no tick)",
        short(s.d)
    );
    // marked as information: it asks nothing of the session, so it need not wake it
    let info = karo_lane::lane_wake::INFO;
    l.append("owed", &json!({"batch": id, "line": line, info: true}))?;
    Ok(true)
}

// Step 3 whole: the repair filed ([`repair`]) and the batch ended ([`end`]). Always true, the run being over.
fn ended(
    l: &Lane,
    s: &super::red::Snap,
    n: usize,
    why: &str,
    units: &[String],
    attempt: &str,
) -> Result<bool, String> {
    let line = repair(l, s.tree, s.id, why, units, attempt)?;
    end(l, s.id, s.d, n, &line).map(|()| true)
}

// Batch `id`'s lines in the lane's log.
fn batch_lines(l: &Lane, id: &str) -> Vec<Value> {
    log::batches(&log::read(l.common))
        .into_iter()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines)
}

// Step 3's one `integrate` repair of batch `id`, for `why` and `units`; returns the batch's end line.
fn repair(
    l: &Lane,
    tree: &Path,
    id: &str,
    why: &str,
    units: &[String],
    attempt: &str,
) -> Result<String, String> {
    let said = units.join("; ");
    let entry = crate::repairs::Entry {
        feature: feature(l, tree, id),
        tasks: Vec::new(),
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: id.to_owned(),
        why: why.to_owned(),
        units: units.to_vec(),
        attempt: attempt.to_owned(),
    };
    let r = crate::repairs::file(l.common, &karo_gate_core::record::repo::utc_now(), &entry)?;
    Ok(format!(
        "lane: batch {id} (develop's own commits, no hand-in) ended {why} ({said}) - filed as integrate repair {r}, nothing landed: main stays where it is until develop moves"
    ))
}

// The batch's end with nothing landed: its `landed` line and its one `owed` line `line`, keyed [`filings::HELD`] by `d` so that the
// is held (step 3).
fn end(l: &Lane, id: &str, d: &str, runs: usize, line: &str) -> Result<(), String> {
    fixup::ended(l, id);
    let lines = batch_lines(l, id);
    let (mut fields, _, _, _) = landed_line(&lines, id, &[], runs);
    fields[ALONE] = json!(true);
    l.append("landed", &fields)?;
    l.append(
        "owed",
        &json!({"batch": id, "line": line, "why": filings::HELD, "snapshot": d, "at": (l.now)()}),
    )
}

#[cfg(test)]
mod tests;
