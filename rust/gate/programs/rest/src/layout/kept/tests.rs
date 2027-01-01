use super::{key, told, Us};
use karo_os::tempdir::TempDir;
use std::path::Path;

fn put(at: &Path) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, "").unwrap();
}

fn us(root: &Path) -> Us {
    Us {
        program: "/kept/karo-gate".into(),
        home: root.join("home"),
    }
}

// Would catch: a place that is not there told of, one that is there left out, and another task's notes told as this one's (S34 for S3, 1534 for 534).
#[test]
fn the_places_there_are_and_the_task_s_own_files() {
    let dir = TempDir::new("gate-kept");
    let common = dir.path().join("git");
    let bare = told(&common, Some("S3"), &us(dir.path()));
    assert_eq!(bare.lines().count(), 2, "{bare}");
    assert!(bare.starts_with("/kept/karo-gate  ") && bare.contains("no notes"));
    for name in [
        "karo-handoffs/standalone-S3-notes.md",
        "karo-handoffs/standalone-S34-notes.md",
        "karo-handoffs/534-T1-notes.md",
        "karo-handoffs/1534-T1-notes.md",
        "karo-reports/standalone-S3.md",
        "builder-pool.log",
    ] {
        put(&common.join(name));
    }
    put(&dir.path().join("home/.claude/projects/p/s.jsonl"));
    let own = |task: Option<&str>| -> Vec<String> {
        let all = told(&common, task, &us(dir.path()));
        let named = all.lines().filter_map(|l| l.strip_suffix("  of the task"));
        named
            .map(|l| l.rsplit('/').next().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        own(Some("S3")),
        ["standalone-S3-notes.md", "standalone-S3.md"]
    );
    assert_eq!(own(Some("534-T1")), ["534-T1-notes.md"]);
    assert!(own(None).is_empty());
    let all = told(&common, None, &us(dir.path()));
    assert!(all.contains("builder-pool.log  ") && all.contains("home/.claude/projects  "));
    let held = !all.contains("lane.jsonl") && !all.contains("no notes");
    assert!(held, "{all}");
}

// Would catch: a reviewer in a shared copy told of the copy's own empty folders, and sent to search the disk again.
#[test]
fn a_shared_copy_is_told_of_the_logs_of_the_repository_it_came_of() {
    let dir = TempDir::new("gate-kept-copy");
    let (ours, copy) = (dir.path().join("ours"), dir.path().join("copy"));
    put(&ours.join("karo-handoffs/standalone-S3-notes.md"));
    put(&copy.join("builder-pool.log"));
    let from = copy.join("objects/info/alternates");
    put(&from);
    std::fs::write(&from, format!("{}/objects\n", ours.display())).unwrap();
    let all = told(&copy, Some("S3"), &us(dir.path()));
    let named = format!(
        "{}/karo-handoffs/standalone-S3-notes.md  of the task",
        ours.display()
    );
    assert!(all.contains(&named), "{all}");
    assert!(!all.contains("builder-pool.log"), "{all}");
}

// Would catch: a word that is no task's id taken for one, whose files would then be said not to be there.
#[test]
fn a_task_is_named_as_its_files_name_it() {
    assert_eq!(key("S12").as_deref(), Some("S12"));
    assert_eq!(key("F534.T13").as_deref(), Some("534-T13"));
    for none in ["", "S", "T13", "S1x", "F534", "534.T13", "F534.13", "F.T1"] {
        assert_eq!(key(none), None, "{none}");
    }
}
