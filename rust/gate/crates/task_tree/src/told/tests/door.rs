// The door of a described world, and what it does not start.

// Catches a door that files what it was to hold or refuse, a `make` of a described world started, and a mirrored repository not written.
// Asserts TESTS_DECIDE_ON_VALUES.no_process_started.
// SLOW: a described world
#[test]
fn a_described_door_holds_or_refuses_and_make_is_not_started() {
    let none = |_: &[&str]| crate::told::ended(0, "", "");
    let form = ["--file-beside", "abc"];
    let filed = crate::told::door(&none, "", &form);
    assert!(String::from_utf8_lossy(&filed.stdout).contains("filed abc"));
    let held = crate::told::door(&none, crate::told::HOLDING, &form);
    assert!(String::from_utf8_lossy(&held.stdout).contains("held back"));
    let refused = crate::told::door(&none, crate::told::REFUSING, &form);
    assert_eq!(refused.status.code(), Some(1));
    let (dir, root) = crate::told::world("told-make");
    let mut make = std::process::Command::new("make");
    make.arg("quick").current_dir(&root);
    let said = karo_os::spawn::answered(&make, "").unwrap();
    assert_eq!(said.status.code(), Some(2));
    dir.mirrored(&root);
}
