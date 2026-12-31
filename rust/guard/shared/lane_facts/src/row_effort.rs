// The effort an agent's row of `.settings/agent-models.json` asks. Claude Code takes the `model:` of an agent's file for `claude -p --agent`
// and passes over its `effort:`, so such a session runs at the user's own unless it is told (S3057: every one of 160 in a day ran at medium).
// The row and the file are written together and held equal by `make static`'s `agent-models` scan.
//
// A project of ours links the tools' own agents out of a kept build (`<tools>/running/source/`), which holds no rows. The project has no row for one
// either (S3284): its file says the effort, which the scan of the tools' own tree held equal to its row.

use std::path::{Path, PathBuf};

use serde_json::Value;

// The rows, from a tree's root.
pub const ROWS: &str = ".settings/agent-models.json";

// The file of `agent` in the kept build of the tools that `tree` links it from; none for a file of the tree's own, or one linked from elsewhere.
// PROCESS: CHECK_AGENT_PINS_ITS_TIER.tier_pinned
#[must_use]
pub fn linked(tree: &Path, agent: &str) -> Option<PathBuf> {
    linked_from(tree, agent, &karo_os::kept_build::tools()?)
}

fn linked_from(tree: &Path, agent: &str, tools: &Path) -> Option<PathBuf> {
    let file = tree.join(format!(".claude/agents/{agent}.md"));
    if !file.is_symlink() {
        return None;
    }
    let (file, tools) = (file.canonicalize().ok()?, tools.canonicalize().ok()?);
    file.starts_with(tools).then_some(file)
}

// The file that says what `agent` runs at in the tree at `tree`: the tools' own for one linked from them, else the tree's rows.
#[must_use]
pub fn place(tree: &Path, agent: &str) -> PathBuf {
    linked(tree, agent).unwrap_or_else(|| tree.join(ROWS))
}

// The `effort:` in the frontmatter of an agent file's `text`.
fn pinned(text: &str) -> Option<String> {
    let (head, _) = text.strip_prefix("---\n")?.split_once("\n---")?;
    let said = head.lines().find_map(|l| l.strip_prefix("effort:"))?;
    Some(said.trim().to_owned())
}

// The effort asked of `agent` in the tree at `tree`, by its [`place`]; none for one on `session`, no row, or a file that does not read.
#[must_use]
pub fn of(tree: &Path, agent: &str) -> Option<String> {
    let text = std::fs::read_to_string(place(tree, agent)).ok()?;
    if linked(tree, agent).is_some() {
        return pinned(&text);
    }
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

    // Asserts CHECK_AGENT_PINS_ITS_TIER.tier_pinned.
    // Catches a linked agent of the tools launched at the user's own effort, its project holding no row for it, or at a stale row's; and a file
    // linked from anywhere else taken for one of theirs.
    #[test]
    fn an_agent_linked_from_the_tools_runs_at_what_its_file_there_says() {
        let tmp = karo_os::tempdir::TempDir::new("row-effort-linked");
        let (tree, tools) = (tmp.path().join("project"), tmp.path().join("tools"));
        let (ours, theirs) = (tree.join(".claude/agents"), tools.join("good.1/agents"));
        for dir in [&ours, &theirs, &tree.join(".settings")] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let link = |to: &Path, name: &str| std::os::unix::fs::symlink(to, ours.join(name)).unwrap();
        link(Path::new("good.1"), "../../../tools/running");
        std::fs::write(theirs.join("a.md"), "---\neffort: low\n---\n").unwrap();
        std::fs::write(
            theirs.join("s.md"),
            "---\nname: s\n---\neffort: said in the body\n",
        )
        .unwrap();
        std::fs::write(ours.join("own.md"), "---\neffort: low\n---\n").unwrap();
        for agent in ["a.md", "s.md", "gone.md"] {
            link(&tools.join("running/agents").join(agent), agent);
        }
        link(&ours.join("own.md"), "alias.md");
        let rows = r#"{"a": {"effort": "max"}, "own": {"effort": "high"}}"#;
        std::fs::write(tree.join(ROWS), rows).unwrap();
        for (agent, there) in [
            ("a", true),
            ("s", true),
            ("gone", false),
            ("own", false),
            ("alias", false),
        ] {
            let got = linked_from(&tree, agent, &tools);
            assert_eq!(got.is_some(), there, "{agent}");
        }
        karo_text::env::set("KARO_TOOLS_DIR", &tools);
        assert_eq!(of(&tree, "a").as_deref(), Some("low"));
        assert_eq!(of(&tree, "s"), None);
        assert_eq!(of(&tree, "own").as_deref(), Some("high"));
    }
}
