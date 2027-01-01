// A title that tries a setting is refused through `make task-add` unless it names the setting's page.

use karo_gate_core::ci::fixtures::task_files;

use super::refusal;
use crate::held::repo;
use crate::tests::{env_of, root_of};

// The title that S2890 was filed with, cut.
const REPLAY: &str = "compiler-places tried again by a replay, no builder's work needed: six kept real builds started together at 9, 12 and 15 places";

const LIST: &str = r#"{
  "compiler-places": {"takes": "count", "default": "8", "sets": "the compilers at once", "place": "sheet"},
  "builders": {"takes": "count", "default": "6", "sets": "the builders at once", "place": "sheet"},
  "step-gap-s": {"takes": "seconds", "default": "60", "sets": "a gap", "place": "general"},
  "land-tier-wait-s": {"takes": "seconds", "default": "0", "sets": "a wait", "place": "never moved: nobody asked"}
}"#;

// Would catch a trial apart from the page filed, a title that names the page refused, one refused for a plain word or a setting only named,
// and a refusal that names another page than the setting's.
// Asserts SETTING_CHANGED_WITHOUT_TASK.view_from_the_page.
#[test]
fn a_title_that_tries_a_setting_apart_from_its_page_is_refused_writing_nothing() {
    let dir = repo("setting-trial");
    let root = root_of(&dir);
    task_files(&root.join("specs/open/features/468-x"), "- [ ] T01 a\n");
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    std::fs::write(root.join(".settings/knobs.json"), LIST).unwrap();
    let r = super::super::cli_with(&["468".to_owned()], &root, REPLAY, &env_of(&[]));
    assert_eq!(r.code, 2, "{}", r.stderr);
    let steps = "read .settings/sheets/compiler-places.md and `make settled SET=compiler-places`";
    assert!(r.stderr.contains(steps), "{}", r.stderr);
    let page = |title: &str| refusal(&root, title).map(|r| r.stderr);
    let general = page("a trial of step-gap-s at 30").unwrap();
    assert!(general.contains(".settings/sheets/general.md"), "{general}");
    for title in [
        "`builders` compared at 6 and 12",
        "compiler-places reads its file once, and is TRIED",
        "compiler-places=12 is no trial of compiler-places",
    ] {
        assert!(page(title).is_some(), "{title}");
    }
    for title in [
        &format!("{REPLAY}, judged by .settings/sheets/compiler-places.md"),
        "the trial of compiler-places is read again by make settled",
        "builders tried a second time to read the page",
        "compiler-places reads its file once",
        "land-tier-wait-s tried at 5",
        "rust/x/compiler-places.rs tried",
        "a replay of last week's builds",
        "compiler-places=12 tried",
        "my-compiler-places tried",
        "compiler-places-old tried",
        "compiler-places reads its file, says how many compilers run at once, and is tried",
    ] {
        assert_eq!(page(title), None, "{title}");
    }
}
