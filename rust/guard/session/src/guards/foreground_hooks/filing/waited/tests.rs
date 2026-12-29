// Which waits are on a filing, and the quiet job one is run as.

use std::path::Path;

use serde_json::json;

use super::super::super::tests::{ask, call, rewritten, told, world};
use super::is;
use karo_os::tempdir::TempDir;

// A transcript in `d` in which each of `calls` was sent, the last one last, after a line that is no record.
fn sent(d: &Path, calls: &[&str]) -> String {
    let line = |cmd: &&str| {
        let block = json!({"type": "tool_use", "name": "Bash", "input": {"command": cmd}});
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "quiet-job"}, block]}}).to_string()
    };
    let lines: Vec<String> = calls.iter().map(line).collect();
    let path = d.join("t.jsonl");
    std::fs::write(&path, format!("quiet-job {{\n{}\n", lines.join("\n"))).unwrap();
    path.display().to_string()
}

// A command that writes the script `name`.sh and starts it as a quiet job, as the session does.
fn start(name: &str, body: &str) -> String {
    format!("J=/tmp/j; cat > $J/{name}.sh <<'EOF'\ncd /c\n{body}\nEOF\nmake -s quiet-job SCRIPT=$J/{name}.sh WHAT=\"it\" | tail -1")
}

const WAIT: &str = "export BY_HAND_OK=\"were both filed; yes\"; sleep 4; f=$(ls -t /k/.git/karo-lane/jobs/*-ts.log | head -1); \
                    timeout 200 tail -n +1 -f \"$f\" 2>&1 | sed '/^ENDED/q' | cut -c1-500";

// The session's waits of 2026-12-29: 17:30Z on two filings, 16:58Z on a report. Would catch a wake kept for a filing's good end, and one
// taken from a wait on a measurement, on a job nobody can find, or from a command that does more than wait.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_wait_is_quiet_where_every_job_it_waits_for_only_files() {
    let d = TempDir::new("guard-waited");
    let files = start(
        "ts",
        "sleep 3; make -s task-add TITLE=x; make -s designate ADD=S9",
    );
    let measures = start("ts", "python3 -I count.py; echo ENDED");
    let on = |calls: &[&str], cmd: &str| is(cmd, d.path(), &sent(d.path(), calls), true);
    let until = "until grep -q ENDED $(ls -t /k/.git/karo-lane/jobs/*-ts.log | head -1); do read -t 2 < <(:); done; \
                 cat $(ls -t /k/.git/karo-lane/jobs/*-ts.log | head -1)";
    assert!(on(&[&measures, &files, "ls"], WAIT));
    assert!(on(&[&files], until));
    let test = "while [ $(wc -l < /k/.git/karo-lane/jobs/20261229T173026Z-ts.log) -lt 3 ]; do sleep 2; done";
    assert!(on(&[&files], test));
    // the last job so named is the one waited for
    assert!(!on(&[&files, &measures], WAIT));
    // no start to be found, and one whose script is gone
    assert!(!on(&["ls"], WAIT));
    assert!(!on(&["make quiet-job SCRIPT=/no/ts.sh WHAT=\"it\""], WAIT));
    assert!(!is(WAIT, d.path(), "/no/transcript", true));
    // a second job, which measures, waited for too
    let big = start("big", "python3 -I big.py");
    let both = format!("{WAIT}; tail -9 /k/.git/karo-lane/jobs/*-big.log");
    assert!(!on(&[&files, &big], &both));
    for more in [
        "make -s builder-brief T=S9",
        "bash /tmp/j/next.sh",
        "timeout 9 bash /tmp/j/next.sh",
        "echo \"$(make tick)\"",
        "python3 -I - <<'E'\ncat\nE",
        "cat `make tick`",
    ] {
        assert!(!on(&[&files], &format!("{WAIT}; {more}")), "{more}");
    }
    assert!(!on(&[&files], "sleep 5; cat /tmp/other.log"));
}

// The three calls of 2026-12-29, at 00:42Z, 02:37Z and 15:23Z, that started a filing's job and waited on it in one command, sent in the foreground.
// Would catch the wake they made past the cap, and a look at a log, or a job's start alone, taken out of the turn it answers in.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_foreground_wait_is_quiet_in_the_command_that_starts_its_job() {
    let d = TempDir::new("guard-waited-fore");
    let path = sent(d.path(), &[&start("ts", "make tick")]);
    let on = |cmd: &str| is(cmd, d.path(), &path, false);
    let wait = "for i in 1 2 3; do read -t 1 < <(:); done";
    let look = "cat $(ls -t /k/.git/karo-lane/jobs/*-ts.log | head -1) # GUARD_EDIT_OK: the page filed twice";
    let doubled = start(
        "ts",
        "make -s hand-fix COMMIT=1 ANSWERS=/a; make -s process-refs; make -s file-staged",
    );
    assert!(on(&format!("cd /c; {doubled}; {wait}; {look}")));
    let follow = "timeout 9 tail -f /k/.git/karo-lane/jobs/*-ts.log";
    assert!(on(&format!("{doubled}; {follow}")));
    assert!(on(&format!("{doubled}; sleep 4; {look}")));
    assert!(!on(&format!("{doubled}; {look}")));
    assert!(!on(&doubled));
    // a job that an earlier command started: the wait answers in its turn
    assert!(!on(&format!("{wait}; {look}")));
    // what the job prints is a dispatch to send, or a measurement
    for body in [
        "make hand-fix COMMIT=1 DO=bundle; make file-staged",
        "make pace; make tick",
    ] {
        let got = on(&format!("{}; {wait}; {look}", start("ts", body)));
        assert!(!got, "{body}");
    }
}

// Such a wait runs as a job of its own, sent in the background or with its job's start, and the session is told that nothing will wake it.
// Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
#[test]
fn a_wait_on_a_filing_runs_as_a_quiet_job() {
    let (dir, clone) = world("waited");
    let path = sent(dir.path(), &[&start("ts", "make -s task-add TITLE=x")]);
    let send = |cmd: &str, back: bool| {
        let mut c =
            call(&json!({"command": cmd, "description": "Wait", "run_in_background": back}));
        c["cwd"] = json!(clone);
        c["transcript_path"] = json!(path);
        c["tool_use_id"] = json!("toolu_0123456789");
        ask(&clone, &c)
    };
    let line = |got: &[_]| {
        rewritten(got).unwrap()["command"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let got = send(WAIT, true);
    assert!(line(&got).contains("jobs/wait-23456789.sh"), "{got:?}");
    assert!(told(&got).unwrap().contains("this wait is on a filing"));
    let both = format!("{}; {WAIT}", start("ts", "make tick"));
    assert!(line(&send(&both, false)).contains("jobs/wait-23456789.sh"));
    assert_eq!(line(&send(WAIT, false)), WAIT);
}
