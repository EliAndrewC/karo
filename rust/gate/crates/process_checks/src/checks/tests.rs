// The shared test helpers: a scratch repository, a file put in it, a commit and its origin/main.

use std::path::Path;
use std::process::{Command, Output};
use std::rc::Rc;

use karo_os::tempdir::TempDir;

// `git -C <dir> <args>`, answered from memory in a repository of [`held`] and by the real git in one of [`repo`].
pub(super) fn asked(dir: &Path, args: &[&str]) -> Output {
    karo_os::spawn::output(Command::new("git").arg("-C").arg(dir).args(args)).unwrap()
}

// [`asked`], its output where it exits 0, as a fixture's own command must.
pub(super) fn git(dir: &Path, args: &[&str]) -> String {
    let out = asked(dir, args);
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

pub(super) fn repo(tag: &str) -> TempDir {
    let dir = karo_gate_core::checks::scratch(tag);
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.email", "t@t"],
        &["config", "user.name", "t"],
    ] {
        git(&dir, args);
    }
    dir
}

// The day a check run in a repository of [`held`] is told it is.
const TODAY: &str = "2026-12-24";

// [`repo`], its commits, refs and index held in memory (`karo_held_git`) and its files on disk: every `git` this thread starts through
// `karo_os::spawn` from here on is answered from values, with no process. A directory this thread holds no repository for is the
// real git's. `date +%F` is answered [`TODAY`], so a run of the check starts no process for the day.
pub(super) fn held(tag: &str) -> TempDir {
    karo_os::spawn::answering(Some(Rc::new(|cmd: &Command, input: &str| {
        let day = cmd.get_program() == "date" && cmd.get_args().eq(["+%F"]);
        let who = cmd.get_program() == "git" && cmd.get_args().any(|a| a == "GIT_COMMITTER_IDENT");
        let said = if day {
            format!("{TODAY}\n")
        } else if who {
            "t <t@t> 0 +0000\n".to_owned()
        } else {
            return karo_held_git::output(cmd, input);
        };
        Some(Output {
            status: std::process::ExitStatus::default(),
            stdout: said.into_bytes(),
            stderr: Vec::new(),
        })
    })));
    let dir = karo_gate_core::checks::scratch(tag);
    let at = dir.path().to_string_lossy().into_owned();
    karo_held_git::run(&at, &["init", "-q", "-b", "main"]);
    // it keeps process decisions, as this project does: one that keeps none owes no citation
    std::fs::create_dir_all(dir.join(super::process_idents::DIR)).unwrap();
    dir
}

pub(super) fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub(super) fn commit(dir: &Path) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "c"]);
}

pub(super) fn based(dir: &Path) {
    git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
}

// Catches one of the four checks answered under another's name, or a name that is none of them taken from the checks asked after these.
#[test]
fn each_process_check_answers_by_its_name_and_no_other_does() {
    let dir = held("asked");
    let reply = dir.join("reply.md");
    std::fs::write(&reply, "- [x] An item.\n  evidence: e\n  origin: o\n  verdict: NEEDS-MEASUREMENT\n\n## What is wrong that no item covers?\n").unwrap();
    let (tree, reply) = (dir.display().to_string(), reply.display().to_string());
    for (name, word) in [
        ("process-coverage", &tree),
        ("process-idents", &tree),
        ("process-self-assessment", &reply),
    ] {
        let (tool, said) = super::asked(name, std::slice::from_ref(word)).unwrap();
        let want = format!("check-{name}");
        assert_eq!((tool, said.code), (&*want, 0));
    }
    let (tool, said) = super::asked("decision-quiz", &[]).unwrap();
    assert_eq!((tool, said.code), ("check-decision-quiz", 2));
    assert!(super::asked("file-scale", &[]).is_none());
}
