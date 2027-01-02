// The parts of the reader's page.

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::super::limits;
use super::super::settings::Settings;
use super::*;

// Would catch a crate's reasons told the rarest first.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_crate_s_commonest_reason_comes_first() {
    let mut of = Of::default();
    of.why.insert("rare".to_owned(), 1);
    of.why.insert("often".to_owned(), 5);
    let told = of_crate((&"x".to_owned(), &of), "tasks", 3);
    assert!(told.find("often") < told.find("rare"), "{told}");
}

// Would catch a look that does not hold a figure told as if it read none.
// Asserts TARGET_TIME_RATCHETED.finished_tasks_looked_at.
#[test]
fn a_figure_that_the_look_lacks_is_said_to_be_none() {
    let dir = TempDir::new("pace-figure");
    let file = dir.join(limits::FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let row = json!([{"name": "x", "judge": "runner", "says": "s", "needs": "n", "limit": 1.0, "a_file": 0.0, "reason": "r"}]);
    std::fs::write(file, row.to_string()).unwrap();
    let all = limits::read(Settings::Tree(dir.path())).unwrap();
    let told = figure(dir.path(), (&json!({}), &Spent::default()), &all[0], &[]);
    assert!(told.contains("none"), "{told}");
}
