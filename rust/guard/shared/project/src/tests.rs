// Tests of the reader: which tree's names a command gets, and what a file that is wrong does. The projects are made up.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::{found, places, Names, FILE};

fn project(top: &Path, text: &str) {
    let file = top.join(FILE);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn data(names: &Names) -> Option<&str> {
    names.folder("data")
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_name_is_got_by_its_key_and_none_where_the_project_has_none() {
    let text = "[folders]\ndata = \"ledgers\"\n[files]\nsheet = \"a.md\"\n[lists]\nlogs = [\"a\", \"b\"]\n";
    let names = Names::read(text).unwrap();
    assert_eq!(
        (data(&names), names.file("sheet")),
        (Some("ledgers"), Some("a.md"))
    );
    assert_eq!(names.list("logs"), ["a", "b"]);
    assert_eq!((names.folder("sheet"), names.file("data")), (None, None));
    assert!(names.list("other").is_empty() && Names::default().list("logs").is_empty());
}

// Catches a value of the wrong kind read as a name the project does not have.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_value_of_the_wrong_kind_is_said() {
    for (text, why) in [
        ("data = \"a\"\n", "`data` stands in no table"),
        ("[folders]\ndata = 3\n", "`data` of [folders] is not a text"),
        (
            "[lists]\nlogs = \"a\"\n",
            "`logs` of [lists] is not a list of texts",
        ),
        (
            "[lists]\nlogs = [1]\n",
            "`logs` of [lists] is not a list of texts",
        ),
    ] {
        assert_eq!(Names::read(text), Err(why.to_owned()));
    }
    assert!(Names::read("<<<<<<< a\n").is_err());
}

// A checkout at `at` with its linked trees `b1` and `b2`.
fn checkout(at: &Path) -> [PathBuf; 2] {
    ["b1", "b2"].map(|id| {
        let (own, tree) = (
            at.join(".git/worktrees").join(id),
            at.join(".worktrees").join(id),
        );
        std::fs::create_dir_all(&own).unwrap();
        std::fs::create_dir_all(tree.join("src")).unwrap();
        std::fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
        tree
    })
}

// Catches a list that a tree is too old to have read as one with nothing in it, and an empty one of the tree's own passed over.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_list_the_tree_is_too_old_to_have_is_its_checkout_s() {
    let at = TempDir::new("project-list-kept");
    let [b1, b2] = checkout(&at);
    let kept = |tree: &Path| Names::at(tree).list_kept("heavy");
    project(&b1, "[lists]\nlogs = [\"a\"]\n");
    assert!(kept(&b1).is_empty() && Names::default().list_kept("heavy").is_empty());
    let coordinator = at.join(".worktrees/coordinator");
    project(
        &coordinator,
        "[lists]\nheavy = [\"from the coordinator\"]\n",
    );
    project(&at, "<<<<<<< a\n");
    assert_eq!(kept(&b1), ["from the coordinator"]);
    project(&at, "[lists]\nheavy = [\"from the checkout\"]\n");
    assert_eq!(kept(&b1), ["from the checkout"]);
    project(&b2, "[lists]\nheavy = []\n");
    assert!(kept(&b2).is_empty());
}

// Catches a tree older than the file left without its project's names, and one tree's names given to the next.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_tree_s_own_names_are_read_then_its_checkout_s_and_its_coordinator_s() {
    let dir = TempDir::new("project-names");
    let shop = dir.path().join("shop");
    let [new, old] = checkout(&shop);
    let read = |place: &Path| {
        let (names, said) = found(&[place.to_path_buf()]);
        assert!(said.is_empty(), "{said:?}");
        (names.folder("data").map(str::to_owned), names.top)
    };
    assert_eq!(read(&old), (None, None));
    let coordinator = shop.join(".worktrees/coordinator");
    for (top, name) in [(&coordinator, "third"), (&shop, "second"), (&new, "first")] {
        project(top, &format!("[folders]\ndata = \"{name}\"\n"));
        let place = if top == &new { &new } else { &old };
        assert_eq!(
            read(&place.join("src")),
            (Some(name.to_owned()), Some(top.clone()))
        );
    }
    assert_eq!(read(&old).0.as_deref(), Some("second"));
}

// Catches a session's project, or the gate's tree, naming the folders of another project that it works in.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn another_project_s_tree_never_takes_the_session_s_names() {
    let dir = TempDir::new("project-names-two");
    let (shop, farm, loose) = (
        dir.path().join("shop"),
        dir.path().join("farm"),
        dir.path().join("loose"),
    );
    checkout(&shop);
    checkout(&farm);
    std::fs::create_dir_all(&loose).unwrap();
    project(&shop, "[folders]\ndata = \"ledgers\"\n");
    assert_eq!(found(&[farm, shop.clone()]), (Names::default(), Vec::new()));
    assert_eq!(data(&found(&[loose, shop]).0), Some("ledgers"));
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_file_that_is_broken_or_missing_is_said() {
    let dir = TempDir::new("project-names-broken");
    let shop = dir.path().join("shop");
    let [b1, _] = checkout(&shop);
    let broken = |top: &Path| format!("{} is passed over, mend it: ", top.join(FILE).display());
    project(&b1, "<<<<<<< ours\n");
    project(&shop, "[folders]\ndata = \"kept\"\n");
    let (names, said) = found(&[b1.clone()]);
    assert_eq!(
        (data(&names), &names.top),
        (Some("kept"), &Some(shop.clone()))
    );
    let held = said.len() == 1 && said[0].starts_with(&broken(&b1));
    assert!(held, "{said:?}");
    // broken in the checkout itself: said once
    project(&shop, "<<<<<<< ours\n");
    let (names, said) = found(&[shop.clone()]);
    assert!(names == Names::default() && said.len() == 1, "{said:?}");
    // gone from a tree of this project
    std::fs::remove_dir_all(shop.join(".settings")).unwrap();
    std::fs::create_dir_all(shop.join("rust")).unwrap();
    std::fs::write(shop.join(super::settings::PROJECT_MARK), "").unwrap();
    let missing = super::settings::missing(&shop, FILE).unwrap();
    assert_eq!(found(&[shop]), (Names::default(), vec![missing]));
}

// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_project_is_looked_for_from_the_working_directory_first() {
    let told = [Some("/session".into()), Some("".into())];
    let all = places(Some(PathBuf::from("/work")), told);
    assert_eq!(all, [PathBuf::from("/work"), PathBuf::from("/session")]);
    assert!(places(None, [None, None]).is_empty());
}

// Catches a project that has not been given a new key read as having nothing for it, and an empty list it does give passed over for the tools'.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_list_not_given_is_the_tools_own_and_an_empty_one_is_the_project_s() {
    let text = "[lists]\nstages = [\"dough\", \"loaf\"]\nprocedures = []\n";
    let names = Names::read(text).unwrap();
    assert_eq!(names.list_or_own("stages"), ["dough", "loaf"]);
    assert!(names.list_or_own("procedures").is_empty());
    for none in [&names, &Names::default()] {
        assert!(!none.list_or_own("compiling-targets").is_empty());
        assert!(none.list_or_own("no-such-key").is_empty());
    }
    assert_eq!(Names::default().list_or_own("stages")[0], "now");
    // what a review's subject opens with is stored in the ledgers, so a project that does not say it still reads them
    assert_eq!(Names::default().name("subjects.panel"), Some("modal"));
}

// Catches a folder that a tree is too old to name read as named by nobody, so that a sweep finds nothing to do and says nothing.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_folder_the_tree_is_too_old_to_name_is_its_checkout_s() {
    let dir = TempDir::new("project-folder-kept");
    let [b1, _] = checkout(&dir);
    project(&dir, "[folders]\nbuilds = \"out\"\n");
    project(&b1, "[folders]\ndata = \"d\"\n");
    assert_eq!(Names::at(&b1).folder_kept("builds").as_deref(), Some("out"));
    project(&b1, "[folders]\nbuilds = \"own\"\n");
    assert_eq!(Names::at(&b1).folder_kept("builds").as_deref(), Some("own"));
    assert_eq!(Names::at(&b1).folder_kept("other"), None);
}

// Catches another project's tree judged by these names, and this project's own tree, one that names the same and one that names nothing
// taken for another's.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn only_another_checkout_that_names_otherwise_is_another_s() {
    let dir = TempDir::new("another-s");
    let made = |name: &str, names: Option<&str>| {
        let top = dir.path().join(name);
        std::fs::create_dir_all(top.join(".git")).unwrap();
        names.inspect(|text| project(&top, text));
        top
    };
    let mine = "[folders]\ndata = \"a\"\n";
    let own = Names::at(&made("own", Some(mine)));
    assert!(own.are_another_s(&made("other", Some("[folders]\ndata = \"b\"\n"))));
    assert!(!own.are_another_s(&made("twin", Some(mine))));
    assert!(!own.are_another_s(&made("bare", None)));
    project(&dir.path().join("own"), "[folders]\ndata = \"moved\"\n");
    assert!(!own.are_another_s(&dir.path().join("own")));
}

// Would catch: a value made once for the shop and once for the project mixed up, a warning lost, or a tree that is not there taken for
// another's.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_kept_value_is_made_once_and_warnings_are_said_by_line() {
    let kept = crate::Kept::new(|| 7);
    assert_eq!((*kept, *kept), (7, 7));
    assert_eq!(crate::lines_of(&["a".to_owned(), "b".to_owned()]), "a\nb\n");
    let dir = TempDir::new("project-gone");
    assert!(!Names::at(dir.path()).are_another_s(&dir.path().join("gone")));
}
