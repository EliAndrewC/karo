use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{of_objects, question, told, Question, LONGEST, MOST};
use crate::tempdir::TempDir;

mod e2e;

const ONE: &str = "1111111111111111111111111111111111111111";
const TWO: &str = "2222222222222222222222222222222222222222";

// An answer asked for and kept in the same words each time.
fn kept(asked: &Question) -> Option<std::process::Output> {
    super::kept(asked, "")
}

fn keep(asked: Question, answer: &std::process::Output) {
    super::keep(asked, "", answer);
}

fn git(dir: &Path, words: &str) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(words.split(' '));
    cmd
}

// The exit code and the text [`told`] gives, none where git is asked.
fn read(dir: &Path, words: &str) -> Option<(i32, String)> {
    let said = told(&git(dir, words))?;
    let text = String::from_utf8(said.stdout).unwrap();
    Some((said.status.code().unwrap(), text))
}

fn write(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// A repository's files as git lays them, `main` checked out at ONE, and a linked tree at `linked`, detached at TWO.
fn laid(name: &str) -> (TempDir, PathBuf, PathBuf) {
    let t = TempDir::new(name);
    let top = t.path().canonicalize().unwrap();
    let (main, linked) = (top.join("main"), top.join("linked"));
    let common = main.join(".git");
    std::fs::create_dir_all(common.join("objects")).unwrap();
    write(&common.join("HEAD"), "ref: refs/heads/main\n");
    write(&common.join("refs/heads/main"), &format!("{ONE}\n"));
    let own = common.join("worktrees/linked");
    write(&own.join("HEAD"), &format!("{TWO}\n"));
    write(&own.join("commondir"), "../..\n");
    write(
        &linked.join(".git"),
        &format!("gitdir: {}\n", own.display()),
    );
    (t, main, linked)
}

// Would catch: an answer given where git reads more than the files say, or has words of its own for the asker.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn what_the_files_do_not_settle_is_left_to_git() {
    let (_t, main, linked) = laid("known-left");
    let common = main.join(".git");
    write(&common.join("refs/heads/spoiled"), "half");
    write(&common.join("refs/heads/loop"), "ref: refs/heads/loop\n");
    write(&common.join("refs/heads/unborn"), "ref: refs/heads/none\n");
    write(&common.join("refs/heads/twice"), ONE);
    write(&common.join("refs/tags/twice"), ONE);
    write(&common.join("refs/karo/kept"), ONE);
    write(&common.join("refs/heads/abc"), ONE);
    for words in [
        "rev-parse refs/heads/none",
        "rev-parse --verify refs/heads/none",
        "rev-parse none",
        "rev-parse refs/heads/spoiled",
        "rev-parse refs/heads/loop",
        "rev-parse refs/heads/unborn",
        "rev-parse refs/heads/main/below",
        "rev-parse twice",
        "rev-parse abc",
        "rev-parse refs/karo/kept^{commit}",
        "rev-parse HEAD^",
        "rev-parse HEAD:specs",
        "rev-parse HEAD@{1}",
        "rev-parse main..HEAD",
        "rev-parse refs/heads//main",
        "rev-parse --short HEAD",
        "rev-parse HEAD none",
        "rev-parse --verify HEAD main",
        "rev-parse",
        "rev-parse --git-common-dir",
        "-c a.b=c rev-parse HEAD",
        "log HEAD",
    ] {
        assert_eq!(read(&main, words), None, "{words}");
    }
    assert_eq!(read(&linked, "rev-parse --show-prefix"), None);
    assert_eq!(read(&linked, "rev-parse --path-format=absolute"), None);
    assert_eq!(read(&linked.join("none"), "rev-parse HEAD"), None);
    assert_eq!(told(Command::new("make").args(["rev-parse", "HEAD"])), None);
    assert_eq!(
        told(Command::new("git").arg(OsStr::from_bytes(b"\xff"))),
        None
    );
    // packed refs that cannot be read
    std::fs::create_dir(common.join("packed-refs")).unwrap();
    assert_eq!(read(&main, "rev-parse -q --verify refs/heads/none"), None);
    // another form of refs keeps a file where the branches' folder stands
    std::fs::remove_dir_all(common.join("refs/heads")).unwrap();
    write(&common.join("refs/heads"), "");
    assert_eq!(read(&linked, "rev-parse HEAD"), None);
    // a shared directory that cannot be read
    let named = common.join("worktrees/linked/commondir");
    std::fs::remove_file(&named).unwrap();
    std::fs::create_dir(&named).unwrap();
    assert_eq!(read(&linked, "rev-parse HEAD"), None);
}

// Would catch: a repository told by the environment answered as the directory's own.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn a_repository_the_environment_names_is_left_to_git() {
    let (_t, main, _) = laid("known-told");
    let mut cmd = git(&main, "rev-parse HEAD");
    assert!(told(&cmd).is_some());
    assert!(told(cmd.env_remove("GIT_DIR")).is_some());
    assert_eq!(told(cmd.env("GIT_DIR", "/elsewhere")), None);
    let mut cmd = git(&main, &format!("ls-tree {ONE}"));
    assert!(question(&cmd).is_some());
    assert_eq!(question(cmd.env("GIT_DIR", "/elsewhere")), None);
}

// Would catch: a ref's answer kept past its move, whether it is moved loose or packed.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn a_ref_is_read_afresh_at_every_ask() {
    let (_t, main, linked) = laid("known-moved");
    let common = main.join(".git");
    let at = |id: &str| Some((0, format!("{id}\n")));
    assert_eq!(read(&linked, "rev-parse refs/heads/main"), at(ONE));
    write(&common.join("refs/heads/main"), TWO);
    assert_eq!(read(&linked, "rev-parse refs/heads/main"), at(TWO));
    let packed = format!("# pack-refs with: peeled\n{ONE} refs/heads/main\n");
    write(&common.join("packed-refs"), &packed);
    std::fs::remove_file(common.join("refs/heads/main")).unwrap();
    assert_eq!(read(&main, "rev-parse HEAD"), at(ONE));
    assert_eq!(read(&linked, "rev-parse HEAD"), at(TWO));
}

// Would catch: an answer about a ref given once the ref has moved, and one of a ref and of the commit it stands at asked twice.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn a_question_of_a_ref_is_kept_as_of_its_commit() {
    let (_t, main, linked) = laid("known-pinned");
    let of = |dir: &Path, words: &str| question(&git(dir, words)).map(|(_, words)| words.join(" "));
    let at = |words: &str| Some(words.replace("ONE", ONE).replace("TWO", TWO));
    let tree = "ls-tree refs/heads/main specs/";
    assert_eq!(of(&main, tree), at("ls-tree ONE specs/"));
    assert_eq!(of(&main, "diff HEAD..refs/heads/main"), at("diff ONE..ONE"));
    assert_eq!(of(&main, "diff refs/heads/main..HEAD"), at("diff ONE..ONE"));
    assert_eq!(of(&linked, "show HEAD:a..b"), at("show TWO:a..b"));
    assert_eq!(
        of(&linked, "rev-parse HEAD^{tree}"),
        at("rev-parse TWO^{tree}")
    );
    assert_eq!(of(&main, "ls-tree refs/heads/none specs/"), None);
    assert_eq!(
        of(&main, "diff --name-only refs/heads/main...HEAD"),
        at("diff --name-only ONE...ONE")
    );
    assert_eq!(of(&main, "show main:./a"), at("show ONE:./a"));
    assert_eq!(
        read(&main, "rev-parse HEAD main"),
        Some((0, format!("{ONE}\n{ONE}\n")))
    );
    let batch = git(&main, "cat-file --batch");
    let named = |names: &str| of_objects(&batch, names).map(|(_, words)| words.join(" "));
    let want = at("cat-file --batch\nONE:a\nTWO\0");
    assert_eq!(named(&format!("refs/heads/main:a\n{TWO}\n")), want);
    assert_eq!(named("main:a\n"), at("cat-file --batch\nONE:a"));
    assert_eq!(named("none:a\n"), None);
    write(&main.join(".git/refs/heads/main"), TWO);
    assert_eq!(of(&main, tree), at("ls-tree TWO specs/"));
}

// Would catch: a question whose answer a ref, the index, the work tree or a later commit can change taken for one of commits alone.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn only_what_whole_ids_hold_is_a_question_to_keep() {
    let held = |words: &str| {
        let words = words.replace("ONE", ONE).replace("TWO", TWO);
        question(&git(Path::new("/r"), &words)).is_some()
    };
    for words in [
        "ls-tree -r ONE specs/",
        "ls-tree -d ONE^ specs",
        "merge-base --is-ancestor ONE TWO",
        "diff --name-only ONE..TWO",
        "diff --name-only ONE TWO -- specs/",
        "diff-tree -r ONE",
        "rev-list --first-parent --reverse ONE..TWO",
        "rev-list --count ^ONE TWO",
        "show ONE:a.md",
        "rev-parse ONE^{tree}",
        "rev-parse --verify ONE^{commit}",
        "rev-parse -q --verify ONE:specs",
        "rev-parse ONE:a TWO:a",
        "diff --name-only ONE...TWO",
        "log --no-walk --ignore-missing --format=%H%x09%at%x09%s ONE TWO",
        "log -1 --format=%s ONE",
        "log -n21 --format=%ct ONE..TWO -- specs/",
        "show -s --format=%an%x00%ae ONE",
        "cat-file -e ONE",
        "cat-file blob ONE:a.md",
    ] {
        assert!(held(words), "{words}");
    }
    for words in [
        "ls-tree HEAD specs/",
        "merge-base ONE main",
        "diff ONE",
        "diff --cached ONE TWO",
        "diff --name-only ONE..main",
        "diff-tree --stdin ONE",
        "rev-list ONE --all",
        "rev-list --count main",
        "show ONE",
        "show --stat ONE:a.md",
        "rev-parse ONE",
        "rev-parse ONE TWO",
        "cat-file --batch-check ONE",
        "log ONE",
        "log --format=%h ONE",
        "log --format=%ar ONE",
        "log --format=%s%d ONE",
        "log --format=oneline ONE",
        "log --format=%s",
        "log --format=%s main",
        "log --all --format=%s ONE",
        "log - --format=%s ONE",
        "show --format=%s ONE",
        "status",
    ] {
        assert!(!held(words), "{words}");
    }
    assert_eq!(question(&Command::new("git")), None);
}

// Would catch: a failure kept as an answer, a listing too long kept for good, and answers that pile up in a process that lives for days.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn an_answer_is_kept_where_git_gave_one_and_a_bounded_number_are() {
    let asked = |n: usize, sub: &str| {
        let id = format!("{n:040x}");
        question(&git(Path::new("/r"), &format!("{sub} {id} {id}"))).unwrap()
    };
    let (first, no) = (asked(0, "ls-tree"), asked(0, "merge-base"));
    let long = super::said(0, "x".repeat(LONGEST + 1));
    for refused in [super::said(1, String::new()), long] {
        keep(first.clone(), &refused);
        assert_eq!(kept(&first), None);
    }
    let many = format!("{ONE}\n").repeat(LONGEST / 41 + 1);
    let many = of_objects(&git(Path::new("/r"), "cat-file --batch"), &many).unwrap();
    keep(many.clone(), &super::said(0, String::new()));
    assert_eq!(kept(&many), None);
    keep(no.clone(), &super::said(1, String::new()));
    assert!(kept(&no).is_some());
    keep(first.clone(), &super::said(0, "a".into()));
    assert_eq!(kept(&first), Some(super::said(0, "a".into())));
    for n in 1..MOST {
        keep(asked(n, "ls-tree"), &super::said(0, "b".into()));
    }
    assert_eq!(kept(&first), None);
    assert!(kept(&asked(MOST - 1, "ls-tree")).is_some());
}

// Would catch: a kept answer not given, or one given in place of what a test's thread answers.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn output_gives_the_kept_answer_and_a_tests_own_before_it() {
    let words = format!("ls-tree {ONE}");
    let mut cmd = git(Path::new("/nowhere/at/all"), &words);
    keep(question(&cmd).unwrap(), &super::said(0, "kept".into()));
    let text = |cmd: &mut Command| crate::spawn::output(cmd).unwrap().stdout;
    assert_eq!(text(&mut cmd), b"kept");
    let own = |_: &Command, _: &str| Some(super::said(0, "own".into()));
    let before = crate::spawn::answering(Some(std::rc::Rc::new(own)));
    assert_eq!(text(&mut cmd), b"own");
    crate::spawn::answering(before);
}

// Would catch: what the index holds told again once it, or the commit it is held against, has moved; another index's answer given; and a
// question that reads the work tree taken for one of the index.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn a_question_of_the_index_is_kept_as_of_its_sum() {
    let (t, main, _) = laid("known-index");
    let of = |words: &str| question(&git(&main, words));
    let asked = [
        "write-tree",
        "ls-files -z --cached -- specs/",
        "diff --cached --name-only",
        "diff --cached --name-only HEAD -- specs/",
    ];
    assert!(asked.iter().all(|w| of(w).is_none()));
    let index = main.join(".git/index");
    write(&index, "too short");
    assert!(asked.iter().all(|w| of(w).is_none()));
    write(&index, &format!("DIRC{}", "a".repeat(20)));
    let first = asked.map(|w| of(w).unwrap());
    assert_eq!(asked.map(|w| of(w).unwrap()), first);
    write(&index, &format!("DIRC{}", "b".repeat(20)));
    assert!((0..4).all(|n| of(asked[n]).unwrap() != first[n]));
    let other = t.path().canonicalize().unwrap().join("other");
    write(&other, &format!("DIRC{}", "a".repeat(20)));
    let mut cmd = git(&main, "write-tree");
    assert_eq!(
        question(cmd.env("GIT_INDEX_FILE", &other)).unwrap(),
        first[0]
    );
    assert_eq!(question(cmd.env("GIT_INDEX_FILE", "other")), None);
    assert_ne!(
        question(cmd.env_remove("GIT_INDEX_FILE")).unwrap(),
        first[0]
    );
    write(&index, &format!("DIRC{}", "a".repeat(20)));
    write(&main.join(".git/refs/heads/main"), TWO);
    assert_eq!(of(asked[0]).unwrap(), first[0]);
    assert!((2..4).all(|n| of(asked[n]).unwrap() != first[n]));
    for words in [
        "write-tree --prefix=a/",
        "ls-files --others",
        "ls-files specs",
        "diff --cached",
        "diff --cached --stat",
        "diff --cached --name-only specs",
        "diff --name-only",
        "status",
    ] {
        assert_eq!(of(words), None, "{words}");
    }
    write(&index, &format!("DIRC{}", "\0".repeat(20)));
    assert_eq!(of("write-tree"), None);
}

// Would catch: a path missing told in another asker's words, and a missing commit told as missing once it has come.
// Asserts TESTS_DECIDE_ON_VALUES.cheaper_form_sought.
#[test]
fn a_path_a_commit_lacks_is_kept_for_the_same_words_alone() {
    let refusal = |err: &str| std::process::Output {
        stderr: err.into(),
        ..super::said(128, String::new())
    };
    let show = question(&git(Path::new("/r"), &format!("show {ONE}:a"))).unwrap();
    super::keep(show.clone(), "other", &refusal("fatal: bad object\n"));
    assert_eq!(super::kept(&show, "other"), None);
    let lacks = refusal("fatal: path 'a' does not exist in 'main'\n");
    super::keep(show.clone(), "show main:a", &lacks);
    assert_eq!(super::kept(&show, "show main:a"), Some(lacks));
    assert_eq!(super::kept(&show, "show HEAD:a"), None);
    // no words ask nothing that an id holds
    assert!(!super::holds(&[]));
    let (_t, main, _) = laid("known-lacks");
    let batch = |name: &str, n: &str| {
        let asked = of_objects(&git(&main, "cat-file --batch"), name).unwrap();
        super::keep(
            asked.clone(),
            name,
            &super::said(0, format!("{name} missing\n")),
        );
        (
            super::kept(&asked, name).is_some(),
            super::kept(&asked, n).is_some(),
        )
    };
    assert_eq!(batch("main:a", "HEAD:a"), (true, false));
    assert_eq!(batch(TWO, TWO), (false, false));
    // a commit named by its id: kept once its own file lies there, which was not so when git was asked before
    let (by_id, at) = (
        format!("{TWO}:a"),
        main.join(".git/objects").join(&TWO[..2]).join(&TWO[2..]),
    );
    assert_eq!(batch(&by_id, "main:a"), (false, false));
    let asked = || of_objects(&git(&main, "cat-file --batch"), &by_id).unwrap();
    let before = asked();
    write(&at, "");
    assert_ne!(asked(), before);
    assert_eq!(batch(&by_id, "main:a"), (true, false));
    let words = format!("log --no-walk --ignore-missing --format=%H {ONE} {TWO}");
    let log = question(&git(Path::new("/r"), &words)).unwrap();
    keep(
        log.clone(),
        &super::said(0, format!("{ONE} reverts {TWO}\n")),
    );
    assert_eq!(kept(&log), None);
    let both = super::said(0, format!("{ONE}\n{TWO}\n"));
    keep(log.clone(), &both);
    assert_eq!(kept(&log), Some(both));
}
