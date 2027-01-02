// An ident's adversarial reviewer criteria: kept in the ident's own `criteria.md`, each a `## <criterion>` heading and the text
// under it, and given to the shared reviewer agent that applies it in that agent's bundle. This way a few shared agents serve every
// decision; written into the agents' own briefs, the criteria would need an agent for each decision.
//
// An `enforcement` entry of kind `reviewer` names its criterion in `what` (the heading's text) and the existing agent that applies
// it in `agent` (a file `.claude/agents/<agent>.md`). The check ([`check`]) refuses one with no agent, an agent with no file, a
// criterion `criteria.md` lacks, and one that reaches its agent neither in a bundle nor by the agent's own file ([`reaches`]).
// A `self_assessment` entry of kind `reviewer` is for the agent that assesses the decision (`process-assessor`), and is not read here.

use std::path::Path;

use karo_gate_plan::plan::CRITERIA_BUNDLED;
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

// The text under the heading `criterion` of a `criteria.md`, up to the next `##` heading.
fn under(held: &str, criterion: &str) -> String {
    let mut lines = held.lines();
    lines.find(|l| l.strip_prefix("## ").map(str::trim) == Some(criterion));
    let own: Vec<&str> = lines.take_while(|l| !l.starts_with("## ")).collect();
    own.join("\n")
}

// PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria
// Does a criterion of ident `name`, its text `own`, reach the agent whose file `path` is `brief`? In a bundle, whose writer reads
// `file`; or by the agent's own file, which `own` points to and which cites the decision where it asks the question.
pub(super) fn reaches(name: &str, file: &str, own: &str, path: &str, brief: &str) -> bool {
    let cites = || brief.contains(&format!("PROCESS: {name}."));
    CRITERIA_BUNDLED.contains(&file) || (own.contains(path) && cites())
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

// PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.criterion_kept_with_decision, REVIEWER_CRITERIA_IN_BUNDLE.no_agent_for_one_criterion
// The check of ident `name`'s `ident.json` `v` at `root`: each `enforcement` `reviewer` entry names an agent with a file and a
// criterion `criteria.md` holds, which reaches that agent (an entry with no `what` is the declaration's own refusal).
pub(super) fn check(root: &Path, name: &str, v: &Value, problems: &mut Vec<String>) {
    let file = format!("{DIR}/{name}/criteria.md");
    let held = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
    let headings = sections(&held);
    for (n, entry) in reviewers(v) {
        let Some(criterion) = text(entry, "what") else {
            continue;
        };
        let agent = text(entry, "agent");
        let path = format!(".claude/agents/{}.md", agent.unwrap_or_default());
        let brief = std::fs::read_to_string(root.join(&path)).ok();
        match agent {
            None => problems.push(format!("{name}'s enforcement entry {n} is a reviewer's with no agent - \"agent\": the existing agent that applies the criterion, its file .claude/agents/<agent>.md (plan D17)")),
            Some(agent) if brief.is_none() => problems.push(format!("{name}'s enforcement entry {n} names the agent {agent}, which has no file .claude/agents/{agent}.md - name an existing agent (plan D17: no new reviewer is made for a criterion)")),
            Some(_) => {}
        }
        if !headings.contains(&criterion) {
            problems.push(format!("{name}'s enforcement entry {n} names the criterion \"{criterion}\", which {file} lacks - write it there under the heading `## {criterion}` (plan D17)"));
        } else if brief.is_some_and(|b| !reaches(name, &file, &under(&held, criterion), &path, &b))
        {
            problems.push(format!("{name}'s enforcement entry {n}: the criterion \"{criterion}\" does not reach its agent - where the agent asks it of all its work, write the question in {path} with `<!-- PROCESS: {name}.<rule> -->` above it and name that file under the criterion's heading in {file}; where it is for some of that work alone, have the bundle's writer print {file} and add it to CRITERIA_BUNDLED (rust/gate/crates/plan/src/plan/rule_first/bundle.rs)"));
        }
    }
}
