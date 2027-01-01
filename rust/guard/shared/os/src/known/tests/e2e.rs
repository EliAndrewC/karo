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
    let asks: [(&Path, &str); 20] = [
        (&below, "rev-parse HEAD"),
        (&below, "rev-parse --git-common-dir --show-toplevel"),
        (&common.join("refs"), "rev-parse HEAD"),
        (&main, "rev-parse HEAD"),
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
