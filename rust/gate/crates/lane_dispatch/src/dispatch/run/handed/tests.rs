use karo_os::tempdir::TempDir;

use super::about;

// Asserts TOOL_CALLS_BATCHED.lookups_together.
// Would catch: a builder told only its task's id, so that it learns in one turn what to look for and looks in the next; a bundle's second task
// left out; a repair, a task with no file or a text that is no brief stopping the start.
#[test]
fn a_builder_s_prompt_says_what_each_of_its_tasks_is() {
    let dir = TempDir::new("handed-about");
    let home = "specs/open/standalone-tasks";
    std::fs::create_dir_all(dir.path().join(home)).unwrap();
    for (id, title) in [("S1", "a first thing"), ("S2", "a second")] {
        let text = format!(
            "---\nid: {id}\ntitle: {title}\ndescription: what {id} is about.\n---\n\nmore\n"
        );
        std::fs::write(dir.path().join(home).join(format!("{id}.md")), text).unwrap();
    }
    let block = |tasks: &str, more: &str| {
        let tree = dir.path().display();
        format!(
            "BUILDER-BRIEF standalone {tasks} KIND=fix JOBS=1 TREE={tree}\n{more}\nSTOP POINT x\n"
        )
    };
    let export =
        format!("Tree: `export SPECIFY_FEATURE=standalone-tasks SPECIFY_FEATURE_DIRECTORY={home}`");
    let said = |tasks: &str, more: &str| about(&block(tasks, more), dir.path());
    let first = "S1: a first thing. what S1 is about.\n";
    assert_eq!(said("S1", &export), first);
    let both = format!("{first}S2: a second. what S2 is about.\n");
    assert_eq!(said("S1,S2", &export), both);
    assert_eq!(said("S1,S9", &export), first);
    assert_eq!(said("S1", "REPAIR r3"), "");
    assert_eq!(about(&export, dir.path()), "");
}
