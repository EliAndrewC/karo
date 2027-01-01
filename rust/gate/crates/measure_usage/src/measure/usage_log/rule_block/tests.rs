// What a finished task's line says of the six questions on a process change.

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::read::{agents, agents_alone, Agent, Index};
use super::super::tests::{brief_at, homes, logged, put, tasks, turn_at, NOW};
use super::super::{after::sweep, finished};

// Would catch the cost of the six questions on a process change missed, a whole turn booked to them for a part of its calls or of what it
// wrote, and a reviewer's search booked to the builder.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_cost_logged.
#[test]
fn a_task_s_line_says_what_the_six_questions_took() {
    let dir = TempDir::new("usage-log-block");
    let (homes, common) = (homes(&dir), dir.join("git"));
    let at = |p: &str| dir.join(".claude/projects/-karo--worktrees-b2").join(p);
    let block = "### T86 Questions: Process change, any work (x)\n";
    let half = format!("{block}# {}", "x".repeat(block.len() - 2));
    let bash = |c: &str| json!({"command": c});
    let history = bash("make rule-history RULE=A.one");
    let turn =
        |id: &str, uses: &[(&str, &str, Value)]| turn_at((NOW - 600, id), (100, 0, 0, 0), uses);
    let own = [
        brief_at(NOW - 600, "529", "T86"),
        turn(
            "m1",
            &[("a", "Bash", history.clone()), ("b", "Bash", bash("ls"))],
        ),
        turn(
            "m2",
            &[("c", "Edit", json!({"file_path": "p", "new_string": half}))],
        ),
        turn(
            "m3",
            &[("d", "Write", json!({"file_path": "p", "content": block}))],
        ),
        turn("m4", &[("e", "Bash", bash("ls"))]),
    ];
    put(&at("s1.jsonl"), &own.join("\n"));
    let review = turn("m5", &[("f", "Bash", history)]);
    put(&at("s1/subagents/agent-r.jsonl"), &review);
    finished(&common, ("529", &tasks(&["T86"])), &homes, NOW);
    sweep(&common, &homes, NOW + 600);
    // a report that does not tell it asks no call for it, and reads the rest the same
    let index = Index::of_project(&dir.join(".claude/projects/-karo--worktrees-b2"), 0.0);
    let found = index.of("529", &tasks(&["T86"]));
    let (with, alone) = (agents(&found), agents_alone(&found));
    let blocks = |of: &[Agent]| -> f64 { of.iter().flat_map(|a| &a.turns).map(|t| t.block).sum() };
    assert!(blocks(&with) > 1.0 && blocks(&alone).abs() < 1e-9);
    let calls = |of: &[Agent]| of.iter().map(|a| a.calls.len()).sum::<usize>();
    assert_eq!(calls(&with), calls(&alone));
    let line = &logged(&common)[1];
    assert_eq!(line["turns"], 5);
    assert_eq!(line["rule_block"], json!({"turns": 3, "tokens": 200}));
}
