// The previous verdict: recovered from the reviewers' transcripts, else from the Review history.

use super::*;

pub(super) fn text_of(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(b)) => b
            .iter()
            .filter(|x| field(x, "type") == "text")
            .map(|x| field(x, "text"))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

// The verdict in a reviewer's final message: that of an explicit "Verdict: <word>" line, else the last of the three words to
// appear. A NOT FAITHFUL is no FAITHFUL: read as one, it would start a new pass and its round count over. A reply that opens by
// saying it gives no verdict has none, whatever words it names.
pub(super) fn verdict_of(text: &str) -> String {
    if karo_records::features::no_verdict::gives_no_verdict(text) {
        return String::new();
    }
    let text = &karo_records::features::refusal::without_refusals(text);
    if let Some(word) = group_of(&STATED, text) {
        return word;
    }
    let mut best = ("", None);
    for v in VERDICTS {
        let at = text.rfind(v);
        if at > best.1 {
            best = (v, at);
        }
    }
    best.0.to_owned()
}

// Whether a subagent transcript may hold a review's verdict: its `.meta.json` names `spec-fidelity` or its twin, or there is none
// to read. A spec-cycle's transcript names the feature too and is the newest while the cycle waits on a round, so without this
// its own reply ("FAITHFUL at round 3") would be read as the previous verdict.
pub(super) fn is_reviewer(path: &Path) -> bool {
    let meta: Value = std::fs::read(path.with_extension("meta.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null);
    let kind = field(&meta, "agentType");
    kind.is_empty() || [AGENT, TWIN].contains(&kind)
}

// The reviewers' transcripts beside the session's own, newest first; one that cannot be read is left out.
pub(super) fn subagent_files(transcript: &str) -> Vec<PathBuf> {
    let Some(stem) = transcript.strip_suffix(".jsonl") else {
        return Vec::new();
    };
    let mut files: Vec<(SystemTime, PathBuf)> =
        std::fs::read_dir(Path::new(stem).join("subagents"))
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.starts_with("agent-")
                    && Path::new(&name).extension().is_some_and(|e| e == "jsonl")
            })
            .filter(|e| is_reviewer(&e.path()))
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
            .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.into_iter().map(|(_, p)| p).collect()
}

// The text and the word of the verdict in the newest subagent transcript that reviewed this feature.
// PROCESS: LATER_ROUND_READS_DIFF.verdict_recovered
pub(super) fn previous_verdict(transcript: &str, feature: &str) -> (String, String) {
    for file in subagent_files(transcript) {
        let bytes = std::fs::read(file).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let Some(first) = lines
            .first()
            .and_then(|l| serde_json::from_str::<Value>(l).ok())
        else {
            continue;
        };
        if reviewed_feature(&text_of(first.pointer("/message/content"))) != feature {
            continue;
        }
        for raw in lines.iter().rev() {
            let Ok(rec) = serde_json::from_str::<Value>(raw) else {
                continue;
            };
            let msg = rec.get("message").cloned().unwrap_or_default();
            let said = text_of(msg.get("content"));
            if field(&msg, "role") != "assistant" || said.trim().is_empty() {
                continue;
            }
            let word = verdict_of(&said);
            if !word.is_empty() {
                return (said, word);
            }
            break;
        }
    }
    (String::new(), String::new())
}

// The Review history's last entry, or "": the fallback when no transcript answers. A dated spec part's comes before that of
// `spec.md`.
pub(super) fn review_history(spec_md: &Path) -> String {
    closed::last_entry(spec_md)
}

pub(super) fn has_review_round(spec_md: &Path) -> bool {
    let entry = review_history(spec_md);
    ["spec-fidelity", "CHANGES REQUIRED", "FAITHFUL"]
        .iter()
        .any(|w| entry.contains(w))
}
