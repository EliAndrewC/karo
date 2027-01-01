// The files' answers held to the real git's. Nothing stands in for it: what is asked is that the two agree, on files that git wrote.

use std::path::Path;
use std::process::Output;

use super::{git, told};
use crate::tempdir::TempDir;

// Would catch: any answer of the files that differs from the one git gives of the same repository: a ref loose, packed, packed and then
// moved, a tree's own, missing, or named in short; and a linked tree's places.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn what_the_files_answer_is_what_git_answers() {
    let t = TempDir::new("known-real");
    let main = t.path().canonicalize().unwrap().join("main");
    std::fs::create_dir(&main).unwrap();
    // started past this module, so that git itself answers
    let real = |dir: &Path, words: &str| -> Output { git(dir, words).output().unwrap() };
    let done = |dir: &Path, words: &str| {
        let said = real(dir, words);
        assert!(said.status.success(), "{words}: {said:?}");
    };
    let commit = "-c user.name=t -c user.email=t@t commit -q --allow-empty -m m";
    done(&main, "init -q -b main --template=");
    done(&main, commit);
    done(&main, "branch packed/moved");
    done(&main, "update-ref refs/remotes/origin/main HEAD");
    done(&main, "pack-refs --all");
    done(&main, commit);
    done(&main, "update-ref refs/heads/packed/moved HEAD");
    done(&main, "worktree add -q --detach ../linked HEAD^");
    let linked = main.with_file_name("linked");
    done(&linked, "update-ref refs/worktree/kept HEAD");
    let common = main.join(".git");
    let below = linked.join("a/b");
    std::fs::create_dir_all(&below).unwrap();
    let asks: [(&Path, &str); 21] = [
        (&below, "rev-parse HEAD"),
        (&below, "rev-parse --git-common-dir --show-toplevel"),
        (&common.join("refs"), "rev-parse HEAD"),
        (&main, "rev-parse HEAD"),
        (&linked, "rev-parse HEAD main refs/remotes/origin/main"),
        (&main, "rev-parse --verify main"),
        (&main, "rev-parse -q --verify origin/main^{commit}"),
        (&main, "rev-parse -q --verify refs/worktree/kept"),
        (&common, "rev-parse HEAD^{commit}"),
        (&linked, "rev-parse HEAD"),
        (&linked, "rev-parse refs/heads/main"),
        (&linked, "rev-parse refs/heads/packed/moved^{commit}"),
        (&linked, "rev-parse refs/remotes/origin/main"),
        (&linked, "rev-parse --verify refs/worktree/kept"),
        (&linked, "rev-parse --verify --quiet refs/heads/none"),
        (&linked, "rev-parse -q --verify refs/heads/packed^{commit}"),
        (&linked, "rev-parse --git-common-dir"),
        (&linked, "rev-parse --show-toplevel"),
        (&linked, "rev-parse --absolute-git-dir"),
        (&linked, "rev-parse --path-format=absolute --git-dir"),
        (
            &linked,
            "rev-parse --path-format=absolute --git-common-dir --show-toplevel",
        ),
    ];
    for (dir, words) in asks {
        let said = told(&git(dir, words));
        assert_eq!(said, Some(real(dir, words)), "{} {words}", dir.display());
    }
}

// Would catch: a question whose answer is kept and whose next answer git would give otherwise, as the index, a ref and the work tree move.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn what_is_kept_is_what_git_answers_as_the_repository_moves() {
    let t = TempDir::new("known-moves");
    let top = t.path().canonicalize().unwrap();
    let done = |words: &str| {
        let said = git(&top, words).output().unwrap();
        assert!(said.status.success(), "{words}: {said:?}");
    };
    let commit = "-c user.name=t -c user.email=t@t commit -q --allow-empty -m m";
    done("init -q -b main --template=");
    done(commit);
    let asks = [
        "write-tree",
        "ls-files -z --cached --",
        "diff --cached --name-status --no-renames",
        "diff --cached -z --name-only HEAD -- a",
        "show main:b",
        "show HEAD:a",
        "log -1 --format=%H%x09%at%x09%s HEAD",
        "cat-file -e HEAD",
    ];
    // the steps that find an answer kept: the second ask of each state
    let same = || {
        for words in asks {
            for _ in 0..3 {
                let said = crate::spawn::output(&mut git(&top, words)).unwrap();
                assert_eq!(said, git(&top, words).output().unwrap(), "{words}");
            }
            let asked = super::question(&git(&top, words)).unwrap();
            let wording = format!("-C {} {words}", top.display());
            let kept = super::super::kept(&asked, &wording).is_some();
            // while `a` lies on disk alone, git's refusal speaks of the disk
            assert!(kept || words == "show HEAD:a", "{words}");
        }
    };
    std::fs::write(top.join("a"), "one").unwrap();
    done("add a");
    same();
    std::fs::write(top.join("a"), "two").unwrap();
    same();
    done("add a");
    same();
    done(commit);
    same();
    done("rm -q -f a");
    same();
}

// Would catch: a path called missing for good because what was to hold it had not come yet.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn a_path_asked_for_before_its_tree_came_is_found_after() {
    let t = TempDir::new("known-came");
    let top = t.path().canonicalize().unwrap();
    let (here, other) = (top.join("here"), top.join("other"));
    let tree = |dir: &Path| {
        let said = git(dir, "write-tree").output().unwrap();
        String::from_utf8(said.stdout).unwrap().trim().to_owned()
    };
    let laid = |dir: &Path| {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("a"), "one").unwrap();
        for words in ["init -q --template=", "add a"] {
            assert!(git(dir, words).status().unwrap().success(), "{words}");
        }
    };
    laid(&here);
    laid(&other);
    let id = tree(&other);
    let ask = |path: &str| {
        let said = crate::objects::batch(&here, format!("{id}:{path}\n")).unwrap();
        String::from_utf8(said).unwrap()
    };
    assert_eq!(ask("a"), format!("{id}:a missing\n"));
    assert_eq!(tree(&here), id);
    assert!(ask("a").ends_with(" blob 3\none\n"));
    crate::spawn::SPAWNED.set(0);
    assert_eq!(
        [ask("b"), ask("b")],
        [(); 2].map(|()| format!("{id}:b missing\n"))
    );
    assert_eq!(crate::spawn::SPAWNED.get(), 1);
}
