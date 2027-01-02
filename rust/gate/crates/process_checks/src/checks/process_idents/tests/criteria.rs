// An ident's reviewer criteria: the check of an enforcement `reviewer` entry against its ident's `criteria.md` and its agent's file.

use super::super::criteria::reaches;
use super::super::DIR;
use super::{ident, refused, run, with};
use crate::checks::tests::{held as repo, put};

const CRITERIA: &str = "# The reviewer criteria\n\n## No count above the measured\n\nA change that sets the builder count above the last measured capacity is a finding, as `.claude/agents/spec-fidelity.md` asks.\n";

fn reviewer(entries: &str) -> String {
    with(
        "enforcement",
        &format!("[{{\"kind\": \"tool\", \"what\": \"make quick\"}}, {entries}]"),
    )
}

const ENTRY: &str =
    r#"{"kind": "reviewer", "what": "No count above the measured", "agent": "spec-fidelity"}"#;

fn tree(tag: &str, json: &str, criteria: Option<&str>) -> karo_os::tempdir::TempDir {
    let root = repo(tag);
    ident(&root, "SOME_RULE", json);
    put(
        &root,
        ".claude/agents/spec-fidelity.md",
        "---\nname: spec-fidelity\n---\n<!-- PROCESS: SOME_RULE.count_measured -->\nIs a count above the measured?\n",
    );
    if let Some(text) = criteria {
        put(&root, &format!("{DIR}/SOME_RULE/criteria.md"), text);
    }
    root
}

// Asserts REVIEWER_CRITERIA_IN_BUNDLE.criterion_kept_with_decision.
// Asserts REVIEWER_CRITERIA_IN_BUNDLE.no_agent_for_one_criterion.
#[test]
fn an_enforcement_reviewer_entry_names_an_agent_with_a_file_and_a_criterion_criteria_md_holds() {
    let root = tree("pi-crit-good", &reviewer(ENTRY), Some(CRITERIA));
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    // a self-assessment's reviewer is the process assessor, so no agent and no criterion are asked of it
    let root = tree(
        "pi-crit-self",
        &with(
            "self_assessment",
            r#"[{"kind": "reviewer", "what": "the assessor"}]"#,
        ),
        None,
    );
    assert_eq!(run(&root, &[]).code, 0);

    let root = tree("pi-crit-none", &reviewer(ENTRY), None);
    refused(
        &run(&root, &[]),
        "SOME_RULE's enforcement entry 2 names the criterion \"No count above the measured\", which docs/process/SOME_RULE/criteria.md lacks - write it there under the heading `## No count above the measured` (plan D17)",
    );
    let root = tree(
        "pi-crit-lacks",
        &reviewer(ENTRY),
        Some("# Criteria\n\n## Another\n\ntext\n"),
    );
    refused(
        &run(&root, &[]),
        "which docs/process/SOME_RULE/criteria.md lacks",
    );
    let root = tree(
        "pi-crit-noagent",
        &reviewer(r#"{"kind": "reviewer", "what": "No count above the measured"}"#),
        Some(CRITERIA),
    );
    refused(
        &run(&root, &[]),
        "SOME_RULE's enforcement entry 2 is a reviewer's with no agent - \"agent\": the existing agent that applies the criterion, its file .claude/agents/<agent>.md (plan D17)",
    );
    let root = tree(
        "pi-crit-unknown",
        &reviewer(
            r#"{"kind": "reviewer", "what": "No count above the measured", "agent": "no-such"}"#,
        ),
        Some(CRITERIA),
    );
    refused(
        &run(&root, &[]),
        "SOME_RULE's enforcement entry 2 names the agent no-such, which has no file .claude/agents/no-such.md - name an existing agent (plan D17: no new reviewer is made for a criterion)",
    );
    // an entry with no what is the declaration's own refusal, named once
    let root = tree(
        "pi-crit-nowhat",
        &reviewer(r#"{"kind": "reviewer", "agent": "spec-fidelity"}"#),
        Some(CRITERIA),
    );
    let out = run(&root, &[]);
    refused(&out, "SOME_RULE's enforcement entry 2 says not what");
    assert!(!out.stderr.contains("lacks"), "{}", out.stderr);
}

// Would catch a criterion that no bundle carries and no agent's own file asks; a pointer under another criterion's heading, or to a file
// that does not cite the decision, taken for one that reaches; and a bundled criterion asked for a pointer.
// Asserts REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria.
#[test]
fn a_criterion_reaches_its_agent_in_a_bundle_or_by_the_agent_s_own_file() {
    let short = "does not reach its agent";
    let elsewhere = "## No count above the measured\n\nA finding.\n\n## Another\n\nAs `.claude/agents/spec-fidelity.md` asks.\n";
    let root = tree("pi-crit-nopoint", &reviewer(ENTRY), Some(elsewhere));
    refused(&run(&root, &[]), short);

    let root = tree("pi-crit-nocite", &reviewer(ENTRY), Some(CRITERIA));
    let brief = "<!-- PROCESS: SOME_RULE_ELSE.one -->\n";
    put(&root, ".claude/agents/spec-fidelity.md", brief);
    refused(&run(&root, &[]), short);

    let file = karo_gate_plan::plan::CRITERIA_BUNDLED[0];
    let (own, path) = ("Judge it.", ".claude/agents/rule-check.md");
    assert!(reaches("ANY", file, own, path, ""));
}
