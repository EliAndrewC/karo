// The effort an agent's row of `.settings/agent-models.json` asks. Claude Code takes the `model:` of an agent's file for `claude -p --agent`
// and passes over its `effort:`, so such a session runs at the user's own unless it is told (S3057: every one of 160 in a day ran at medium).
// The row and the file are written together and held equal by `make static`'s `agent-models` scan.

use std::path::Path;

use serde_json::Value;

// The rows, from a tree's root.
pub const ROWS: &str = ".settings/agent-models.json";

// The effort the row of `agent` in the tree at `tree` asks; none for a row on `session`, no row, or a file that does not read.
#[must_use]
pub fn of(tree: &Path, agent: &str) -> Option<String> {
    let text = std::fs::read_to_string(tree.join(ROWS)).ok()?;
    let rows: Value = serde_json::from_str(&text).ok()?;
    let effort = rows[agent]["effort"].as_str()?;
    (effort != "session").then(|| effort.to_owned())
}

// The words a launch with `args` in `tree` owes beside them: `--effort` and the row's, where they name an agent and no effort.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.session_tier_named
#[must_use]
pub fn owed(tree: &Path, args: &[String]) -> Vec<String> {
    if args.iter().any(|a| a == "--effort") {
        return Vec::new();
    }
    let named = args.windows(2).find(|w| w[0] == "--agent");
    let effort = named.and_then(|w| of(tree, &w[1]));
    effort.map_or_else(Vec::new, |e| vec!["--effort".to_owned(), e])
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
    // Catches a launch told no effort, one told a second effort over its own, and one of `session` told any.
    #[test]
    fn a_launch_owes_its_rows_effort_unless_it_names_one() {
        let tmp = karo_os::tempdir::TempDir::new("row-effort");
        let dir = tmp.path().to_path_buf();
        std::fs::create_dir_all(dir.join(".settings")).unwrap();
        let rows = r#"{"a": {"effort": "low"}, "b": {"effort": "session"}}"#;
        std::fs::write(dir.join(ROWS), rows).unwrap();
        let words = |w: &[&str]| owed(&dir, &w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
        assert_eq!(words(&["-p", "--agent", "a"]), ["--effort", "low"]);
        assert!(words(&["--agent", "a", "--effort", "high"]).is_empty());
        assert!(words(&["--agent", "b"]).is_empty());
        assert!(words(&["--agent", "none"]).is_empty());
        assert!(words(&["-p"]).is_empty());
    }
}
