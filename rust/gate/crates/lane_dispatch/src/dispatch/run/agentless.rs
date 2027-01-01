// A BUILDER WHOSE PROJECT HAS NO AGENT FILE FOR IT. `claude` ends at once and says so on stderr. The sample project's first builder was
// started three times in 21 s and its restart reviewer once, each ending the same way (2026-12-31, S3351), so such an end is told as the
// fault it is, with its mend, and starts nothing.

use std::path::Path;

use karo_text::layout::Layout;
use serde_json::Value;

use super::restart::feature_ids;
use crate::dispatch::stderr_of;

// What the builder of dispatch line `d` under `common` owes where `claude` found no agent file for it, by its stderr; else None.
pub(super) fn of(common: &Path, d: &Value) -> Option<String> {
    let out = d["agent_log"].as_str()?;
    let said = std::fs::read_to_string(stderr_of(Path::new(out))).ok()?;
    // `--agent 'builder' not found. Available agents: claude, Explore`
    let line = said
        .lines()
        .find(|l| l.contains("--agent '") && l.contains("' not found"))?;
    let agent = line.split('\'').nth(1).unwrap_or_default();
    let project = Layout::from_common(common).main_checkout();
    let (feature, tasks) = feature_ids(d["task"].as_str().unwrap_or_default());
    Some(format!(
        "it never began: {} has no agent file `.claude/agents/{agent}.md` on its develop, so it is not started again. make project-add NAME=<its name>, in the tools' project, links it there where the tools have one; then make builder-tree-release T={tasks} F={feature}",
        project.display()
    ))
}
