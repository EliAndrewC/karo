// The counts of landed speed-ups on develop's two kept builds, filed by the runner (`snapshot/kept_counts.rs`), the filing program a stand-in.

use karo_os::testkit::says;

use super::again::{batch, filer};
use super::*;

// The result of `task`'s count, `said` after its name, made for the repository that holds `clone`: its folder.
fn counted(w: &World, task: &str, said: &str, clone: &Path) -> PathBuf {
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    let tools = w.common.join("tools");
    karo_text::env::set("KARO_TOOLS_DIR", &tools);
    let folder = tools.join("counts").join(task);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("clone"), format!("{}\n", clone.display())).unwrap();
    std::fs::write(folder.join("result"), format!("{task} {said}\n")).unwrap();
    folder
}

fn filed(folder: &Path) -> String {
    std::fs::read_to_string(folder.join("filed")).unwrap_or_default()
}

// Would catch a count with no gain that nobody is told of, one filed twice or after its task has closed, a gain filed, one not yet counted
// or of another repository filed, and a second result never come to.
// Asserts HOOK_AND_GUARD_BRANCH.kept_builds_counted.
// SLOW: four batches of the runner, one filing each at most, which is what it asks.
#[test]
fn a_count_with_no_gain_or_no_number_is_filed_once() {
    let w = World::new("kept-counts");
    let filer = filer(&w);
    batch(&w, 50.0, "rust/c/z.rs", "");
    let none = counted(&w, "S12", "NO GAIN: 99.9% left; karo-gate look", &w.root);
    let unread = counted(&w, "S13", "UNREAD: no kept build", &w.root);
    counted(&w, "S11", "SAVED: 50.0% left", &w.root);
    let other = counted(&w, "S10", "NO GAIN: 99.9% left", Path::new("/nowhere"));
    let under_way = counted(&w, "S14", "", &w.root);
    std::fs::remove_file(under_way.join("result")).unwrap();
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!((filer.count(), &*filed(&none)), (1, "S1"));
    let title = filer.told(0, "TASK_TITLE").unwrap();
    assert!(title.starts_with("S12's speed-up") && title.contains("taken out"));
    let section = w.common.join("karo-lane/kept-count.md");
    let text = std::fs::read_to_string(&section).unwrap();
    assert!(text.starts_with("---\nkept-count: S12\n---\n"), "{text}");
    assert!(text.contains("\n    S12 NO GAIN: 99.9% left; karo-gate look\n"));
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!((filer.count(), &*filed(&unread)), (2, "S2"));
    assert!(filer.told(1, "TASK_TITLE").unwrap().contains("by hand"));
    let text = std::fs::read_to_string(&section).unwrap();
    assert!(text.contains("S13 UNREAD: no kept build") && text.contains("make callgrind"));
    // cut short before it said so: its open task is found
    std::fs::remove_file(none.join("filed")).unwrap();
    batch(&w, 300.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), &*filed(&none)), (2, "S1"));
    assert_eq!(filed(&other), "");
    assert!(of(&w, "owed").is_empty());
}

// Would catch a filing that fails in silence, one that holds up the next result's, and a result lost with it.
// Asserts HOOK_AND_GUARD_BRANCH.kept_builds_counted.
// SLOW: three batches of the runner: a filing refused, the next one, and the first tried again.
#[test]
fn a_count_that_cannot_be_filed_is_said_once_and_holds_up_no_other() {
    let w = World::new("kept-counts-refused");
    let filer = filer(&w);
    let first = counted(&w, "S12", "NO GAIN: 99.9% left", &w.root);
    let second = counted(&w, "S13", "UNREAD: no kept build", &w.root);
    *filer.refuses.borrow_mut() = Some(says(2, ""));
    batch(&w, 100.0, "rust/c/a.rs", "");
    *filer.refuses.borrow_mut() = None;
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!((&*filed(&first), &*filed(&second)), ("", "S2"));
    let owed = of(&w, "owed");
    assert_eq!(owed.len(), 1);
    let line = owed[0]["line"].to_string();
    assert!(line.contains("count of S12's speed-up is due") && line.contains("make task-add"));
    batch(&w, 4000.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), &*filed(&first)), (3, "S3"));
}
