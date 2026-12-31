// An ident's adversarial reviewer criteria: kept in the ident's own `criteria.md`, each a `## <criterion>` heading and the text
// under it, and given to the shared reviewer agent that applies it in that agent's bundle. This way a few shared agents serve every
// decision; written into the agents' own briefs, the criteria would need an agent for each decision.
//
// An `enforcement` entry of kind `reviewer` names its criterion in `what` (the heading's text) and the existing agent that applies
// it in `agent` (a file `.claude/agents/<agent>.md`). The check ([`check`]) refuses one with no agent, an agent with no file, and a
// criterion `criteria.md` lacks. The one bundle that carries a criterion is the plan review's (`karo_gate_plan::plan::rule_first`).
// A `self_assessment` entry of kind `reviewer` is for the agent that assesses the decision (`process-assessor`), and is not read here.

use std::path::Path;

use serde_json::Value;

use super::DIR;

// The names of the `##` sections of a `criteria.md`.
fn sections(text: &str) -> Vec<&str> {
    let names = text.lines().filter_map(|line| line.strip_prefix("## "));
    names.map(str::trim).collect()
}

// The `reviewer` entries of `v`'s `enforcement`, each its criterion (`what`) and its 1-based place.
fn reviewers(v: &Value) -> Vec<(usize, &Value)> {
    v.get("enforcement")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter(|(_, e)| e.get("kind").and_then(Value::as_str) == Some("reviewer"))
        .map(|(n, e)| (n + 1, e))
        .collect()
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

// PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.criterion_kept_with_decision, REVIEWER_CRITERIA_IN_BUNDLE.no_agent_for_one_criterion
// The check of ident `name`'s `ident.json` `v` at `root`: each `enforcement` `reviewer` entry names an agent with a file and a
// criterion `criteria.md` holds (an entry with no `what` is the declaration's own refusal).
pub(super) fn check(root: &Path, name: &str, v: &Value, problems: &mut Vec<String>) {
    let file = format!("{DIR}/{name}/criteria.md");
    let held = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
    let held = sections(&held);
    for (n, entry) in reviewers(v) {
        let Some(criterion) = text(entry, "what") else {
            continue;
        };
        match text(entry, "agent") {
            None => problems.push(format!("{name}'s enforcement entry {n} is a reviewer's with no agent - \"agent\": the existing agent that applies the criterion, its file .claude/agents/<agent>.md (plan D17)")),
            Some(agent) if !root.join(".claude/agents").join(format!("{agent}.md")).is_file() => problems.push(format!("{name}'s enforcement entry {n} names the agent {agent}, which has no file .claude/agents/{agent}.md - name an existing agent (plan D17: no new reviewer is made for a criterion)")),
            Some(_) => {}
        }
        if !held.contains(&criterion) {
            problems.push(format!("{name}'s enforcement entry {n} names the criterion \"{criterion}\", which {file} lacks - write it there under the heading `## {criterion}` (plan D17)"));
        }
    }
}
