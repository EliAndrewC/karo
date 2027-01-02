// The one reader names what `git ls-files --others --exclude-standard` names, whatever stands in the tree, and a hold scans once.

use std::path::Path;

use super::{
    files, git_z, given, held, holds, lines, listed, moved, own, read_tree, scans, since, taken,
    under, with_tracked,
};
use karo_os::tempdir::TempDir;

fn put(root: &Path, names: &[&str]) {
    for name in names {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x\n").unwrap();
    }
}

// A repository on disk: tracked files, one changed, one staged under another name, and new files of every kind `status` words its own
// way.
fn tree(name: &str) -> TempDir {
    let root = TempDir::new(name);
    assert!(git_z(root.path(), &["init", "-q"]).is_some());
    filled(root)
}

// [`tree`], its repository held in memory.
fn held_tree(name: &str) -> TempDir {
    let root = TempDir::new(name);
    karo_os::testkit::git::run(&root.path().to_string_lossy(), &["init", "-q"]);
    filled(root)
}

fn filled(root: TempDir) -> TempDir {
    let git = |args: &[&str]| assert!(git_z(root.path(), args).is_some(), "{args:?}");
    git(&["config", "core.untrackedCache", "true"]);
    put(root.path(), &["a.rs", "docs/b.md", "docs/deep/c.md"]);
    std::fs::write(root.path().join(".gitignore"), "*.log\nbuilt/\n").unwrap();
    git(&["add", "-A"]);
    git(&["mv", "docs/b.md", "docs/moved.md"]);
    std::fs::write(root.path().join("a.rs"), "changed\n").unwrap();
    put(
        root.path(),
        &[
            "new.rs",
            "docs/new.md",
            "docs/a b.md",
            "docs/caf\u{e9}.md",
            "fresh/one.md",
            "fresh/deep/two.rs",
            "fresh/deep/no.log",
            ":odd/three.md",
            "built/x.rs",
            "only/ignored.log",
        ],
    );
    root
}

#[test]
fn the_reader_names_what_ls_files_names() {
    let root = tree("untracked-same");
    let found = files(root.path()).unwrap();
    assert_eq!(
        found,
        [
            ":odd/three.md",
            "docs/a b.md",
            "docs/caf\u{e9}.md",
            "docs/new.md",
            "fresh/deep/two.rs",
            "fresh/one.md",
            "new.rs",
        ]
    );
    assert_eq!(listed(root.path(), &[]).unwrap(), found);
    assert_eq!(lines(root.path()), found.join("\n") + "\n");
    // a cache the index keeps still sees a file that came and one that went
    assert!(git_z(root.path(), &["update-index", "--untracked-cache"]).is_some());
    put(root.path(), &["docs/deep/late.md"]);
    std::fs::remove_file(root.path().join("docs/new.md")).unwrap();
    let after = files(root.path()).unwrap();
    assert!(after.contains(&"docs/deep/late.md".to_owned()));
    assert!(!after.contains(&"docs/new.md".to_owned()));
    assert_eq!(listed(root.path(), &[]).unwrap(), after);
}

#[test]
fn a_caller_takes_the_paths_it_needs() {
    let root = tree("untracked-under");
    for specs in [
        &["docs"][..],
        &["docs/", "new.rs"],
        &["*.rs"],
        &["fresh/*.rs"],
        &[],
    ] {
        let git = listed(root.path(), specs).unwrap();
        assert_eq!(under(root.path(), specs), git, "{specs:?}");
    }
    assert!(!taken(&["doc"], "docs/new.md") && !taken(&["a*a.rs"], "a.rs"));
    assert_eq!(
        with_tracked(root.path(), &["*.rs"]).unwrap(),
        ["a.rs", "fresh/deep/two.rs", "new.rs"]
    );
    // below the top, as `ls-files` names them there
    let below = files(&root.path().join("fresh")).unwrap();
    assert_eq!(below, ["deep/two.rs", "one.md"]);
}

#[test]
fn no_repository_is_no_answer() {
    let bare = TempDir::new("untracked-none");
    let _none = karo_os::testkit::git::elsewhere();
    assert_eq!(files(bare.path()), None);
    assert!(under(bare.path(), &[]).is_empty() && lines(bare.path()).is_empty());
    assert_eq!(with_tracked(bare.path(), &[]), None);
    // a `.git` git cannot read
    std::fs::write(bare.path().join(".git"), "nothing").unwrap();
    assert_eq!(files(bare.path()), None);
}

#[test]
fn a_hold_scans_a_tree_once_and_ends_with_its_call() {
    let root = held_tree("untracked-held");
    let count = || under(root.path(), &["docs"]).len();
    let _ = scans();
    assert_eq!((count(), count()), (3, 3));
    assert_eq!(scans(), 2);
    held(|| {
        assert_eq!(count(), 3);
        put(root.path(), &["docs/late.md"]);
        assert_eq!(held(count), 3);
    });
    assert_eq!(scans(), 1);
    assert_eq!(count(), 4);
    let unwound = std::panic::catch_unwind(|| held(|| panic!("inside")));
    assert!(unwound.is_err());
    assert_eq!((count(), count()), (4, 4));
    assert_eq!(scans(), 3);
}

// Catches git asked again for every file of the tree within a hold, a list of some paths given for the whole or the whole for some,
// one tree's given for another's, and a list kept past its hold.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_hold_lists_a_tree_once_and_ends_with_its_call() {
    let (root, other) = (held_tree("untracked-list"), held_tree("untracked-other"));
    let all = |of: &TempDir| with_tracked(of.path(), &[]).unwrap();
    let was = all(&root);
    let late = |of: &TempDir| all(of).contains(&"docs/late.md".to_owned());
    held(|| {
        let docs = with_tracked(root.path(), &["docs"]).unwrap();
        assert!(docs.len() < was.len());
        assert_eq!(all(&root), was);
        karo_os::testkit::git::run(&root.path().to_string_lossy(), &["rm", "-q", "-f", "a.rs"]);
        assert_eq!(all(&root), was);
        assert_eq!(with_tracked(root.path(), &["docs"]), Some(docs));
        put(other.path(), &["docs/late.md"]);
        assert!(late(&other) && !late(&root));
    });
    assert!(!all(&root).contains(&"a.rs".to_owned()));
}

// Catches a scan that misses a way a tracked file can differ from the index: a kept check would stand over the edit.
#[test]
fn what_moved_is_what_ls_files_calls_new_or_modified() {
    let root = tree("untracked-moved");
    let at = root.path();
    let git = |args: &[&str]| assert!(git_z(at, args).is_some(), "{args:?}");
    put(at, &["gone.rs", "staged.rs", "twice.rs", "caf\u{e9} b.md"]);
    git(&["add", "-A"]);
    for (name, text) in [("twice.rs", "2\n"), ("caf\u{e9} b.md", "2\n")] {
        std::fs::write(at.join(name), text).unwrap();
    }
    std::fs::remove_file(at.join("gone.rs")).unwrap();
    put(at, &["meant.rs", "late/new.rs"]);
    git(&["add", "-N", "meant.rs"]);
    let by_ls_files = |root: &Path| {
        let mut all = listed(root, &[]).unwrap();
        all.extend(git_z(root, &["ls-files", "-z", "--modified"]).unwrap());
        all.sort();
        all
    };
    let sorted = |root: &Path| {
        let mut all = moved(root);
        all.sort();
        all
    };
    let found = sorted(at);
    assert_eq!(found, by_ls_files(at));
    let mut want = [
        "caf\u{e9} b.md",
        "gone.rs",
        "late/new.rs",
        "meant.rs",
        "twice.rs",
    ];
    want.sort_unstable();
    assert_eq!(found, want);
    // below the top, where `status` is not asked
    std::fs::write(at.join("docs/deep/c.md"), "2\n").unwrap();
    let below = at.join("docs");
    assert_eq!(sorted(&below), ["deep/c.md"]);
    assert!(moved(TempDir::new("untracked-moved-none").path()).is_empty());
}

// The reading of `root` as `builder-green.sh tree` makes it, its index left as it was.
fn reading(root: &Path) -> String {
    let index = std::fs::read(root.join(".git/index")).unwrap();
    git_z(root, &["add", "-A"]).unwrap();
    let tree = git_z(root, &["write-tree"]).unwrap().concat();
    std::fs::write(root.join(".git/index"), index).unwrap();
    format!("{} {}", tree.trim(), root.display())
}

// Catches a check told of other files by the reading handed to it than by the disk, and one that still looks at the disk.
#[test]
fn a_reading_handed_on_names_what_a_scan_does_and_asks_nothing_of_the_disk() {
    let root = tree("untracked-read");
    let at = root.path();
    std::fs::remove_file(at.join("docs/deep/c.md")).unwrap();
    let sorted = || {
        let mut all = moved(at);
        all.sort();
        (files(at), all)
    };
    let by_scan = sorted();
    let said = reading(at);
    assert_eq!(given(&said, sorted), by_scan);
    put(at, &["later.rs"]);
    assert_eq!(given(&said, sorted), by_scan);
    assert_ne!(sorted(), by_scan);
    let read = given(&said, || since(at, "HEAD"));
    assert_eq!(read, ["HEAD", said.split(' ').next().unwrap()]);
}

// Catches a reading taken for another tree than its own, or one git does not hold: a diff against it fails, and a caller sees no change.
#[test]
fn a_reading_of_another_tree_or_of_none_is_not_taken() {
    let root = tree("untracked-read-other");
    let at = root.path();
    let said = reading(at);
    let id = said.split(' ').next().unwrap();
    let other = TempDir::new("untracked-read-elsewhere");
    let here = at.display();
    let none = [
        format!("{id} {}", other.path().display()),
        format!("{id} /no/such/tree"),
        format!(" {here}"),
        format!("{} {here}", "0".repeat(40)),
        String::new(),
    ];
    for said in none {
        assert_eq!(given(&said, || read_tree(at)), None, "{said}");
        assert_eq!(given(&said, || since(at, "HEAD")), ["HEAD"], "{said}");
    }
    // below the top no path of the tree's is as the caller's
    assert_eq!(given(&said, || read_tree(&at.join("docs"))), None);
    // the one given before stands again after an inner one
    let after = given(&said, || {
        given("", || ());
        read_tree(at)
    });
    assert_eq!(after.as_deref(), Some(id));
}

// Catches a project's check that reads karo's files through the project's links, and one that passes over a link within the project or
// one whose target is gone from it.
#[test]
fn a_link_out_of_the_tree_is_none_of_its_own_files() {
    let dir = TempDir::new("untracked-own");
    let (root, tools) = (dir.path().join("project"), dir.path().join("tools"));
    put(&tools, &["agent.md"]);
    put(&root, &["docs/a.md"]);
    let link = |to: &Path, at: &str| std::os::unix::fs::symlink(to, root.join(at)).unwrap();
    link(&tools.join("agent.md"), "out.md");
    link(Path::new("../tools/agent.md"), "out-by-steps.md");
    link(&tools, "out-folder");
    link(&tools.join("gone.md"), "out-gone.md");
    link(Path::new("docs/a.md"), "in.md");
    link(&root.join("docs/a.md"), "in-whole.md");
    link(Path::new("docs/gone.md"), "in-gone.md");
    let kept = [
        "docs/a.md",
        "in.md",
        "in-whole.md",
        "in-gone.md",
        "no-file.md",
    ];
    let out = ["out.md", "out-by-steps.md", "out-folder", "out-gone.md"];
    let all = kept.iter().chain(&out).map(|p| (*p).to_owned()).collect();
    assert_eq!(own(&root, all), kept);
}

// Catches git asked again of a tree it said it holds, and its answer for one tree or work tree taken for another's.
#[test]
fn git_is_asked_once_whether_it_holds_the_tree_read() {
    let root = held_tree("untracked-held-once");
    let at = root.path();
    git_z(at, &["add", "-A"]).unwrap();
    let id = git_z(at, &["write-tree"]).unwrap().concat();
    let id = id.trim();
    let started = karo_os::testkit::git::asked;
    assert!(holds(at, id));
    let before = started();
    assert!(holds(at, id));
    assert_eq!(started(), before);
    assert!(!holds(at, &"0".repeat(40)));
    assert!(!holds(held_tree("untracked-held-elsewhere").path(), id));
}

// Would catch a tree whose new files stand in no new directory read short.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn new_files_beside_no_new_directory_are_named() {
    let root = held_tree("untracked-flat");
    let at = root.path();
    git_z(at, &["add", "-A"]).unwrap();
    put(at, &["flat.rs"]);
    assert_eq!(files(at).unwrap(), ["flat.rs"]);
}
