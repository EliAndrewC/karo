// The steps a builder's runs held, from the event logs' `Phase` lines: a check's wait on a build slot, its compile and its tests, by the
// category `make task-time` books each to (`columns::category`); and the steps of no such work, a check's own, which
// [`super::parts::held`] tells by name. And when each tool call began, from the hooks' `PreToolUse` lines: a transcript dates a call by the
// message that sent it, so one sent behind a `make` in one message would be booked the whole wait for it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use karo_lane_facts::machine_load::ran::stretches;
use karo_os::iso;
use serde_json::Value;

use super::super::events::{or_s, ts, Event, Word};
use super::super::where_time::columns::{category, scratch_wait, OWN_STEPS};
use super::read::{written, Agent};

#[derive(Debug, Clone, PartialEq)]
pub struct Phase {
    pub sid: String,
    // The tree it ran in.
    pub tree: PathBuf,
    pub span: (f64, f64),
    // None for a check's step told by its name.
    pub cat: Option<&'static str>,
    // Its name and the make target it ran under; no name for a step told by none ([`named`]).
    pub step: Word,
    pub make: Word,
    // The process that ran it; none where the line does not say.
    pub run: Option<u64>,
}

// The span over which the shared cache served a build: it holds the build and the tests after it, and is no work of its own.
const SERVED: &str = "shared-build";

// The steps of a hand-in that stand end to end: its make until it reads its arguments, the whole of it, and the runner's start after it. The
// time past them is told by them.
pub const HANDED: [&str; 3] = ["found:make", "end", "lane-start"];

// Whether a step is told by its name: those of a check's own run, and of a hand-in those of [`HANDED`], the others being inside its `end`.
fn named(src: &str, step: &str) -> bool {
    ["rust", "check", "gate"].contains(&src) && step != SERVED
        || src == "hand-in" && HANDED.contains(&step)
}

// A line's phase, where it is one of a category or a step told by its name.
fn phase(line: &str) -> Option<Phase> {
    let fields: serde_json::Map<String, serde_json::Value> = serde_json::from_str(line).ok()?;
    let run = fields.get("run").and_then(Value::as_u64);
    let row = Event::from(fields);
    let at = |k: &str| ts(&or_s(&row, k)).ok();
    if scratch_wait(&row) {
        return None;
    }
    // a check's own step keeps its name here, which says more than their kind
    let cat = category(&row).filter(|c| *c != OWN_STEPS);
    let step = or_s(&row, "step");
    if cat.is_none() && !named(&or_s(&row, "src"), &step) {
        return None;
    }
    Some(Phase {
        sid: or_s(&row, "sid"),
        tree: or_s(&row, "clone").into(),
        span: (at("t0")?, at("t1")?),
        cat,
        step: step.as_str().into(),
        make: or_s(&row, "make").as_str().into(),
        run,
    })
}

// What the event logs say of the work: the steps, and when each tool call began, by its id.
#[derive(Debug, Default)]
pub struct Logged {
    pub phases: Vec<Phase>,
    pub starts: HashMap<String, f64>,
}

impl Logged {
    // What a log's `text` holds that ended at or after `since`, added.
    pub fn take(&mut self, text: &str, since: f64) {
        let lines = text.lines().filter(|l| l.contains("\"Phase\""));
        let phases = lines.filter_map(phase).filter(|p| p.span.1 >= since);
        self.phases.extend(phases);
        for line in text.lines().filter(|l| l.contains("\"PreToolUse\"")) {
            self.began(line, since);
        }
    }

    // The call that the `PreToolUse` line `line` tells of, where it began at or after `since`, added: what a report that tells of no phase takes alone.
    pub fn began(&mut self, line: &str, since: f64) {
        self.starts
            .extend(start(line).filter(|(_, at)| *at >= since));
    }

    // `agents`, each call begun when its hook saw it: one the logs do not hold keeps its message's time.
    // PROCESS: TASK_USAGE_LOGGED.spend_by_rule
    pub fn started(&self, agents: &[Agent]) -> Vec<Agent> {
        let mut out = agents.to_vec();
        for call in out.iter_mut().flat_map(|a| &mut a.calls) {
            let end = call.t1.unwrap_or(f64::MAX);
            if let Some(&at) = self.starts.get(&call.id) {
                call.t0 = at.min(end).max(call.t0);
            }
        }
        out
    }
}

// A `PreToolUse` line's call and time.
fn start(line: &str) -> Option<(String, f64)> {
    let row: Value = serde_json::from_str(line).ok()?;
    let at = ts(row["t"].as_str()?).ok()?;
    let id = row["id"].as_str().filter(|_| row["ev"] == "PreToolUse")?;
    Some((id.to_owned(), at))
}

// What the logs under the git common directory `common` hold that ended at or after `since`.
pub fn load(common: &Path, since: f64) -> Logged {
    let mut out = Logged::default();
    each(common, (since, iso::now()), &mut |text| {
        out.take(text, since)
    });
    out
}

// Every feature's event log under `common` written at or after `since`, `see` given the text of each from then until a while after `until`.
pub fn each(common: &Path, span: (f64, f64), see: &mut dyn FnMut(&str)) {
    each_of(common, &[span], see);
}

// The same of several `spans`, in order of time, no line given twice.
pub fn each_of(common: &Path, spans: &[(f64, f64)], see: &mut dyn FnMut(&str)) {
    let since = spans.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
    let logs = std::fs::read_dir(common.join("karo-events"));
    for file in logs.into_iter().flatten().flatten().map(|e| e.path()) {
        if file.extension().is_none_or(|x| x != "jsonl") || written(&file) < since {
            continue;
        }
        let mut text = Vec::new();
        // a log that cannot be opened, or read on, gives what was read of it
        let _ = stretches(&file, spans, &mut |l| text.extend_from_slice(l));
        see(&karo_text::lossy::owned(text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use karo_os::tempdir::TempDir;

    // Asserts TASK_USAGE_LOGGED.spend_by_rule.
    #[test]
    fn a_log_is_read_back_from_its_end_to_the_time_asked() {
        let dir = TempDir::new("usage-phases");
        let logs = dir.join("karo-events");
        std::fs::create_dir_all(&logs).unwrap();
        let line = |m: u32, step: &str, more: &str| {
            format!("{{\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"2026-12-19T10:{m:02}:00Z\",\"t1\":\"2026-12-19T10:{m:02}:30Z\",\"t\":\"2026-12-19T10:{m:02}:30Z\",\"clone\":\"/t/b2\",\"sid\":\"s1\"{more}}}")
        };
        let text = [
            line(0, "build", ""),
            line(10, "build", ""),
            "{\"ev\":\"Phase\",\"t\":\"2026-12-19T10:11:00Z\"}".to_owned(),
            line(20, "slot-wait", ",\"scratch\":true"),
            line(20, "slot-wait", ""),
            line(30, "test", ",\"make\":\"rust-test\""),
            line(31, "shared-build", ""),
            line(31, "end", ",\"make\":\"builder-done\"").replace("\"rust\"", "\"hand-in\""),
            line(32, "format", ",\"make\":\"builder-checks\",\"run\":7"),
            line(32, "times-back", ",\"make\":\"rust-test\""),
            line(33, "settle", "").replace("\"rust\"", "\"hand-in\""),
            "cut \"Phase\"".to_owned(),
        ];
        std::fs::write(logs.join("494-x.jsonl"), text.join("\n")).unwrap();
        std::fs::write(logs.join("notes.log"), text.join("\n")).unwrap();
        let since = ts("2026-12-19T10:05:00Z").unwrap();
        let got = load(&dir, since).phases;
        let cats: Vec<_> = got
            .iter()
            .map(|p| (p.cat, p.step.as_str(), p.make.as_str()))
            .collect();
        // the cache's span and a step inside a hand-in are none
        let want = [
            (Some("compile"), "build", ""),
            (Some("waiting on a build slot"), "slot-wait", ""),
            (Some("tests"), "test", "rust-test"),
            (None, "end", "builder-done"),
            (None, "format", "builder-checks"),
            // told by its own name, not its kind
            (None, "times-back", "rust-test"),
        ];
        assert_eq!(cats, want);
        let one = load(&dir, since).phases.swap_remove(4);
        assert_eq!(one.run, Some(7));
        assert_eq!((one.sid.as_str(), one.tree), ("s1", "/t/b2".into()));
        assert!((one.span.1 - one.span.0 - 30.0).abs() < f64::EPSILON);
        // a log last written before the time asked is not read, and none at all is none
        assert_eq!(load(&dir, karo_os::iso::now() + 60.0).phases, []);
        assert_eq!(load(&dir.join("none"), since).phases, []);
    }

    // Would catch a log read on to its end for a stretch long over, which made a report of three days read ten days more, and a step of the stretch left
    // out since it ended after it.
    // Asserts TASK_USAGE_LOGGED.spend_by_rule.
    #[test]
    fn a_log_is_read_no_further_than_the_stretch_asked() {
        let dir = TempDir::new("usage-past");
        let logs = dir.join("karo-events");
        std::fs::create_dir_all(&logs).unwrap();
        let line = |t: &str| format!("{{\"t\":\"{t}\",\"more\":\"{}\"}}\n", "x".repeat(1000));
        let old = line("2026-12-19T10:00:00Z") + &line("2026-12-19T18:00:00Z");
        let text = old.clone() + &line("2026-12-25T10:00:00Z").repeat(900);
        std::fs::write(logs.join("494-x.jsonl"), text).unwrap();
        let [since, until] =
            ["2026-12-19T09:00:00Z", "2026-12-19T12:00:00Z"].map(|t| ts(t).unwrap());
        let mut got = String::new();
        each(&dir, (since, until), &mut |text| got += text);
        assert!(got.starts_with(&old) && got.len() < 80 << 10);
    }

    // Asserts TASK_USAGE_LOGGED.spend_by_rule. A read sent beside a `make` in one message began when the `make` ended.
    #[test]
    fn a_call_begins_when_its_hook_saw_it_and_not_when_its_message_was_sent() {
        let dir = TempDir::new("usage-starts");
        let logs = dir.join("karo-events");
        std::fs::create_dir_all(&logs).unwrap();
        let line = |ev: &str, id: &str, t: &str| {
            format!("{{\"ev\":\"{ev}\",\"id\":\"{id}\",\"t\":\"2026-12-19T{t}Z\"}}")
        };
        let text = [
            line("PreToolUse", "queued", "10:02:00"),
            line("PostToolUse", "queued", "10:02:01"),
            line("PreToolUse", "early", "09:59:00"),
            line("PreToolUse", "late", "10:30:00"),
            "cut \"PreToolUse\"".to_owned(),
        ];
        std::fs::write(logs.join("494-x.jsonl"), text.join("\n")).unwrap();
        let at = |t: &str| ts(&format!("2026-12-19T{t}Z")).unwrap();
        let call = |id: &str| super::super::read::Call {
            id: id.to_owned(),
            t0: at("10:00:00"),
            t1: Some(at("10:02:01")),
            ..Default::default()
        };
        let agent = Agent {
            head: super::super::read::Head::Other,
            kind: String::new(),
            sid: String::new(),
            turns: Vec::new(),
            calls: ["queued", "early", "late", "unlogged"].map(call).to_vec(),
        };
        let got = load(&dir, at("09:00:00")).started(&[agent]);
        let began: Vec<f64> = got[0].calls.iter().map(|c| c.t0).collect();
        let want = ["10:02:00", "10:00:00", "10:02:01", "10:00:00"].map(at);
        assert_eq!(began, want);
    }
}
