// AN EJECTED TASK'S REPAIR HANDED IN FROM THE TREE ITS TASK HOLDS: T01 is handed in and ejected from `staging` (its repair filed), then its
// repair is built in a pool tree held as 900 T01 whose last brief names `REPAIR=<the repair>`, as `make builder-brief T=T01 F=900 KIND=fix
// REPAIR=` leaves it. It hands in under `T=T01 F=900` and its tick takes T01: that hand-in is the repair's. A tick of an ejected task is
// otherwise refused, being its repair's alone, so without this such a repair could not be handed in at all. A tree whose brief names no
// repair is refused, the refusal naming the brief and the hand-in that land the repair, and `T=<the repair> F=main` names the tree that
// holds it.

use karo_gate_core::ci::fixtures::git;
use karo_gate_core::Reply;
use karo_gate_land_carry::eject_revert::{eject, Ejected, Ejection};
use karo_text::builder_pool;
use serde_json::json;

use super::{handed, World, FEATURE, STAGING};

// T01 handed in and ejected from `staging` by a revert: the repair the ejection filed.
pub(super) fn ejected(w: &World) -> String {
    ejected_for(w, ("red", "notes/flow.txt"))
}

// The same, ejected for `why`, the repair asking `unit`.
fn ejected_for(w: &World, (why, unit): (&str, &str)) -> String {
    w.review_t01();
    handed(&w.hand_in());
    let change = w.tip(STAGING);
    assert!(w.ticked_at(STAGING, "T01"));
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", &change]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change,
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(STAGING),
        batch: "check-1".to_owned(),
        why: why.to_owned(),
        units: vec![unit.to_owned()],
        ..Ejection::default()
    };
    let out = eject(&lane, "2026-12-16T16:10:24Z", &e).unwrap();
    assert!(matches!(out, Ejected::Reverted { .. }), "{out:?}");
    assert!(!w.ticked_at(STAGING, "T01"));
    let entries = karo_lane::lane_log::write::repairs(&w.common);
    entries[0]["repair"].as_str().unwrap().to_owned()
}

// `repair` answered, as its builder's end answers it.
pub(super) fn answered(w: &World, repair: &str) {
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let done = json!({"event": "done", "repair_of": repair});
    std::fs::write(&log, format!("{text}{done}\n")).unwrap();
}

// The pool tree held again as 900 T01 at `staging`'s tip, its last brief naming `repair` (none: a brief with no `REPAIR=`).
fn held_as_task(w: &World, repair: Option<&str>) {
    held_as(w, (FEATURE, "T01"), repair);
}

// The pool tree held again as `feature`'s `task` at `staging`'s tip, its last brief naming `repair`.
pub(super) fn held_as(w: &World, (feature, task): (&str, &str), repair: Option<&str>) {
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    let mut trees = builder_pool::read_all(&w.common);
    trees.retain(|t| t.tree != w.tree);
    trees.push(builder_pool::Tree {
        tree: w.tree.clone(),
        feature: feature.to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let tree = w.tree.to_string_lossy();
    let detail = format!("{feature} {task}");
    let mut brief = json!({"utc": "2026-12-16T16:28:31Z", "event": "brief", "tree": tree, "detail": detail, "kind": "fix"});
    if let Some(r) = repair {
        brief["repair"] = json!(r);
    }
    let take =
        json!({"utc": "2026-12-16T16:28:30Z", "event": "take", "tree": tree, "detail": detail});
    let log = w.common.join(karo_text::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{take}\n{brief}\n")).unwrap();
}

// `make builder-done T=<task> F=<feature>` from the pool tree, T01's work written again.
pub(super) fn hand_in_as(w: &World, task: &str, feature: &str) -> Reply {
    karo_gate_core::ci::fixtures::put(&w.tree, super::WORK, "the flow's work\n");
    let args = [task.to_owned(), feature.to_owned()];
    let var = |name: &str| match name {
        "MSG" => super::MSG.to_owned(),
        _ => String::new(),
    };
    karo_gate_land::hand_in_with(&args, &w.tree, &var)
}

// The file whose lack turns the crate `notes` red.
pub(super) const MENDED: &str = "notes/mended.txt";

// The one walk of an ejected task's repair, each way it can be handed in asked in turn: no tree holds the task, a tree holds it briefed
// with no repair, and a tree holds it briefed with the repair, whose hand-in ticks the task.
#[test]
fn an_ejected_task_s_repair_is_refused_by_name_until_its_tree_is_briefed_with_it_and_ticks_the_task(
) {
    let w = World::new("flow-repair");
    let repair = ejected(&w);
    refused_with_no_tree(&w, &repair);
    // a hold with no repair named builds on no ejected change: its task branch is the carry's, gone as a landing leaves it
    let done = "refs/heads/task/900-T01";
    let kept = w.tip(done);
    git(&w.root, &["update-ref", "-d", done]);
    held_as_task(&w, None);
    refused_unbriefed(&w, &repair);
    git(&w.root, &["update-ref", done, &kept]);
    held_as_task(&w, Some(&repair));
    let there = format!(
        "{} is held as 900 T01, its last brief naming REPAIR={repair}: make builder-done T=T01 F=900 there is {repair}'s hand-in",
        w.tree.display()
    );
    refused_by_id(&w, &repair, &there);
    let said = hand_in_as(&w, "T01", FEATURE);
    handed(&said);
    assert!(
        w.ticked_at(STAGING, "T01"),
        "{}\n{}",
        said.stdout,
        said.stderr
    );
}

// T01 EJECTED WHILE ITS BUILDER WORKS: the builder the runner launched into the tree is told of the repair as the tier owes it, with no second one
// started and the watchdog calling the repair waiting. It is refused its hand-in, runs the brief that refusal
// names on its own tree, keeps the tree and its work, and hands in the repair, which ticks T01. No second builder is briefed.
#[test]
fn a_builder_whose_task_is_ejected_takes_up_the_repair_in_its_tree_and_hands_it_in() {
    let w = World::new("flow-taken-up");
    let repair = ejected(&w);
    held_as_task(&w, None);
    let base = w.tip(STAGING);
    let start = "staging".to_owned();
    builder_pool::set_started(&w.common, &w.tree, &builder_pool::Started { start, base }).unwrap();
    // its task branch is the carry's, gone as a landing leaves it, for the refusal to be the tick's
    let done = "refs/heads/task/900-T01";
    let kept = w.tip(done);
    git(&w.root, &["update-ref", "-d", done]);
    refused_unbriefed(&w, &repair);
    git(&w.root, &["update-ref", done, &kept]);
    let home = w.root.parent().unwrap();
    let env = karo_gate_task_tree::builder_tree::Env {
        lane_agent: true,
        ..karo_gate_task_tree::world::staged(home)
    };
    let put = karo_gate_core::ci::fixtures::put;
    // the tier reads the kernel's own processes, so its builder is a real one that sleeps
    let mut at_work = std::process::Command::new("sleep")
        .arg("60")
        .env("KARO_LANE_AGENT", "run-900-T01")
        .spawn()
        .unwrap();
    let pid = at_work.id();
    // `spawn` can return before the kernel shows the new program's environment, by which the builder is known (S2410)
    let ms = std::time::Duration::from_millis;
    assert!(karo_base::poll::until(karo_base::poll::HUNG, ms(5), || {
        karo_lane_facts::agent::lives(std::path::Path::new("/proc"), u64::from(pid), "run-900-T01")
    }));
    let line = json!({"utc": "2026-12-26T07:07:35Z", "tree": w.tree, "pid": pid, "marker": "run-900-T01", "agent_log": "/l/a.log"});
    put(
        &w.common,
        "karo-lane/agents/launched.jsonl",
        &format!("{line}\n"),
    );
    told_of(&w, &repair);
    at_work.kill().unwrap();
    at_work.wait().unwrap();
    put(
        &env.proc,
        &format!("{pid}/stat"),
        &format!("{pid} (claude) S 1 1\n"),
    );
    put(
        &env.proc,
        &format!("{pid}/environ"),
        "KARO_LANE_AGENT=run-900-T01\0",
    );
    let me = std::process::id();
    put(
        &env.proc,
        &format!("{me}/stat"),
        &format!("{me} (karo-gate) S {pid} 1\n"),
    );
    let ask = ["T01", FEATURE, "fix", "", "", "", "", "", &repair].map(str::to_owned);
    let briefed = karo_gate_task_brief::builder_brief::hinted(&ask, &w.tree, &env, "", false);
    assert_eq!(briefed.code, 0, "{}", briefed.stderr);
    let stands = karo_gate_lane_watch::watchdog::idle::live::repair(&w.common, &repair);
    assert_eq!(stands, karo_gate_lane_watch::watchdog::idle::Repair::Worked);
    handed(&hand_in_as(&w, "T01", FEATURE));
    assert!(w.ticked_at(STAGING, "T01"));
}

// The tier owes `repair` while the run list's builder works on T01 in the tree: that builder is left the word with the brief to run, no
// session is woken, and the watchdog reads the repair as waiting for it.
fn told_of(w: &World, repair: &str) {
    use karo_gate_lane_dispatch::dispatch::builder::tier::owe;
    let sent = json!({"utc": "2026-12-26T07:07:35Z", "event": "move", "move": "run-dispatch", "task": "900 T01", "agent_log": "/l/a.log", "builder": w.tree});
    let log = karo_text::names::lane_dir(&w.common).join(karo_text::names::LANE_LOG);
    let was = std::fs::read_to_string(&log).unwrap();
    std::fs::write(&log, format!("{was}{sent}\n")).unwrap();
    let fields = json!({"id": "check-1", "why": "check-red", "repair": repair, "line": "red"});
    assert_eq!(owe(&w.common, &|_| None, &fields), Ok(None));
    let owed = karo_lane::lane_log::lines_of(&log).pop().unwrap();
    assert_eq!(owed[karo_lane::lane_wake::INFO], true, "{owed}");
    let note = std::fs::read_to_string(karo_lane_facts::repair_note::file(&w.common, "900 T01"));
    let note: serde_json::Value = serde_json::from_str(&note.unwrap()).unwrap();
    assert_eq!(note["marker"], "run-900-T01");
    let brief = note["brief"].as_str().unwrap();
    assert!(brief.ends_with(&format!("REPAIR={repair}")), "{brief}");
    let stands = karo_gate_lane_watch::watchdog::idle::live::repair(&w.common, repair);
    let said = format!("{stands:?}");
    assert!(
        said.contains("Unworked(\"it waits for the builder of 900 T01 in "),
        "{said}"
    );
}

// T01 EJECTED, ITS RUN-LIST BUILDER ENDED WITH THE HAND-IN REFUSED, its work left uncommitted in the tree: once the runner logs that end the
// repair is offered, its brief takes the tree up with the work, and its hand-in ticks T01. Nobody frees the tree.
#[test]
fn an_ejected_task_s_repair_takes_up_the_tree_its_ended_builder_left_and_hands_it_in() {
    let w = World::new("flow-left");
    let repair = ejected(&w);
    held_as_task(&w, None);
    // its task branch is the carry's, gone as a landing leaves it, for the refusal to be the tick's
    let done = "refs/heads/task/900-T01";
    let kept = w.tip(done);
    git(&w.root, &["update-ref", "-d", done]);
    refused_unbriefed(&w, &repair);
    git(&w.root, &["update-ref", done, &kept]);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        "2026-12-16T16:28:30Z".clone_into(&mut t.since);
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let base = w.tip(STAGING);
    let start = "staging".to_owned();
    builder_pool::set_started(&w.common, &w.tree, &builder_pool::Started { start, base }).unwrap();
    let put = karo_gate_core::ci::fixtures::put;
    put(&w.tree, "notes/left.txt", "left\n");
    let ready = || {
        let offer = karo_queue::builder_queue::repairs::offer(&w.common, &trees);
        offer.ready.iter().any(|r| r.id == repair)
    };
    let log = "karo-lane/lane.jsonl";
    let more = |line: serde_json::Value| {
        let was = std::fs::read_to_string(w.common.join(log)).unwrap();
        put(&w.common, log, &format!("{was}{line}\n"));
    };
    more(
        json!({"utc": "2026-12-16T16:28:32Z", "event": "move", "move": "run-dispatch", "task": format!("{FEATURE} T01"), "agent_log": "/l/a.log", "builder": w.tree}),
    );
    assert!(!ready());
    more(
        json!({"utc": "2026-12-16T17:00:00Z", "event": "move", "move": "run-ended", "agent_log": "/l/a.log"}),
    );
    assert!(ready());
    let env = karo_gate_task_tree::world::staged(w.root.parent().unwrap());
    let ask = ["T01", FEATURE, "fix", "", "", "", "", "", &repair].map(str::to_owned);
    let briefed = karo_gate_task_brief::builder_brief::hinted(&ask, &w.tree, &env, "", false);
    assert_eq!(briefed.code, 0, "{}", briefed.stderr);
    handed(&hand_in_as(&w, "T01", FEATURE));
    assert!(w.ticked_at(STAGING, "T01"));
    git(
        &w.root,
        &["cat-file", "-e", &format!("{STAGING}:notes/left.txt")],
    );
}

// `T=<the repair> F=main` refused, its refusal holding `words`.
fn refused_by_id(w: &World, repair: &str, words: &str) {
    let said = hand_in_as(w, repair, "main");
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stderr.contains(words), "{}", said.stderr);
}

// The repair's id, where no tree holds its task, names the handout.
fn refused_with_no_tree(w: &World, repair: &str) {
    let handout = format!("{repair} is 900 T01's repair and no tree holds it: make builder-next hands one out (make builder-brief T=T01 F=900 KIND=fix REPAIR={repair}), carry in the work a stopped hand-in kept at refs/karo/hand-in/900-T01, then make builder-done T=T01 F=900 from it");
    refused_by_id(w, repair, &handout);
}

// The tree held as the task with no repair in its brief is refused, naming the commands that land it, and the repair's own id names the
// tree that holds its task, and the hand-in to run there.
fn refused_unbriefed(w: &World, repair: &str) {
    let said = hand_in_as(w, "T01", FEATURE);
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let brief = format!("make builder-brief T=T01 F=900 KIND=fix REPAIR={repair}");
    assert!(said.stderr.contains(&brief), "{}", said.stderr);
    assert!(
        said.stderr
            .contains("refs/karo/hand-in/900-T01, then make builder-done T=T01 F=900"),
        "{}",
        said.stderr
    );
    assert!(!w.ticked_at(STAGING, "T01"));
    let there = format!(
        "{} is held as 900 T01: brief it with REPAIR={repair} (make builder-brief T=T01 F=900 KIND=fix REPAIR={repair}), then make builder-done T=T01 F=900 there",
        w.tree.display()
    );
    refused_by_id(w, repair, &there);
}

// A REPAIR THE SESSION BUILT ON `staging` ON THE ARBITER'S WORD (S1181): its commit names the repair and cites the ruling, and the repair's
// builder answers it already built. The repair closes and the tree is freed, and T01 stays open, its change being on no `origin/main` yet.
// Catches T01 ticked as standing on origin/main.
#[test]
fn a_repair_answered_by_a_ruling_s_commit_on_staging_closes_and_leaves_its_task_open() {
    let w = World::new("flow-repair-cited");
    let asked = "continue: Put T01's change back, and in the same change register its constant.";
    let repair = ejected_for(&w, ("arbiter", asked));
    let ruling = json!({"trigger": "ask:900-land", "kind": "ask", "unit": "", "asked": "apply it?", "ruling": "continue", "why": "It is built.", "what": "Apply it."});
    let rulings = format!("{}/arbiter.jsonl", super::SPEC);
    karo_gate_core::ci::fixtures::put(&w.coordinator, &rulings, &format!("{ruling}\n"));
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::put(&lane, super::WORK, "the flow's work, registered\n");
    git(&lane, &["add", "-A"]);
    let subject = format!("900: the change re-landed ({repair}), by the ruling ask:900-land");
    git(&lane, &["commit", "-qm", &subject]);
    let built = git(&lane, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &built]);
    held_as(&w, ("main", &repair), Some(&repair));
    let args = [repair.clone(), "main".to_owned()];
    let var = |name: &str| match name {
        "ALREADY_BUILT" => "applied on staging by the ruling".to_owned(),
        _ => String::new(),
    };
    let hand = crate::hold::Hand {
        common: Some(w.common.clone()),
        cwd: w.tree.clone(),
        start: &|| unreachable!("no hold is lifted here"),
        wait_s: 0.0,
        say: &|_| {},
        placed: None.into(),
    };
    let said = karo_gate_land::hand_in_held(&args, &w.tree, &var, &hand);
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    assert!(said.stdout.contains("cited by"), "{}", said.stdout);
    assert_eq!(w.tip(STAGING), built, "{}", said.stdout);
    assert!(!w.ticked_at(STAGING, "T01"));
    assert!(karo_queue::builder_queue::repairs::open(&w.common).is_empty());
    assert_eq!(builder_pool::holding(&w.common, "main", &repair), None);
}
