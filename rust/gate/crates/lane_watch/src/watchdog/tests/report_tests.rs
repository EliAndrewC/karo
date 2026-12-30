// The watch's report: each wake judged by what the session did after it, and the runner restarts it names.

use super::*;

// A commit on `develop` at `at` (epoch seconds) writing `text` to `file` of a feature in the repository at `repo`.
fn tasks_commit(repo: &Path, at: f64, file: &str, text: &str) {
    let file = repo.join("specs/open/features/477-x").join(file);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, text).unwrap();
    let date = format!("@{at:.0} +0000");
    for args in [
        &["add", "-A", "specs"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "tasks",
        ],
        &["update-ref", "refs/heads/develop", "HEAD"],
    ] {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(repo).args(args);
        git.env("GIT_COMMITTER_DATE", &date)
            .env("GIT_AUTHOR_DATE", &date);
        let done = karo_gate_core::spawn::output(&mut git).unwrap();
        assert!(done.status.success(), "git {args:?}");
    }
}

// The report: a wake is correct where an owed item closed, a builder was briefed, a task was filed (a commit on `develop` or
// `staging` adding an open box to a `tasks.md`) or its owed dispatch was made inside the window; a wake with none of these - a tick
// alone is none - is not, and one whose window has not passed is pending.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_report_judges_each_wake_by_what_the_session_did_in_its_window() {
    let t = told::dir("lane-watchdog-judge");
    let repo = t.path();
    karo_gate_core::ci::fixtures::git(repo, &["init", "-q"]);
    let common = &repo.join(".git");
    lane(common);
    let events = t.path().join("events");
    std::fs::create_dir_all(&events).unwrap();
    // 2026-12-12T00:00:00Z and the hours after it
    let base = 1_797_033_600.0;
    let wake = |h: f64, kind: &str, evidence: Value| json!({"event": "wake", "t": base + h * 3600.0, "found": [{"kind": kind, "evidence": evidence}]});
    let log = [
        wake(0.0, "owed-due", json!({"owed": [1]})),
        wake(1.0, "pick", json!({"picks": ["477 T5"]})),
        wake(
            2.0,
            "dispatch",
            json!({"bundle": "/c/.git/karo-lane/reviews/9.md"}),
        ),
        wake(3.0, "pick", json!({})),
        wake(4.0, "stall", json!({})),
        wake(5.0, "stall", json!({})),
        wake(1000.0, "stall", json!({})),
        json!({"event": "stop", "reason": "nothing owed"}),
    ];
    let text: String = log.iter().map(|l| l.to_string() + "\n").collect();
    std::fs::write(karo_text::names::lane_dir(common).join(state::LOG), text).unwrap();
    let owed = json!({"note": "x", "state": "done", "done": "2026-12-12T00:05:00Z"});
    std::fs::write(common.join(karo_lane::owed_due::FILE), format!("{owed}\n")).unwrap();
    let brief = json!({"utc": "2026-12-12T01:03:00Z", "event": "brief", "detail": "477 T5"});
    std::fs::write(
        common.join(karo_text::names::POOL_LOG),
        format!("{brief}\n"),
    )
    .unwrap();
    let launch = json!({"t": "2026-12-12T02:01:00.000Z", "ev": "PostToolUse", "tool": "Agent", "bundle": "/c/.git/karo-lane/reviews/9.md"});
    std::fs::write(events.join("477.jsonl"), format!("{launch}\n")).unwrap();
    // a filing 2 min after the 4th hour's wake, as a standalone task's file; a tick 2 min after the 5th's
    let own = "---\nid: S9\ntitle: a find\ntype: Lane\n---\n";
    let at = |hour: f64| base + hour * 3600.0 + 120.0;
    tasks_commit(repo, at(4.0), "../../standalone-tasks/S9.md", own);
    tasks_commit(repo, at(5.0), "tasks.md", "- [X] T9 a find\n");
    let said = super::super::judge::report(common, &events, 600.0, (0.0, base + 10.0 * 3600.0));
    assert_eq!(
        said[0],
        "watchdog: 6 wake(s) judged, 4 correct (67%); 1 pending (inside the 600 s window); 1 stop(s) recorded; 0 tree(s) freed by the watch itself"
    );
    let (pick, dispatch, stall) = (
        "  pick: 1 of 2 correct".to_owned(),
        "  dispatch: 1 of 1 correct".to_owned(),
        "  stall: 1 of 2 correct".to_owned(),
    );
    let all = [pick, dispatch, stall].iter().all(|k| said.contains(k));
    assert!(all, "{said:?}");
    let rate = "watchdog: UNACTED 0.40 ± 0.20 wake(s) an hour acted on by nobody, 4 in 10.0 hours";
    assert!(said.iter().any(|l| l == rate), "{said:?}");
    // (a brief or a filing is not the session's own act: the runner makes them at all hours)
    // from a time on: the wakes of the 4th and the 5th hour alone
    let later = (base + 4.0 * 3600.0, base + 6.0 * 3600.0);
    let said = super::super::judge::report(common, &events, 600.0, later);
    let two = said[0].starts_with("watchdog: 2 wake(s) judged, 1 correct");
    assert!(two, "{said:?}");
    let rate = "watchdog: UNACTED 1.00 ± 0.71 wake(s) an hour acted on by nobody, 2 in 2.0 hours";
    assert!(said.iter().any(|l| l == rate), "{said:?}");
    let since =
        |s: &'static str| report_cli(common, &move |k| (k == "SINCE").then(|| s.to_owned()), base);
    assert_eq!(since("yesterday").code, 2);
    assert_eq!(since("2026-12-12T00:00:00Z").code, 0);
    // no wakes: none judged
    let empty = told::dir("lane-watchdog-judge-none");
    let none = super::super::judge::report(empty.path(), &events, 600.0, (0.0, base));
    let flags = "watchdog: slow runs: 0 flag(s), 0 with no answer; 0 marked right, 0 false alarm(s), 0 not marked; 0 miss(es)";
    assert!(none.iter().any(|l| l == flags), "{none:?}");
    let zero = none[0].starts_with("watchdog: 0 wake(s) judged, 0 correct (0%)");
    assert!(zero, "{none:?}");
}

// The report names each runner restart and give-up that the lane's log holds since the watch's last start, a supervisor's or the
// tier's revive, with the runner, the pid that died and why. One before the start is not named, and with none since it the report
// says so. With no start recorded there is no line.
// Asserts COORDINATOR_KEPT_AWAKE.watchdog_idle_wake.
// Asserts POOL_TREES_KEPT_BUSY.wake_elsewhere.
#[test]
fn the_report_names_the_runner_restarts_since_the_watch_s_start() {
    let t = told::dir("lane-watchdog-restarts");
    let common = t.path();
    lane(common);
    let at = |s: &str| {
        let t = karo_os::iso::parse(s).unwrap();
        json!({"utc": s, "t": t, "event": "start"})
    };
    let write = |file: &str, lines: &[Value]| {
        let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
        std::fs::write(karo_text::names::lane_dir(common).join(file), text).unwrap();
    };
    let restart = |utc: &str, sup: &str, died: u32, why: &str| json!({"utc": utc, "event": "restart", "supervisor": sup, "died": died, "why": why, "n": 1, "outcome": "restarted"});
    let log = [
        restart("2026-12-17T09:00:00Z", "lane", 11, "before the watch"),
        restart(
            "2026-12-17T10:05:00Z",
            "lane",
            42,
            "it was killed (no stop line), with work waiting (batch lane-9 open)",
        ),
        json!({"utc": "2026-12-17T10:06:00Z", "event": "restart", "tier": "check", "killed": 77, "outcome": "restarted"}),
        json!({"utc": "2026-12-17T10:06:30Z", "event": "restart", "tier": "check", "killed": 77, "outcome": "held"}),
        json!({"utc": "2026-12-17T10:07:00Z", "event": "gave-up", "tier": "check", "supervisor": "check", "died": 78, "why": "it stopped on error: x, with work waiting (2 change(s))"}),
    ];
    write(karo_text::names::LANE_LOG, &log);
    let said = |now| super::super::judge::report(common, common, 600.0, (0.0, now));
    // no start recorded: no line
    let now = karo_os::iso::parse("2026-12-17T11:00:00Z").unwrap();
    let none = said(now);
    assert!(!none.iter().any(|l| l.contains("restart")), "{none:?}");
    write(
        state::LOG,
        &[at("2026-12-17T08:00:00Z"), at("2026-12-17T10:00:00Z")],
    );
    let lines = said(now);
    let restarts: Vec<&String> = lines.iter().filter(|l| l.contains("restart")).collect();
    assert_eq!(
        restarts,
        [
            "watchdog: 4 runner restart line(s) since the watch's start at 2026-12-17T10:00:00Z - make lane shows the lane",
            "  2026-12-17T10:05:00Z the lane's runner restarted (pid 42 died): it was killed (no stop line), with work waiting (batch lane-9 open)",
            "  2026-12-17T10:06:00Z the correctness tier's runner restarted (pid 77 died)",
            "  2026-12-17T10:06:30Z the correctness tier's runner restart held (pid 77 died)",
            "  2026-12-17T10:07:00Z the correctness tier's runner not restarted again, its supervisor gave up (pid 78 died): it stopped on error: x, with work waiting (2 change(s))",
        ]
    );
    // a later start: none since it
    write(state::LOG, &[at("2026-12-17T10:30:00Z")]);
    let later = said(now);
    let head = "watchdog: 0 runner restart line(s) since the watch's start at 2026-12-17T10:30:00Z";
    assert_eq!(later.last().map(String::as_str), Some(head));
}
