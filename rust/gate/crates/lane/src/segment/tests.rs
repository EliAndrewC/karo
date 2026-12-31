// `karo-gate lane segment` on a clone told of (`asks/tests.rs`): an empty clone, a clone with builders, hand-ins and an open batch, each state of
// a promotion and of a batch, and a standing hold.

use std::path::Path;

use crate::asks::tests::{checkout, commit, dated, merge, point, repo, tip};
use karo_gate_core::ci::fixtures::put;
use serde_json::json;

use crate::lane::tests::ask;

// The line after its head, `<Y> / <X> builders`, whose counts `slots`' own tests read; nothing outside a repository.
fn segment(dir: &Path) -> String {
    let said = ask(&["segment"], dir);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let rest = said
        .stdout
        .split_once(super::SEP)
        // the held trees with no builder may be named after it
        .filter(|(head, _)| {
            head.ends_with(" builders") || head.contains(" builders (no builder: ")
        });
    assert!(said.stdout.is_empty() || rest.is_some(), "{}", said.stdout);
    rest.map(|(_, r)| r.to_owned()).unwrap_or_default()
}

// A hand-in as `make lane` reads it, `feature_task` as `470 T1`: a commit with a subject of its own (one whose subject a commit
// of main shares reads as carried there), its task branch, and its `done` line on the pool's log.
pub(super) fn hand_in(root: &Path, feature_task: &str) -> String {
    let (feature, task) = feature_task.split_once(' ').unwrap();
    let n = tip(root, "HEAD");
    let c = commit(
        root,
        &format!("{feature_task}: a hand-in after {}", &n[..8]),
    );
    point(root, &format!("refs/heads/task/{feature}-{task}"), &c);
    let log = root.join(".git").join(karo_text::names::POOL_LOG);
    let before = std::fs::read_to_string(&log).unwrap_or_default();
    let line = json!({"utc": "2026-12-05T16:00:00Z", "event": "done", "detail": feature_task, "commit": c, "handed_in": true});
    std::fs::write(&log, format!("{before}{line}\n")).unwrap();
    c
}

fn lines(dir: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(dir, ".git/karo-lane/lane.jsonl", &text);
}

// `utc`'s 12-hour H:MM, as the value told in `date`'s place gives it.
fn local(utc: &str) -> String {
    dated(utc, "+%-I:%M").unwrap()
}

// What the line says of a lane held since [`HELD_AT`]: off, with the day and time.
fn held_off() -> String {
    format!(
        "validation off since {}",
        dated(HELD_AT, "+%a %-I:%M %p").unwrap()
    )
}

const HELD_AT: &str = "2026-12-05T00:00:00Z";
const AT: &str = "2026-12-05T16:55:00Z";
const BATCH_AT: &str = "2026-12-05T16:50:00Z";

// The registry: the reserved trees, a free one and two held.
fn pool(dir: &Path, base: &str) {
    let root = dir.display();
    let registry = json!({"trees": [
        {"tree": format!("{root}/coordinator"), "feature": "", "tasks": ["coordinator"], "since": "x"},
        {"tree": format!("{root}/land"), "feature": "", "tasks": ["lane"], "since": "x"},
        {"tree": format!("{root}/check"), "feature": "", "tasks": ["check"], "since": "x"},
        {"tree": format!("{root}/b1"), "feature": "470", "tasks": ["T1"], "since": "x", "start": "develop", "base": base},
        {"tree": format!("{root}/b2"), "feature": "468", "tasks": ["T2"], "since": "x", "start": "develop", "base": base},
        {"tree": format!("{root}/b3"), "feature": "", "tasks": [], "since": "x"},
    ]});
    put(dir, ".git/builder-pool.json", &format!("{registry:#}"));
}

#[test]
fn an_empty_clone_reads_both_queues_empty() {
    let dir = repo("lane-segment-empty");
    assert_eq!(
        segment(dir.path()),
        "promotion queue empty · validation queue empty\n"
    );
}

// The coordinator's watchdog being down while the lane runs ends the line, and is gone from it once one runs.
#[test]
fn a_watchdog_down_while_the_lane_runs_is_shown() {
    use karo_lane::lane_wake::{watchdog, CHECK_LOCK, WATCHDOG_LOCK};
    let dir = repo("lane-segment-watchdog");
    let common = dir.path().join(".git");
    // no cap of the account's: one set since the stop below lifts it
    karo_text::env::set("USAGE_CAP_DIR", dir.path());
    put(dir.path(), ".git/karo-lane/lane.jsonl", "");
    let wake = json!({"t": 1_797_963_900.0, "event": "wake"});
    watchdog::record(&common, &wake).unwrap();
    let hold = |name: &str| {
        let lock = karo_text::names::lane_dir(&common).join(name);
        karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap()
    };
    let _runner = hold(CHECK_LOCK);
    let since = local("2026-12-22T18:25:00Z");
    let said = segment(dir.path());
    let want = format!(" · watchdog down since {since}\n");
    assert!(said.ends_with(&want), "{said}");
    // a stop that stands is said too, as a stop
    let stop = json!({"t": 1_797_964_200.0, "event": "stop", "reason": "the GM's stop"});
    watchdog::record(&common, &stop).unwrap();
    let said = segment(dir.path());
    let at = local("2026-12-22T18:30:00Z");
    let want = format!(" · watchdog stopped on purpose since {at}\n");
    assert!(said.ends_with(&want), "{said}");
    let _watch = hold(WATCHDOG_LOCK);
    assert!(!segment(dir.path()).contains("watchdog"));
}

// The line ends with today's turns where they are past the bar, and says nothing of them at it.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.busy_day_said.
#[test]
fn a_day_of_too_many_turns_is_said() {
    let dir = repo("lane-segment-turns");
    let now = crate::watchdog::stamp(crate::hold::now());
    let today = crate::asks::tests::dated(&now, "+%F").unwrap();
    let with = |commands: u64| {
        let day = json!({"turns": {"command": commands, "gm": 50}, "tokens": 9});
        let state = json!({"days": {today.as_str(): day}});
        put(dir.path(), ".git/karo-lane/turns.json", &state.to_string());
        segment(dir.path())
    };
    assert!(!with(250).contains("turns"));
    let said = with(251);
    let want = " · 301 turns today, over 300: 251 commands, 50 GM\n";
    assert!(said.ends_with(want), "{said}");
}

#[test]
fn a_promotion_and_an_open_batch_in_repair_read_their_counts_and_starts_and_no_builder_count() {
    let dir = repo("lane-segment-full");
    let root = dir.path();
    queued::staged(root);
    // an old done ref on main, landed: counted nowhere
    point(root, "refs/karo/done/461-T5", "HEAD");
    let a = hand_in(root, "463 T9");
    let b = hand_in(root, "463 T10");
    point(root, "refs/heads/develop", &b);
    // a builder in flight: its task branch at its base, on develop, is no hand-in
    point(root, "refs/heads/task/470-T1", &b);
    let c = hand_in(root, "463 T11");
    // after the snapshot was cut: a hand-in and a filing, of which the hand-in alone is queued
    hand_in(root, "463 T12");
    commit(root, "specs.txt");
    let e = tip(root, "HEAD");
    point(root, "refs/heads/staging", &e);
    pool(root, &b);
    lines(
        root,
        &[
            json!({"event": "batch", "batch": "lane-4", "changes": ["x"]}),
            json!({"event": "landed", "batch": "lane-4"}),
            json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-5", "changes": [a]}),
            json!({"event": "fixup", "batch": "lane-5", "n": 1, "repair": "r1"}),
            json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-1", "snapshot": c, "develop": b, "changes": [c]}),
            // another batch's line after it is not its
            json!({"event": "landed", "batch": "lane-4"}),
            json!({"event": "move", "move": "moot", "batch": "lane-4"}),
        ],
    );
    // a torn line of either stage is skipped
    let text = std::fs::read_to_string(root.join(".git/karo-lane/lane.jsonl")).unwrap();
    put(
        root,
        ".git/karo-lane/lane.jsonl",
        &format!("{text}{{\"tier\":\"check\",\n{{\"batch\":\"lane-\n"),
    );
    // no batch id, the state in parentheses, the gate running beside the fix-up; validation's queue is T10 on `develop`
    // alone, T11 being promotion's while it is only on `staging`
    let want = format!(
        "1 promoting since {} (checking), 1 queued · 1 validating since {} (gate + fix-up), 1 queued\n",
        local(AT),
        local(BATCH_AT)
    );
    assert_eq!(segment(root), want);
    // no running clock: read again, the line is the same
    assert_eq!(segment(root), want);
}

// Promotion counts hand-ins, as validation does: a count of commits would show far more tasks on their way to `develop` than
// there are. The snapshot here holds two hand-ins, a filing, a merge that took main, and an ejected hand-in with its revert, and
// after it one hand-in and one filing wait. Promotion reads 2 and 1, and a round of filings alone says so.
#[test]
fn promotion_counts_hand_ins_less_the_ejected_never_filings_merges_or_reverts() {
    let dir = repo("lane-segment-waiting");
    let root = dir.path();
    queued::staged(root);
    let base = tip(root, "HEAD");
    point(root, "refs/heads/develop", &base);
    checkout(root, "side");
    commit(root, "m1");
    checkout(root, "main");
    let a = hand_in(root, "463 T9");
    let filed = commit(root, "filed");
    let taken = merge(root, "side", "take main");
    let ejected = hand_in(root, "463 T10");
    let reverted = commit(root, "reverted");
    let b = hand_in(root, "463 T11");
    let s = b.clone();
    // no snapshot yet: the three hand-ins wait (staging's chain is six), the ejected one none once its `eject` line stands
    point(root, "refs/heads/staging", &s);
    let chain = [&b, &reverted, &ejected, &taken, &filed, &a].map(Clone::clone);
    assert_eq!(
        segment(root),
        "promotion: 3 queued · validation queue empty\n"
    );
    let snapshot = json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-2", "snapshot": s, "develop": base, "changes": chain});
    // ejected by a batch of validation's, whose ejection holds no promotion
    let eject = json!({"event": "eject", "batch": "lane-1", "change": ejected, "repair": "r1", "why": "red"});
    lines(root, &[eject.clone(), snapshot.clone()]);
    // after the freeze: a hand-in and a filing
    let c = hand_in(root, "463 T12");
    commit(root, "filed2.txt");
    let tip = tip(root, "HEAD");
    point(root, "refs/heads/staging", &tip);
    assert_eq!(
        segment(root),
        format!(
            "2 promoting since {} (checking), 1 queued · validation queue empty\n",
            local(AT)
        )
    );
    assert!(chain.contains(&a) && chain.contains(&b) && !chain.contains(&c));
    // a snapshot of the filing alone: filings promoting, the hand-in still queued after it
    let filing = tip;
    point(root, "refs/heads/develop", &c);
    let only = json!({"utc": AT, "event": "snapshot", "tier": "check", "id": "check-3", "snapshot": filing, "develop": c, "changes": [filing]});
    lines(
        root,
        &[
            eject,
            snapshot,
            json!({"event": "moved", "tier": "check", "id": "check-2"}),
            only,
        ],
    );
    assert_eq!(
        segment(root),
        format!(
            "filings promoting since {} (checking) · validation: 3 queued\n",
            local(AT)
        )
    );
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle.
#[test]
fn promotion_reads_its_state_checking_finding_stuck_or_rechecking_and_empty_once_develop_moved() {
    let dir = repo("lane-segment-tier");
    let root = dir.path();
    let tier = |id: &str, event: &str, code: i32| json!({"utc": AT, "event": event, "tier": "check", "id": id, "code": code, "changes": ["p", "q", "r"]});
    let reads = |state: &str| format!("filings promoting since {} ({state}) · ", local(AT));
    lines(
        root,
        &[
            tier("check-1", "snapshot", 0),
            tier("check-1", "run", 0),
            tier("check-1", "moved", 0),
        ],
    );
    assert!(segment(root).starts_with("promotion queue empty · "));
    // its checks under way; a queue of none is not mentioned
    lines(root, &[tier("check-1", "snapshot", 0)]);
    assert!(segment(root).starts_with(&reads("checking")));
    // once its log tells of a crate picked to test, it tests
    let log = ".git/karo-lane/attempts/check-1.log";
    let picked =
        "rust-checks: test RUST_OWN=develop: 4 of 88 crate(s) whose own files changed since x\n";
    put(root, log, picked);
    assert!(segment(root).starts_with(&reads("testing")));
    std::fs::remove_file(root.join(log)).unwrap();
    // red: placing and bisecting, until its ejection or its owed line
    lines(
        root,
        &[tier("check-1", "snapshot", 0), tier("check-1", "run", 1)],
    );
    assert!(segment(root).starts_with(&reads("checking a red")));
    // red, owed with nothing ejected: stuck until staging moves, a runner's later stop or start no matter
    let owed = json!({"event": "owed", "tier": "check", "id": "check-1", "why": "check-red"});
    let stuck = [
        tier("check-1", "snapshot", 0),
        tier("check-1", "run", 1),
        owed.clone(),
    ];
    lines(root, &stuck);
    assert!(segment(root).starts_with(&reads("stuck")));
    let mut stopped = stuck.to_vec();
    stopped.push(json!({"event": "stop", "tier": "check", "pid": 9}));
    lines(root, &stopped);
    assert!(segment(root).starts_with(&reads("stuck")));
    // an ejection: rechecking, both before the next snapshot and through it
    let ejected = [
        tier("check-1", "snapshot", 0),
        tier("check-1", "run", 1),
        json!({"event": "revert", "branch": "refs/heads/staging"}),
        json!({"event": "eject", "batch": "check-1", "change": "p", "why": "red"}),
        owed,
    ];
    // the re-check is run 2, and only a run past the first is said
    lines(root, &ejected);
    assert!(segment(root).starts_with(&reads("rechecking run #2")));
    let mut again = ejected.to_vec();
    again.push(tier("check-2", "snapshot", 0));
    lines(root, &again);
    assert!(segment(root).starts_with(&reads("rechecking run #2")));
    // the re-check red and ejecting again: run 3 to come, and run 3 once cut
    let mut third = again.clone();
    third.push(tier("check-2", "run", 1));
    lines(root, &third);
    assert!(segment(root).starts_with(&reads("checking a red run #2")));
    third.push(json!({"event": "eject", "batch": "check-2", "change": "q", "why": "red"}));
    lines(root, &third);
    assert!(segment(root).starts_with(&reads("rechecking run #3")));
    third.push(tier("check-3", "snapshot", 0));
    lines(root, &third);
    assert!(segment(root).starts_with(&reads("rechecking run #3")));
    // the snapshot after that one checks as any other: the ejection was two snapshots back
    again.push(tier("check-2", "run", 0));
    again.push(tier("check-2", "moved", 0));
    again.push(tier("check-3", "snapshot", 0));
    lines(root, &again);
    assert!(segment(root).starts_with(&reads("checking")));
    // a batch's ejection is the validation's, not a recheck of the promotion's
    lines(
        root,
        &[
            json!({"event": "eject", "batch": "lane-3", "change": "p", "why": "red"}),
            tier("check-4", "snapshot", 0),
        ],
    );
    assert!(segment(root).starts_with(&reads("checking")));
    // a snapshot line with no time: no start to show
    lines(
        root,
        &[json!({"event": "snapshot", "tier": "check", "id": "check-3", "changes": ["p"]})],
    );
    assert!(segment(root).starts_with("filings promoting (checking) · "));
}

// Asserts STATUS_LINE_SAYS_EACH_ONCE.stuck_means_idle.
#[test]
fn a_promotion_stopped_mid_snapshot_reads_stopped_until_its_runner_starts_again() {
    let dir = repo("lane-segment-tier-stop");
    let root = dir.path();
    let tier = |event: &str, extra: serde_json::Value| {
        let mut v =
            json!({"utc": AT, "event": event, "tier": "check", "id": "check-3", "changes": ["p"]});
        for (k, x) in extra.as_object().into_iter().flatten() {
            v[k] = x.clone();
        }
        v
    };
    let stop = json!({"event": "stop", "tier": "check", "pid": 9, "why": "make lane-stop NOW=1"});
    let start = json!({"event": "start", "tier": "check", "pid": 10, "why": "make lane-start"});
    let reads = |state: &str| format!("filings promoting since {} ({state}) · ", local(AT));
    // a snapshot with no run or move of its own, then the runner's stop - nothing runs
    lines(root, &[tier("snapshot", json!({})), stop.clone()]);
    assert!(segment(root).starts_with(&reads("stopped")));
    // started again after the stop: it runs
    lines(
        root,
        &[tier("snapshot", json!({})), stop.clone(), start.clone()],
    );
    assert!(segment(root).starts_with(&reads("checking")));
    // a start before the snapshot is not the newest: the stop after it still reads stopped
    lines(root, &[start, tier("snapshot", json!({})), stop.clone()]);
    assert!(segment(root).starts_with(&reads("stopped")));
    // the round arbiter's stop of the snapshot itself (`id`, `why` arbiter) is no runner's stop
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 1})),
            tier("stop", json!({"batch": "check-3", "why": "arbiter"})),
        ],
    );
    assert!(segment(root).starts_with(&reads("checking a red")));
    // a bisection stopped by the runner's stop reads stopped
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 1})),
            stop.clone(),
        ],
    );
    assert!(segment(root).starts_with(&reads("stopped")));
    lines(
        root,
        &[
            tier("snapshot", json!({})),
            tier("run", json!({"code": 0})),
            tier("moved", json!({})),
            stop,
        ],
    );
    assert!(segment(root).starts_with("promotion queue empty · "));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one batch walked through every state its lines read"
)]
fn a_batch_reads_its_state_from_its_lines_and_a_landed_batch_or_a_hold_its_queue() {
    let dir = repo("lane-segment-batch");
    let root = dir.path();
    let formed =
        json!({"utc": BATCH_AT, "event": "batch", "batch": "lane-7", "changes": ["a", "b"]});
    let since = local(BATCH_AT);
    let at = |event: &str, extra: serde_json::Value| {
        let mut v = json!({"event": event, "batch": "lane-7"});
        for (k, x) in extra.as_object().into_iter().flatten() {
            v[k] = x.clone();
        }
        v
    };
    let beside = at("beside", json!({"n": 1, "done": 0}));
    let fixup = at("fixup", json!({"n": 1}));
    let fixed = at("fixed", json!({"commit": "f", "code": 0}));
    let taken = |why: &str| at("taken", json!({ "why": why }));
    let run = |code: i32| at("run", json!({ "n": 1, "code": code }));
    // the lines of a real batch, each prefix of them read in turn, and the other stages' ends
    for (then, state) in [
        (vec![], "gate"),
        (vec![at("carry", json!({}))], "gate"),
        (vec![fixup.clone()], "gate + fix-up"),
        (vec![run(0), fixup.clone()], "fix-up"),
        // a re-run after a fix-up is never the first
        (
            vec![fixup.clone(), taken("fixup"), fixed.clone()],
            "rechecking run #2",
        ),
        // a gate beside a review, of an older log: its landing gates nothing again, red or green, but where it was dropped
        (vec![beside.clone(), taken("x")], "pushing"),
        (
            vec![at("beside", json!({"n": 1, "done": 2})), taken("x")],
            "splitting",
        ),
        (
            vec![
                at("beside", json!({"n": 1, "done": 0, "dropped": true})),
                taken("x"),
            ],
            "gate run #2",
        ),
        (vec![run(0)], "pushing"),
        (vec![at("push", json!({}))], "pushing"),
        (vec![fixup.clone(), fixed.clone(), run(1)], "splitting"),
        (vec![run(1), at("attribute", json!({}))], "splitting"),
        (
            vec![run(1), at("run", json!({"n": 2, "code": 0, "prefix": "a"}))],
            "splitting run #2",
        ),
        (
            vec![run(1), at("eject", json!({"change": "a"}))],
            "ejecting",
        ),
        (
            vec![
                run(1),
                at("eject", json!({"change": "a"})),
                at("again", json!({})),
            ],
            "gate run #2",
        ),
        (
            vec![run(1), at("flaky", json!({"again": true}))],
            "gate run #2",
        ),
        // the attempt under way past the first: a re-run after a fix-up, a third gate
        (
            vec![run(1), fixup.clone(), fixed.clone()],
            "rechecking run #2",
        ),
        (
            vec![
                run(1),
                at("again", json!({})),
                run(1),
                at("again", json!({})),
            ],
            "gate run #3",
        ),
        (
            vec![run(1), run(1), at("push", json!({}))],
            "pushing run #2",
        ),
        (vec![run(1), at("flaky", json!({}))], "splitting"),
        (vec![at("owed", json!({"line": "info"}))], "gate"),
        // the gate ended with nothing else under way: the runner is between its steps, and its next is the landing that takes
        // that gate
        (vec![beside.clone()], "pushing"),
        // ... and its run that took it no second gate run
        (vec![beside.clone(), taken("x"), run(0)], "pushing"),
        (
            vec![beside.clone(), at("carry", json!({})), taken("x")],
            "gate run #2",
        ),
    ] {
        let mut all = vec![formed.clone()];
        all.extend(then.clone());
        lines(root, &all);
        assert_eq!(
            segment(root),
            format!("promotion queue empty · 2 validating since {since} ({state})\n")
        );
    }
    lines(
        root,
        &[
            formed.clone(),
            json!({"event": "landed", "batch": "lane-7"}),
        ],
    );
    assert!(segment(root).ends_with(" · validation queue empty\n"));
    lines(
        root,
        &[formed.clone(), at("stop", json!({"why": "arbiter"}))],
    );
    assert!(segment(root).ends_with(" · validation queue empty\n"));
    put(
        root,
        ".git/karo-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    assert!(segment(root).ends_with(&format!(" · {}\n", held_off())));
    // a hold over an open batch: nothing validates, so the batch's hand-ins read as queued
    lines(root, &[formed, json!({"event": "push", "batch": "lane-7"})]);
    assert!(segment(root).ends_with(&format!(" · {}, 2 queued\n", held_off())));
}

#[test]
fn hand_ins_on_develop_with_no_batch_read_waiting_or_held_waiting() {
    let dir = repo("lane-segment-develop");
    let root = dir.path();
    let a = hand_in(root, "463 T9");
    point(root, "refs/heads/develop", &a);
    point(root, "refs/heads/staging", &a);
    assert!(segment(root).ends_with(" · validation: 1 queued\n"));
    put(
        root,
        ".git/karo-lane/hold.json",
        r#"{"utc": "2026-12-05T00:00:00Z", "reason": "a hand landing", "who": "x"}"#,
    );
    assert!(segment(root).ends_with(&format!(" · {}, 1 queued\n", held_off())));
}

// The pool's log, one line a value.
fn pool_log(dir: &Path, lines: &[serde_json::Value]) {
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(dir, ".git/builder-pool.log", &text);
}

mod active;
mod door;
mod entered;
mod format;
mod held;
mod kept;
mod on_top;
mod outside;
mod queued;
mod rebuild;
mod reused;
mod script;
mod shown;
mod slots;
mod stuck;
mod took;
mod tree_hold;
mod validation_off;
mod waits;
