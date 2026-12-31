// An agent run as a session of its own whose replies say another effort than its row asks (S3057). The launches name the effort
// (`karo_lane_facts::row_effort`); this looks at what was really run, since Claude Code passed over the effort of an agent's file without
// a word, and no launch of ours would show another such thing.
//
// Only a session's transcript is read: an agent of the Agent tool runs at its file's effort. A row on `session` asks none, so no builder's
// run is told, whose effort the builder settings move. A run begun before the file that says its effort was last written is not judged, that
// file having perhaps asked something else then. Each run is said once.

use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};

use super::{stall, Finding};

pub const KIND: &str = "effort-off";
// How long after its last write a transcript is still looked at.
// PROCESS: GUESS
const BACK_S: u64 = 3600;
// How many lines from its top a transcript says its agent, its first time and its first reply in.
// PROCESS: GUESS
const HEAD: usize = 60;

// The agent, the start and the effort of the first reply of the session's transcript at `path`; none where its head lacks one.
fn head(path: &Path) -> Option<(String, String, String)> {
    let lines = BufReader::new(std::fs::File::open(path).ok()?).lines();
    let (mut agent, mut from) = (None, None);
    for line in lines.map_while(Result::ok).take(HEAD) {
        let row: Value = serde_json::from_str(&line).unwrap_or_default();
        let text = |key: &str| row[key].as_str().map(str::to_owned);
        agent = agent.or_else(|| text("agentSetting"));
        from = from.or_else(|| text("timestamp"));
        if let Some(effort) = text("effort").filter(|_| row["type"] == "assistant") {
            return Some((agent?, from?, effort));
        }
    }
    None
}

// The finding over the sessions of the trees of the project whose common directory is `common`, their transcripts under `home`, less
// those the watchdog's `log` has said.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
#[must_use]
pub fn found(common: &Path, home: Option<&str>, log: &[Value]) -> Option<Finding> {
    let layout = karo_text::layout::Layout::from_common(common);
    let tree = layout.coordinator();
    // when what `agent` is asked was last written
    let written = |agent: &str| {
        let place = karo_lane_facts::row_effort::place(&tree, agent);
        let at = std::fs::metadata(place).and_then(|m| m.modified()).ok()?;
        let at = at.duration_since(SystemTime::UNIX_EPOCH).ok()?;
        Some(super::stamp(at.as_secs_f64()))
    };
    // a tree's folder is its path, all but letters and digits a `-`
    let main: String = layout.main_checkout().to_string_lossy().into_owned();
    let main = main.replace(|c: char| !c.is_ascii_alphanumeric(), "-");
    let since = SystemTime::now() - Duration::from_secs(BACK_S);
    let entries = |dir: &Path| {
        let read = std::fs::read_dir(dir).into_iter().flatten();
        read.filter_map(Result::ok).map(|e| e.path())
    };
    let projects = Path::new(home?).join(".claude/projects");
    let ours = |dir: &Path| {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        name == main || name.starts_with(&format!("{main}-"))
    };
    let (mut lines, mut keys) = (Vec::new(), Vec::new());
    let mut paths: Vec<_> = entries(&projects)
        .filter(|d| ours(d))
        .flat_map(|d| entries(&d).collect::<Vec<_>>())
        .collect();
    paths.sort();
    for path in paths {
        let recent = std::fs::metadata(&path).and_then(|m| m.modified());
        if path.extension().is_none_or(|e| e != "jsonl") || recent.map_or(true, |at| at < since) {
            continue;
        }
        let key = path.file_stem().unwrap_or_default();
        let key = key.to_string_lossy().into_owned();
        let Some((agent, from, said)) = head(&path) else {
            continue;
        };
        let asked = karo_lane_facts::row_effort::of(&tree, &agent);
        if let Some(asked) = asked.filter(|a| *a != said) {
            if written(&agent).is_some_and(|w| from >= w) && !stall::said(log, KIND, &key) {
                lines.push(format!(
                    "{agent} ran at {said}, its row asks {asked}: {}",
                    path.display()
                ));
                keys.push(key);
            }
        }
    }
    // one key a finding, by which it is not said again: the rest are found at the next step
    let (line, key) = lines.into_iter().zip(keys).next()?;
    Some(Finding {
        kind: KIND,
        line: format!("watchdog: {line} - find the launch that passed no `--effort`, or why Claude Code passed it over, and file it"),
        evidence: json!({"key": key}),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
    // Catches a run at another effort than its row's passing unsaid, one at its row's or on `session` told, and one said twice.
    #[test]
    fn a_session_at_another_effort_than_its_rows_is_said_once() {
        let tmp = karo_os::tempdir::TempDir::new("effort-off");
        let tree = tmp.path().join("karo");
        std::fs::create_dir_all(tree.join(".settings")).unwrap();
        std::fs::create_dir_all(tree.join(".git")).unwrap();
        let rows = r#"{"a": {"effort": "low"}, "builder": {"effort": "session"}}"#;
        std::fs::write(tree.join(karo_lane_facts::row_effort::ROWS), rows).unwrap();
        let folder = tree
            .to_string_lossy()
            .replace(|c: char| !c.is_ascii_alphanumeric(), "-");
        let home = tmp.path().join("home");
        let project = home
            .join(".claude/projects")
            .join(format!("{folder}--worktrees-b1"));
        std::fs::create_dir_all(&project).unwrap();
        let put = |name: &str, agent: &str, from: &str, effort: &str| {
            let text = format!(
                "{{\"agentSetting\":\"{agent}\"}}\n{{\"type\":\"user\",\"timestamp\":\"{from}\"}}\n{{\"type\":\"assistant\",\"effort\":\"{effort}\"}}\n"
            );
            std::fs::write(project.join(name), text).unwrap();
        };
        put("right.jsonl", "a", "9999-01-01T00:00:00Z", "low");
        put("kept.jsonl", "builder", "9999-01-01T00:00:00Z", "medium");
        put("old.jsonl", "a", "2000-01-01T00:00:00Z", "medium");
        std::fs::write(project.join("notes.txt"), "x").unwrap();
        std::fs::write(project.join("empty.jsonl"), "").unwrap();
        let common = tree.join(".git");
        let home = home.to_string_lossy().into_owned();
        assert_eq!(found(&common, Some(&home), &[]), None);
        put("off.jsonl", "a", "9999-01-01T00:00:00Z", "medium");
        put("too.jsonl", "a", "9999-01-01T00:00:00Z", "high");
        let said = found(&common, Some(&home), &[]).unwrap();
        assert!(said.line.contains("its row asks low"), "{}", said.line);
        // a step cut short before its wake was logged finds the same run again
        assert_eq!(found(&common, Some(&home), &[]).unwrap(), said);
        let wake = |f: &Finding| json!({"event": "wake", "found": [{"kind": KIND, "evidence": f.evidence}]});
        // once logged, the other run is the next step's, and then none is left
        let mut log = vec![wake(&said)];
        let other = found(&common, Some(&home), &log).unwrap();
        assert_ne!(other.evidence, said.evidence);
        log.push(wake(&other));
        assert_eq!(found(&common, Some(&home), &log), None);
        // an agent linked from the tools, with no row here, is judged by its file there. Catches its runs passing unsaid.
        let tools = tmp.path().join("tools");
        std::fs::create_dir_all(&tools).unwrap();
        std::fs::create_dir_all(tree.join(".claude/agents")).unwrap();
        std::fs::write(tools.join("t.md"), "---\neffort: low\n---\n").unwrap();
        std::os::unix::fs::symlink(tools.join("t.md"), tree.join(".claude/agents/t.md")).unwrap();
        karo_text::env::set("KARO_TOOLS_DIR", &tools);
        put("before.jsonl", "t", "2000-01-01T00:00:00Z", "medium");
        assert_eq!(found(&common, Some(&home), &log), None);
        put("linked.jsonl", "t", "9999-01-01T00:00:00Z", "medium");
        let said = found(&common, Some(&home), &log).unwrap();
        assert!(
            said.line.contains("t ran at medium, its row asks low"),
            "{}",
            said.line
        );
    }
}
