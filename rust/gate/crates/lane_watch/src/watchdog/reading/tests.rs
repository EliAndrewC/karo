// A queue of page sessions stuck or gone, over stand-in run logs, transcripts and processes.

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use karo_lane::pair::Pair;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{found, read_by, Finding, KIND, QUIET_S, RECENT_S};

// When everything here was last written.
const WROTE: f64 = 1_800_000_000.0;
const OPEN: &str = "started s1 p1-write.md\n";

struct World(TempDir);

impl World {
    // A queue `run-1.log` that says `text`, its one session's brief in the index, and a process that is no runner.
    fn new(tag: &str, text: &str) -> Self {
        let w = Self(TempDir::new(tag));
        w.write(
            &format!("{}/index.txt", folder()),
            "s1 /b/old.md\ns1 /b/p1-write.md\n",
            0.0,
        );
        w.log("run-1.log", text, 0.0);
        w.process("1", "init", "");
        w
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }

    // The file `rel` holding `text`, written `later` seconds after [`WROTE`].
    fn write(&self, rel: &str, text: &str, later: f64) {
        let file = self.at(rel);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        let f = std::fs::File::options().write(true).open(&file).unwrap();
        f.set_modified(UNIX_EPOCH + Duration::from_secs_f64(WROTE + later))
            .unwrap();
    }

    fn log(&self, name: &str, text: &str, later: f64) {
        self.write(&format!("{}/{name}", folder()), text, later);
    }

    fn process(&self, pid: &str, argv: &str, environ: &str) {
        self.write(
            &format!("proc/{pid}/cmdline"),
            &argv.replace(' ', "\0"),
            0.0,
        );
        self.write(&format!("proc/{pid}/environ"), environ, 0.0);
    }

    // The runner of `run-1.log`.
    fn runner(&self) {
        let log = self.at(&folder()).join("run-1.log");
        let argv = format!(
            "/t/tool page-session --work /t/pages n [] [] {} ",
            log.display()
        );
        self.process("7", &argv, "");
    }

    fn said(&self, secs: f64, log: &[Value]) -> Vec<Finding> {
        let (common, proc) = (self.at(".git"), self.at("proc"));
        let home = self.at("home").display().to_string();
        found(&common, &proc, Some(&home), (WROTE + secs, QUIET_S), log)
    }

    fn line(&self, secs: f64) -> String {
        let got: Vec<String> = self.said(secs, &[]).into_iter().map(|f| f.line).collect();
        got.join("\n")
    }
}

fn folder() -> String {
    format!(".git/{}", karo_project::text("{folders.reading-runs}"))
}

// A dead runner is said a minute on, with the session to resume and its latest brief, and once: no later check says it again. It would
// catch a queue that a crash ended, and one named every hour.
// Asserts AGENT_STALL_REPORTED.page_queue_woken.
#[test]
fn a_queue_whose_runner_is_gone_is_said_once_with_the_resume() {
    let w = World::new("page-queue-gone", OPEN);
    assert_eq!(w.line(59.0), "");
    let got = w.said(120.0, &[]);
    assert_eq!(got.len(), 1);
    let line = &got[0].line;
    assert!(line.contains("run-1.log is GONE: its runner ended before ALL DONE, its log last written 2 minutes ago"), "{line}");
    let held = line.contains("BRIEF=\"resume:s1:/b/p1-write.md\"");
    assert!(held, "{line}");
    let log =
        [json!({"event": "wake", "found": [{"kind": KIND, "evidence": got[0].evidence.clone()}]})];
    assert_eq!(w.said(9_000.0, &log), []);
}

// A queue that is over, one whose session a newer run took on, one two days old and a process table that cannot be read are none.
// Asserts AGENT_STALL_REPORTED.page_queue_woken.
#[test]
fn a_queue_that_is_over_or_taken_on_is_none() {
    for end in [
        "ended s1 rc=0\nALL DONE - NOT FILED: x\n",
        "STOPPED by the session\nALL DONE\n",
    ] {
        let w = World::new("page-queue-over", &format!("{OPEN}{end}"));
        assert_eq!(w.line(9_000.0), "", "{end}");
    }
    let w = World::new("page-queue-taken-on", OPEN);
    assert_eq!(w.line(RECENT_S + 1.0), "");
    w.log("run-2.log", &format!("{OPEN}ALL DONE\n"), 30.0);
    assert_eq!(w.line(9_000.0), "");
    let w = World::new("page-queue-no-proc", OPEN);
    std::fs::remove_dir_all(w.at("proc")).unwrap();
    assert_eq!(w.line(9_000.0), "");
}

// Where the queue stood between sessions, the line names what starts next.
// Asserts AGENT_STALL_REPORTED.page_queue_woken.
#[test]
fn a_queue_gone_between_sessions_names_what_starts_next() {
    let w = World::new("page-queue-none-started", "");
    assert!(w.line(120.0).contains("BRIEF=\"<its briefs>\""));
    let w = World::new("page-queue-ended", &format!("{OPEN}ended s1 rc=0\n"));
    assert!(w.line(120.0).contains("make file-pages"));
    let went = format!("{OPEN}ended s1 rc=0\ncontinued s1 -> s2\n");
    let w = World::new("page-queue-continued", &went);
    assert!(w.line(120.0).contains("/s1/continue.md\" TASKS="));
    let w = World::new("page-queue-stopped", &format!("{OPEN}STOPPED why\n"));
    let line = w.line(120.0);
    let held = line.contains("file its tree, all that a stopped queue has left");
    assert!(held, "{line}");
    assert!(!line.contains("resume:"), "{line}");
    let w = World::new("page-queue-no-brief", "started s9 x.md\n");
    assert!(w.line(120.0).contains("resume:s9:<its brief>"));
}

// A live runner whose session writes nothing is stuck past the bound, and said again only after it has moved and stuck again.
// Asserts AGENT_STALL_REPORTED.page_queue_woken.
#[test]
fn a_queue_with_a_live_runner_is_stuck_once_nothing_of_it_has_written() {
    let w = World::new("page-queue-stuck", OPEN);
    w.runner();
    assert_eq!(w.line(QUIET_S - 1.0), "");
    let line = w.line(QUIET_S);
    let held = line.contains(
        "STUCK: its runner lives, and neither it nor its session has written for 30 minutes",
    );
    assert!(held, "{line}");
    assert!(line.contains("STOP=pages REASON=\"stuck\""), "{line}");
    let first = w.said(QUIET_S, &[])[0].evidence.clone();
    let log = [json!({"event": "wake", "found": [{"kind": KIND, "evidence": first}]})];
    assert_eq!(w.said(9_000.0, &log), []);
    w.write("home/.claude/projects/p/s1.jsonl", "{}\n", 600.0);
    assert_eq!(w.line(QUIET_S + 599.0), "");
    w.write(
        "home/.claude/projects/p/s1/subagents/agent-a.jsonl",
        "{}\n",
        900.0,
    );
    assert_eq!(w.line(QUIET_S + 899.0), "");
    assert_eq!(w.said(QUIET_S + 900.0, &log).len(), 1);
}

// A session waiting on a long command, and a runner in the wait its log names, are at work. It would catch the alarm over a make that ran
// past the bound under load.
// Asserts AGENT_STALL_REPORTED.page_queue_woken.
#[test]
fn a_running_command_or_a_wait_the_log_names_explains_the_silence() {
    let w = World::new("page-queue-command", OPEN);
    w.runner();
    w.process("9", "bash -c make", "CLAUDE_CODE_SESSION_ID=s1");
    assert_eq!(w.line(9_000.0), "");
    w.process("9", "bash -c make", "CLAUDE_CODE_SESSION_ID=s2");
    assert!(w.line(9_000.0).contains("STUCK"));
    let wait = "failed s1 rc=1 - waiting 15 min (reset in 15), then resuming it (x)\n";
    let w = World::new("page-queue-wait", &format!("{OPEN}{wait}"));
    w.runner();
    assert_eq!(w.line(QUIET_S + 899.0), "");
    assert!(w.line(QUIET_S + 900.0).contains("STUCK"));
    let w = World::new("page-queue-filing", &format!("{OPEN}ended s1 rc=0\n"));
    w.runner();
    assert!(w.line(QUIET_S).contains("STUCK"));
}

// The factory's watchdog reads the other project worked as well, and that one's reads its own alone.
// Asserts AGENT_STALL_REPORTED.page_queue_woken.
#[test]
fn the_factory_reads_both_projects_queues() {
    let pair = Pair {
        factory: "/f/.git".into(),
        other: "/o/.git".into(),
        name: "o".into(),
    };
    let (f, o) = (Path::new("/f/.git"), Path::new("/o/.git"));
    assert_eq!(read_by(f, Some(&pair)), [f, o]);
    assert_eq!(read_by(o, Some(&pair)), [o]);
    assert_eq!(read_by(f, None), [f]);
}
