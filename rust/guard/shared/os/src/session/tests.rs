use std::path::Path;

use serde_json::json;

use super::Session;

fn scratch(tag: &str) -> crate::tempdir::TempDir {
    let d = crate::tempdir::TempDir::new(&format!("guard-session-{tag}"));
    d
}

fn session(main: &Path, sessions: &Path, transcript: &str, id: &str) -> Session {
    let mut s = Session::from_input(
        &json!({"session_id": id, "cwd": "/nowhere", "transcript_path": transcript}),
    );
    s.main_seam = Some(main.to_string_lossy().into_owned());
    s.sessions_dir = sessions.to_path_buf();
    s
}

// The mirror is the main checkout, from the checkout itself and from any of its trees under `.worktrees/`; with no work tree, the
// tree the guard runs from.
#[test]
fn the_mirror_is_the_checkout_from_any_tree_of_it() {
    let checkout = crate::testkit::new_layout("guard-session-main", true);
    let b1 = checkout.join(".worktrees/b1/sub");
    std::fs::create_dir_all(&b1).unwrap();
    for cwd in [
        checkout.to_path_buf(),
        b1,
        checkout.join(".worktrees/coordinator"),
    ] {
        let mut s = Session::from_input(&json!({"cwd": cwd.to_string_lossy()}));
        s.main_seam = None;
        assert_eq!(s.main(), checkout.as_path(), "{}", cwd.display());
    }
    let mut none = Session::from_input(&json!({"cwd": "/"}));
    none.main_seam = None;
    assert_eq!(none.main(), std::path::Path::new("/karo"));
}

#[test]
fn the_sessions_dir_defaults_under_home() {
    let env = |k: &str| (k == "HOME").then(|| "/h".to_owned());
    let s = Session::with_env(&json!({}), env);
    assert_eq!(s.sessions_dir, Path::new("/h/.claude/sessions"));
    assert!(s.main_seam.is_none());
    // `${CLONE_SESSIONS_DIR:-${HOME:-/home/agent}/.claude/sessions}`: an empty seam or home is none
    let empty = |_: &str| Some(String::new());
    let s = Session::with_env(&json!({}), empty);
    assert_eq!(s.sessions_dir, Path::new("/home/agent/.claude/sessions"));
    assert!(s.main_seam.is_none());
}

#[test]
fn the_seams_come_from_the_environment() {
    let env = |k: &str| match k {
        "CLONE_SESSIONS_DIR" => Some("/s".to_owned()),
        "CLONE_MAIN" => Some("/m".to_owned()),
        _ => None,
    };
    let s = Session::with_env(&json!({}), env);
    assert_eq!(
        (s.sessions_dir.as_path(), s.main()),
        (Path::new("/s"), Path::new("/m"))
    );
}

#[test]
fn the_gms_messages_are_read_once() {
    let d = scratch("messages");
    let tp = d.join("t.jsonl");
    std::fs::write(&tp, "{\"type\": \"custom-title\", \"customTitle\": \"named\"}\n{\"type\": \"user\", \"message\": {\"content\": \"go\"}}\n").unwrap();
    let s = session(&d, &d.join("none"), &tp.to_string_lossy(), "sid-7");
    assert_eq!(s.gm_messages(), ["go".to_owned()]);
    assert_eq!(s.gm_messages().len(), 1);
    assert_eq!(s.reads.get(), 1);
    assert!(session(&d, &d, "/no/such", "x").gm_messages().is_empty());
}

#[test]
fn a_cwd_that_is_no_directory_has_no_top() {
    let d = scratch("no-top");
    std::fs::create_dir_all(d.join("repo/.git")).unwrap();
    std::fs::write(d.join("repo/file"), "").unwrap();
    for cwd in [
        String::new(),
        d.join("repo/missing").to_string_lossy().into_owned(),
        d.join("repo/file").to_string_lossy().into_owned(),
    ] {
        let mut s = Session::from_input(&json!({ "cwd": cwd }));
        s.main_seam = None;
        assert_ne!(s.main(), d.join("repo").as_path(), "{cwd}");
    }
}

// A worktree at `tree` of the repository whose common directory is `common` (`gitdir` and `commondir`, as git writes them).
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
}

// In the develop branch layout a tree is `<checkout>/.worktrees/<role>`, so the mirror is the common directory's parent, never the
// tree's top. A session's own tree is the coordinator's, whatever its claim says, and none
// where the registry names none.
#[test]
fn the_new_layout_s_mirror_is_the_checkout_and_its_clone_the_registry_s_coordinator() {
    let d = scratch("layout");
    let checkout = std::fs::canonicalize(&*d).unwrap().join("karo");
    let common = checkout.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let coord = checkout.join(".worktrees/coordinator");
    worktree(&common, &coord, "coordinator");
    let b1 = checkout.join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    std::fs::create_dir_all(b1.join("rust")).unwrap();
    let mut s = Session::from_input(&json!({"cwd": b1.join("rust").to_string_lossy()}));
    s.main_seam = None;
    // the checkout, not the tree's top
    assert_eq!(s.main(), checkout.as_path());
    // a `.git` naming no common directory that stands (gone, or of no form): the tree's own top, no checkout read from it
    for body in ["gitdir: /no/such/gitdir\n", "junk\n"] {
        let odd = checkout.join(".worktrees/odd");
        std::fs::create_dir_all(&odd).unwrap();
        std::fs::write(odd.join(".git"), body).unwrap();
        let mut o = Session::from_input(&json!({"cwd": odd.to_string_lossy()}));
        o.main_seam = None;
        assert_eq!(o.main(), odd.as_path(), "{body}");
    }

    // a claim naming a tree of the old layout routes nobody there
    std::fs::create_dir_all(checkout.join(".tooling/session-claims")).unwrap();
    std::fs::write(
        checkout.join(".tooling/session-claims/sid-l"),
        format!("{}/.clones/old-name\n", checkout.display()),
    )
    .unwrap();
    let before = session(&checkout, &d.join("none"), "", "sid-l");
    assert_eq!((before.clone_dir(), before.name()), (None, String::new()));
    let entry = karo_text::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[entry]).unwrap();
    let after = session(&checkout, &d.join("none"), "", "sid-l");
    assert_eq!(after.clone_dir(), Some(coord.as_path()));
    assert_eq!(after.name(), "coordinator");
    // a session with no name at all: still the coordinator's tree
    let unnamed = session(&checkout, &d.join("none"), "", "sid-unnamed");
    assert_eq!(unnamed.clone_dir(), Some(coord.as_path()));
    // no session id
    let none = session(&checkout, &d.join("none"), "", "");
    assert!(none.clone_dir().is_none() && none.name().is_empty());
}

// Catches a session standing in a scratch repository inside a tree that is given that repository for its mirror, and so no tree.
#[test]
fn a_scratch_repository_inside_a_tree_keeps_the_project_s_mirror_and_tree() {
    let d = crate::testkit::new_layout("session-scratch", true);
    let scratch = d.join(".worktrees/b1/scratch");
    std::fs::create_dir_all(scratch.join(".git")).unwrap();
    let s = Session::from_input(&serde_json::json!({"session_id": "s", "cwd": scratch}));
    assert_eq!(s.main(), d.as_path());
    let coordinator = d.join(".worktrees/coordinator");
    assert_eq!(s.clone_dir(), Some(coordinator.as_path()));
}
