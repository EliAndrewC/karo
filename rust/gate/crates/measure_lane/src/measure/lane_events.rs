// `make lane-events`: how many lines of one event the lane's log holds since a time, and each of them, so that a look at a process
// change can count what the lane or a hand-in recorded. A log that is missing is refused, never read as none.

use std::fmt::Write as _;
use std::path::Path;

use karo_check_rounds::checks::arbiter::epoch_iso;
use karo_gate_core::record::args::{parse, Spec};
use serde_json::Value;

use super::reply;
use crate::Reply;

const USAGE: &str =
    "usage: karo-gate measure lane-events --lane <karo-lane dir> --event <name> --since ISO\n";

fn usage(why: &str) -> Reply {
    let said = format!("{USAGE}karo-gate measure lane-events: error: {why}\n");
    reply(String::new(), said, 2)
}

// `karo-gate measure lane-events --lane <dir> --event <name> --since ISO`: the count's line, then each line counted as the log has it.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let specs = ["--lane", "--event", "--since"].map(Spec::value);
    let p = match parse(args, &specs) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let (event, since) = (p.text("--event", ""), p.text("--since", ""));
    let from = epoch_iso(since);
    if event.is_empty() || from <= 0.0 {
        return usage("--event takes a name, --since an ISO UTC stamp");
    }
    let log = Path::new(p.text("--lane", "")).join("lane.jsonl");
    let text = match std::fs::read_to_string(&log) {
        Ok(text) => text,
        Err(e) => return usage(&format!("{}: {e}", log.display())),
    };
    let counted = |line: &&str| {
        serde_json::from_str::<Value>(line).is_ok_and(|l| {
            l["event"] == event && epoch_iso(l["utc"].as_str().unwrap_or_default()) >= from
        })
    };
    let found: Vec<&str> = text.lines().filter(counted).collect();
    let mut out = format!("lane-events: {} {event} since {since}\n", found.len());
    for line in found {
        let _ = writeln!(out, "{line}");
    }
    reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests {
    use super::cli;

    // Would catch another event's line counted, one from before the window, and a log that is not there read as none.
    #[test]
    fn an_event_s_lines_since_a_time_are_counted_and_a_missing_log_is_refused() {
        let dir = karo_gate_core::ci::fixtures::no_repo("lane-events");
        let there = dir.display().to_string();
        let ask = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
            cli(&words)
        };
        let whole = [
            "--lane",
            &there,
            "--event",
            "claims-unread",
            "--since",
            "2026-12-31T00:00:00Z",
        ];
        assert_eq!(ask(&whole).code, 2);
        let in_it = r#"{"utc":"2026-12-31T00:00:00Z","event":"claims-unread","by":"hand-in"}"#;
        let log = format!(
            "{}\n{}\nnot a line\n{in_it}\n",
            in_it.replace("12-31", "12-30"),
            in_it.replace("claims-unread", "owed")
        );
        std::fs::write(dir.join("lane.jsonl"), log).unwrap();
        let said = ask(&whole);
        let want = format!("lane-events: 1 claims-unread since 2026-12-31T00:00:00Z\n{in_it}\n");
        assert_eq!((said.code, said.stdout), (0, want));
        assert_eq!(ask(&["--nope"]).code, 2);
        assert_eq!(ask(&["--lane", &there, "--event", "owed"]).code, 2);
    }
}
