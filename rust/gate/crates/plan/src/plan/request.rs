// The request that a plan review and the lint judge a section against: a feature's `request.md`, or a standalone task's own file.
//
// A standalone task has no feature, so its home holds no `request.md`: what was asked stands in its file, the title and the words before
// the heading of its section.

use std::path::Path;

use karo_os::plan_text::leading_tasks;
use karo_records::features::{archive, lookup::is_home_dir, task_view};

// The feature directory's whole request, its parts too where it is split; of the standalone tasks' home, the title, the description and the words before
// the section of each open task that a heading in `texts` names, and of no other task, so that one's words are never another's.
pub(super) fn of(spec_dir: &Path, texts: &[&str]) -> String {
    if !is_home_dir(spec_dir) {
        return archive::request::full_with(spec_dir, super::once::text);
    }
    let named: Vec<&str> = texts.iter().flat_map(|t| headed(t)).collect();
    super::once::files(spec_dir)
        .iter()
        .filter(|f| f.open && named.contains(&task_view::own_id(f)))
        .filter_map(|f| f.task.as_ref().ok())
        .map(|t| {
            let asked: Vec<&str> = t
                .text
                .lines()
                .take_while(|l| headed(l).is_empty())
                .collect();
            let asked = asked.join("\n");
            let about = [t.description.as_str(), asked.trim()];
            let about: Vec<&str> = about.into_iter().filter(|a| !a.is_empty()).collect();
            format!("## {}: {}\n\n{}\n\n", t.id, t.title, about.join("\n\n"))
        })
        .collect()
}

// The tasks whose own headings stand in `text`.
fn headed(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|l| l.starts_with('#'))
        .flat_map(|l| leading_tasks(l.trim_start_matches('#').trim_start()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Would catch a plan review shown a standalone task without its description or its details, or another task's.
    // Asserts TASK_IS_ITS_OWN_FILE.three_parts.
    #[test]
    fn a_standalone_task_s_request_is_its_title_description_and_details() {
        let dir = karo_os::tempdir::TempDir::new("request-parts");
        let home = dir.join("specs/open/standalone-tasks");
        std::fs::create_dir_all(&home).unwrap();
        let put = |id: &str, more: &str, details: &str| {
            let text = format!("---\nid: {id}\ntitle: a {id}\n{more}type: Lane\n---\n\n{details}### {id} (why)\n\nx\n");
            std::fs::write(home.join(format!("{id}.md")), text).unwrap();
        };
        put(
            "S1",
            "description: it is late\n",
            "**Details.**\n\nrust/a\n\n",
        );
        put("S2", "", "");
        let asked = of(&home, &["### S1 (why)\n"]);
        assert_eq!(
            asked,
            "## S1: a S1\n\nit is late\n\n**Details.**\n\nrust/a\n\n"
        );
        assert_eq!(of(&home, &["### S2 (why)\n"]), "## S2: a S2\n\n\n\n");
    }
}
