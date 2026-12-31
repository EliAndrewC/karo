// A feature's directory, its tasks' text and one task's line, as a brief, the queue and a handout's overlap read them. Apart from
// the brief, so that a handout does not build on it.

use std::path::{Path, PathBuf};

use karo_queue::builder_queue::repairs::staged::MAIN_KEY;
use karo_records::features::lookup::{feature, At};
use karo_records::features::tasks;

// `staging`'s ref.
pub static STAGING: karo_project::Kept<&str> =
    karo_project::Kept::new(|| karo_project::text("refs/heads/{branches.staging}"));

// The line of `task` in a feature's tasks, open or archived.
pub fn task_line(all: &str, task: &str) -> Option<String> {
    all.lines()
        .find(|l| {
            let rest = l.trim_start().strip_prefix("- [");
            rest.and_then(|r| r.get(3..))
                .and_then(|r| r.split_whitespace().next())
                == Some(task)
        })
        .map(str::to_owned)
}

// The directory of the one feature `key` names in `clone`, open or closed; none where it stands nowhere or twice.
#[must_use]
pub fn feature_dir(clone: &Path, key: &str) -> Option<PathBuf> {
    karo_gate_task_base::feature_at(clone, key).ok()
}

// The feature directory's name and its tasks' text (`tasks.md` and `tasks-done.md`): where `staged`, as `staging` holds them, else
// from the clone's own files. A `main` repair belongs to no feature, so it reads `main` and no text.
pub fn spec_of(
    clone: &Path,
    key: &str,
    main: bool,
    staged: bool,
) -> Result<(String, String), String> {
    if main {
        return Ok((MAIN_KEY.to_owned(), String::new()));
    }
    // the clone may stand behind `staging`, and lack a feature whose task the queue has picked
    let at = if staged {
        At::Rev(clone, *STAGING)
    } else {
        At::Tree(clone)
    };
    let found = feature(at, key)
        .map_err(|why| format!("builder-brief: refused - {why} ({})\n", clone.display()))?;
    let text = if staged {
        tasks::all_text_at(clone, *STAGING, key)
    } else {
        tasks::all_text(&clone.join(&found.path)).unwrap_or_default()
    };
    Ok((found.name, text))
}

#[cfg(test)]
mod tests {
    // Catches a feature found where it stands nowhere, missed where it stands, or a `main` repair read from a feature.
    #[test]
    fn a_feature_s_directory_is_found_in_the_clone_and_a_main_repair_reads_none() {
        let (_dir, root) = crate::told::layout_world("tasks-of-dir");
        let dir = super::feature_dir(&root, "9001").unwrap();
        assert!(dir.ends_with("specs/open/features/9001-x"));
        assert_eq!(super::feature_dir(&root, "9999"), None);
        let (name, text) = super::spec_of(&root, "9001", true, false).unwrap();
        assert_eq!((name.as_str(), text.as_str()), (super::MAIN_KEY, ""));
    }

    // Would catch a task the queue picked refused at its brief as of no feature, where the clone stands at a commit before the feature was
    // filed: in a project no session works in, nothing moves the clone.
    #[test]
    fn a_feature_the_clone_lacks_is_read_at_staging() {
        let (_dir, root) = crate::told::layout_world("tasks-of-behind");
        let git = |args: &[&str]| karo_gate_core::ci::fixtures::git(&root, args);
        let old = git(&["rev-parse", "HEAD"]);
        let at = root.join("specs/open/features/9002-new");
        karo_os::testkit::tasks::put(&at, "- [ ] T1 its work\n");
        git(&["add", "-A"]);
        git(&["commit", "-qm", "filed"]);
        git(&["update-ref", "refs/heads/staging", "HEAD"]);
        git(&["checkout", "-q", "--detach", &old]);
        assert!(!at.exists());
        let (name, text) = super::spec_of(&root, "9002", false, true).unwrap();
        assert_eq!(name, "9002-new");
        assert!(super::task_line(&text, "T1").is_some(), "{text}");
        let why = super::spec_of(&root, "9002", false, false).unwrap_err();
        assert!(why.starts_with("builder-brief: refused - "), "{why}");
    }
}
