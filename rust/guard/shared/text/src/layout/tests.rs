use super::*;
use crate::builder_pool::{Tree, COORDINATOR};
use karo_os::tempdir::TempDir;

// A worktree at `tree` of the repository whose common directory is `common`: its `.git` file names `common/worktrees/<id>` (in
// `gitdir` form, as git writes it), whose `commondir` is `../..`.
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// The coordinator's entry written to the registry of `common`, which switches it to the worktree layout.
fn name_coordinator(common: &Path, tree: &Path) {
    let entry = Tree {
        tree: tree.to_path_buf(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::builder_pool::write(common, &[entry]).unwrap();
}

// Catches a repository with no pool answered with trees outside its own `.worktrees/`, or a tree only named `coordinator` in the
// registry, held by nobody, taken for the coordinator's.
#[test]
fn a_repository_whose_registry_holds_no_coordinator_is_its_own() {
    let dir = TempDir::new("layout-plain");
    let checkout = std::fs::canonicalize(dir.path()).unwrap().join("karo");
    let common = checkout.join(".git");
    let coord = checkout.join(".worktrees/coordinator");
    std::fs::create_dir_all(&common).unwrap();
    worktree(&common, &coord, "coordinator");
    let plain = |at: &Path| {
        let l = Layout::of(at).unwrap();
        assert!(!l.has_coordinator());
        assert_eq!(
            (l.main_checkout(), l.coordinator()),
            (checkout.clone(), checkout.clone())
        );
        assert_eq!(l.role_tree("land"), checkout.join(".worktrees/land"));
    };
    plain(&checkout);
    let free = Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    };
    crate::builder_pool::write(&common, &[free]).unwrap();
    plain(&checkout);
    plain(&coord);
}

// Catches an old path let by, another repository's own `.clones/` refused, or a refusal that names neither the migration nor the
// coordinator's tree.
// Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
#[test]
fn a_path_under_the_old_layout_is_refused_naming_the_migration() {
    let dir = TempDir::new("layout-old-path");
    let checkout = std::fs::canonicalize(dir.path()).unwrap().join("karo");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let old = checkout.join(".clones/mine/docs/a.md");
    assert_eq!(old_path(&old), None);
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    name_coordinator(&common, &coord);
    let why = old_path(&old).unwrap();
    for named in [
        &old.display().to_string(),
        MIGRATION,
        &coord.display().to_string(),
    ] {
        assert!(why.contains(named), "{why}");
    }
    let page = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(MIGRATION);
    assert!(page.is_file());
    for other in [
        coord.join("a.md"),
        checkout.join("a.md"),
        dir.join("none/.clones/x/a.md"),
    ] {
        assert_eq!(old_path(&other), None);
    }
}

#[test]
fn the_new_layout_answers_from_the_checkout_once_the_registry_names_the_coordinator() {
    let dir = TempDir::new("layout-new");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let checkout = root.join("karo");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    name_coordinator(&common, &coord);
    for at in [checkout.clone(), coord.clone(), b1.clone()] {
        let l = Layout::of(&at).unwrap();
        assert!(l.has_coordinator());
        assert_eq!(l.common(), common.as_path());
        assert_eq!(l.main_checkout(), checkout);
        assert_eq!(l.coordinator(), coord);
        // the switch record's home is the coordinator's tree, not the common directory's parent
        assert_eq!(l.switch_home(), coord);
        assert_eq!(l.carry_tree(), coord);
        assert_eq!(l.role_tree("land"), checkout.join(".worktrees/land"));
        assert_eq!(l.role_tree("b2"), checkout.join(".worktrees/b2"));
    }
}

#[test]
fn the_common_directory_is_read_from_the_files_alone() {
    let dir = TempDir::new("layout-common");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    // no `.git` above: no answer (a path under the temp root, which stands in no repository)
    let bare = root.join("nothing/here");
    std::fs::create_dir_all(&bare).unwrap();
    assert_eq!(common_dir(&bare), None);
    assert_eq!(Layout::of(&bare), None);
    // a `.git` file naming no gitdir: no answer
    let odd = root.join("odd");
    std::fs::create_dir_all(&odd).unwrap();
    std::fs::write(odd.join(".git"), "not a pointer\n").unwrap();
    assert_eq!(common_dir(&odd), None);
    // a relative `gitdir:` with no `commondir` (a submodule's): the git directory it names is the answer
    let sub = root.join("super/sub");
    std::fs::create_dir_all(root.join("super/.git/modules/sub")).unwrap();
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join(".git"), "gitdir: ../.git/modules/sub\n").unwrap();
    assert_eq!(common_dir(&sub), Some(root.join("super/.git/modules/sub")));
    // a `gitdir:` naming a directory that is gone: the path as written, uncanonical
    let gone = root.join("gone");
    std::fs::create_dir_all(&gone).unwrap();
    std::fs::write(gone.join(".git"), "gitdir: /no/such/gitdir\n").unwrap();
    assert_eq!(common_dir(&gone), Some(PathBuf::from("/no/such/gitdir")));
    // a `commondir` naming nothing: joined onto the gitdir's real form, so `<tree>/../g/nowhere` reads `<root>/g/nowhere`
    let wt = root.join("wt");
    std::fs::create_dir_all(root.join("g")).unwrap();
    std::fs::create_dir_all(&wt).unwrap();
    std::fs::write(root.join("g/commondir"), "nowhere\n").unwrap();
    std::fs::write(wt.join(".git"), "gitdir: ../g\n").unwrap();
    assert_eq!(common_dir(&wt), Some(root.join("g/nowhere")));
    // a common directory with no parent, the root, is its own owner
    let top = Layout::from_common(Path::new("/"));
    assert_eq!(
        (top.coordinator(), top.main_checkout()),
        (PathBuf::from("/"), PathBuf::from("/"))
    );
    assert_eq!(top.role_tree("land"), PathBuf::from("/.worktrees/land"));
}

// A tree's own git directory: `.git` itself where it is a directory or stands nowhere (never an ancestor's), else the directory a
// `.git` file names, absolute or relative to the tree; for the worktree layout's coordinator, its `worktrees/coordinator`.
#[test]
fn a_tree_s_own_git_directory_is_never_the_common_one() {
    let dir = TempDir::new("layout-own");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    let checkout = root.join("karo");
    let common = checkout.join(".git");
    std::fs::create_dir_all(common.join("refs")).unwrap();
    assert_eq!(own_git_dir(&checkout), common);
    let tree = checkout.join(".worktrees/coordinator");
    worktree(&common, &tree, "coordinator");
    name_coordinator(&common, &tree);
    let l = Layout::of(&tree).unwrap();
    assert!(l.has_coordinator());
    assert_eq!(
        own_git_dir(&l.coordinator()),
        common.join("worktrees/coordinator")
    );
    assert_ne!(own_git_dir(&tree), l.common());
    std::fs::write(
        tree.join(".git"),
        "gitdir: ../../.git/worktrees/coordinator\n",
    )
    .unwrap();
    assert_eq!(
        own_git_dir(&tree),
        tree.join("../../.git/worktrees/coordinator")
    );
    // a tree with no git of its own answers inside itself, never with the checkout's above it
    let bare = checkout.join("scratch");
    assert_eq!(own_git_dir(&bare), bare.join(".git"));
    // a .git file naming no gitdir is no pointer
    std::fs::create_dir_all(&bare).unwrap();
    std::fs::write(bare.join(".git"), "not a pointer\n").unwrap();
    assert_eq!(own_git_dir(&bare), bare.join(".git"));
}

// Catches a project being made told other places than it has once its registry is written.
#[test]
fn a_layout_being_made_answers_as_it_will_once_the_registry_is_written() {
    let dir = TempDir::new("layout-making");
    let common = dir.join("karo/.git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = dir.join("karo/.worktrees/coordinator");
    let moving = Layout::moving_in(&common, &coord);
    name_coordinator(&common, &coord);
    assert_eq!(moving, Layout::from_common(&common));
}

// The shared sheet is the main checkout's, shared by every session and tree: in its `.worktrees/`.
#[test]
fn the_shared_sheet_stands_where_the_trees_stand() {
    karo_project::testkit::shop();
    let name = karo_project::here().file("shared-sheet").unwrap();
    let dir = TempDir::new("layout-sheet");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    // every tree, and the checkout itself, read the checkout's `.worktrees/` sheet
    let checkout = root.join("new");
    let shared = checkout.join(".git");
    std::fs::create_dir_all(&shared).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&shared, &coord, "coordinator");
    let nb1 = checkout.join(".worktrees/b1");
    worktree(&shared, &nb1, "b1");
    name_coordinator(&shared, &coord);
    for at in [&checkout, &coord, &nb1] {
        let (got, want) = (shared_sheet(at), checkout.join(".worktrees").join(name));
        assert_eq!(got, Some(want), "{at:?}");
    }
}

// Catches the sheet of a path in no repository read anywhere but at the project the process works in, one with no sheet too.
#[test]
fn a_path_in_no_repository_has_the_project_s_own_sheet() {
    let own = shared_sheet(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert_eq!(shared_sheet(Path::new("/no/such/tree")), own);
}

// A `.git` file that names no directory, whatever its text, keeps `<root>/.git`; one that names a directory reads its
// `commondir`.
#[test]
fn a_git_file_that_names_no_directory_keeps_the_root_s_own() {
    let t = TempDir::new("layout-common-git-dir");
    let own = t.path().join(".git");
    assert_eq!(common_git_dir(t.path()), own);
    for text in ["gitdir:\n", "gitdir: \n", "see gitdir: ../x\n", ""] {
        std::fs::write(&own, text).unwrap();
        assert_eq!(common_git_dir(t.path()), own, "{text:?}");
    }
    let git = t.path().join("g/worktrees/w");
    std::fs::create_dir_all(&git).unwrap();
    std::fs::write(git.join("commondir"), "../..\n").unwrap();
    std::fs::write(&own, "gitdir: g/worktrees/w\n").unwrap();
    assert_eq!(
        common_git_dir(t.path()),
        t.path().join("g").canonicalize().unwrap()
    );
}

// A tree's git directory is settled by its files alone where what its `.git` is or names holds a `HEAD`, absolute and canonical as git
// prints it. Anything else is left to git, whose words a refusal then keeps: no `.git`, a `.git` file naming nothing or a directory that is
// gone, and a directory with no `HEAD`.
#[test]
fn a_git_directory_is_settled_by_the_files_only_where_it_holds_a_head() {
    let t = TempDir::new("layout-settled-git-dir");
    let main = t.path().join("main");
    let common = main.join(".git");
    std::fs::create_dir_all(&main).unwrap();
    assert_eq!(settled_git_dir(&main), None);
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(settled_git_dir(&main), None);
    std::fs::write(common.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    assert_eq!(settled_git_dir(&main), Some(common.canonicalize().unwrap()));
    // a linked tree's own directory, never the common one; its `HEAD` its own too
    let tree = t.path().join("linked");
    worktree(&common, &tree, "linked");
    assert_eq!(settled_git_dir(&tree), None);
    let own = common.join("worktrees/linked");
    std::fs::write(own.join("HEAD"), "ref: refs/heads/main\n").unwrap();
    let own = own.canonicalize().unwrap();
    assert_eq!(settled_git_dir(&tree), Some(own.clone()));
    // named from the tree, as git's relative worktrees are
    let dot = tree.join(".git");
    std::fs::write(&dot, "gitdir: ../main/.git/worktrees/linked\n").unwrap();
    assert_eq!(settled_git_dir(&tree), Some(own));
    for text in ["", "gitdir: \n", "gitdir: ../gone\n"] {
        std::fs::write(&dot, text).unwrap();
        assert_eq!(settled_git_dir(&tree), None, "{text:?}");
    }
}

// A feature's event log: under `KARO_EVENTS_DIR` where it names one, else the clone's common directory; `_unassigned` for no feature.
#[test]
fn a_feature_s_event_log_is_under_the_events_directory_or_the_common_one() {
    let dir = TempDir::new("layout-log-path");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let events = root.join(".git/karo-events");
    assert_eq!(log_path(&root, "500-f"), events.join("500-f.jsonl"));
    crate::env::set("KARO_EVENTS_DIR", "/e");
    assert_eq!(log_path(&root, "500-f"), Path::new("/e/500-f.jsonl"));
    let empty = |_: &str| Some(String::new());
    let unassigned = log_path_in(&root, "", &empty);
    assert_eq!(unassigned, events.join("_unassigned.jsonl"));
}

// Catches a scratch repository inside a tree, or a linked tree of one, taken for the project; and a repository in no project given one.
#[test]
fn the_project_is_the_one_around_a_scratch_repository() {
    let t = TempDir::new("layout-project");
    let root = t.path().canonicalize().unwrap();
    let checkout = root.join("karo");
    let common = checkout.join(".git");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    let scratch = b1.join("scratch");
    std::fs::create_dir_all(scratch.join(".git")).unwrap();
    std::fs::create_dir_all(scratch.join("in")).unwrap();
    let linked = b1.join("linked");
    worktree(&scratch.join(".git"), &linked, "linked");
    assert_eq!(Layout::project_of(&scratch), None);
    name_coordinator(&common, &checkout.join(".worktrees/coordinator"));
    for at in [&checkout, &b1, &scratch, &scratch.join("in"), &linked] {
        let found = Layout::project_of(at).map(|l| l.main_checkout());
        assert_eq!(found, Some(checkout.clone()), "{at:?}");
    }
    let apart = root.join("apart");
    std::fs::create_dir_all(apart.join(".git")).unwrap();
    assert_eq!(Layout::project_of(&apart), None);
}

// Catches another project's run sent to the tools' checkout: the answer is the repository's own, and with none, what was told.
// Asserts MAP_DECISIONS_MARKED_APART.one_project_counted.
#[test]
fn the_checkout_is_that_of_the_repository_told_and_no_path_written_in_the_code() {
    let t = TempDir::new("layout-checkout");
    let root = t.path().canonicalize().unwrap();
    let other = root.join("other");
    std::fs::create_dir_all(other.join(".git")).unwrap();
    let text = |p: &Path| p.to_str().unwrap().to_owned();
    assert_eq!(checkout(Some(&text(&other))), other);
    let bare = root.join("bare");
    assert_eq!(checkout(Some(&text(&bare))), bare);
    let here = Layout::project_of(Path::new(env!("CARGO_MANIFEST_DIR"))).map(|l| l.main_checkout());
    assert!(here.is_none_or(|h| checkout(None) == h));
    std::fs::write(root.join(MARK), "/served\n").unwrap();
    assert_eq!(
        served_from(&root.join("karo-guard")),
        Some(PathBuf::from("/served"))
    );
    assert_eq!(served_from(&other.join("karo-guard")), None);
}

// Catches a program that stands in no kept build told it serves a checkout.
#[test]
fn a_test_binary_serves_no_checkout() {
    assert_eq!(served_checkout(), None);
}

// Catches a `.git` file naming a directory no longer there answered with another repository's.
#[test]
fn a_git_file_naming_a_missing_directory_is_answered_as_named() {
    let t = karo_os::tempdir::TempDir::new("layout-gone-gitdir");
    let gone = t.path().join("gone");
    std::fs::write(
        t.path().join(".git"),
        format!("gitdir: {}\n", gone.display()),
    )
    .unwrap();
    assert_eq!(common_git_dir(t.path()), gone);
}

// Catches a common directory or a top answered from the files where git would answer otherwise or refuse: a checkout whose settings may
// say it has no work tree, a directory below a top, a linked tree git no longer knows.
#[test]
fn the_common_directory_and_the_top_are_said_only_where_the_files_settle_them() {
    let t = TempDir::new("layout-settled-places");
    let (main, tree) = (t.path().join("main"), t.path().join("linked"));
    let common = main.join(".git");
    worktree(&common, &tree, "linked");
    let own = common.join("worktrees/linked/HEAD");
    let both = |at: &Path| (settled_common_dir(at), settled_places(at));
    assert_eq!(both(&tree), (None, None));
    for head in [common.join("HEAD"), own.clone()] {
        std::fs::write(head, "ref: refs/heads/main\n").unwrap();
    }
    let real = common.canonicalize().unwrap();
    let top = tree.canonicalize().unwrap();
    assert_eq!(both(&tree), (Some(real.clone()), Some((real.clone(), top))));
    assert_eq!(both(&main), (Some(real), None));
    let below = tree.join("docs");
    std::fs::create_dir_all(&below).unwrap();
    assert_eq!(both(&below), (None, None));
    std::fs::remove_file(own).unwrap();
    assert_eq!(both(&tree), (None, None));
}
