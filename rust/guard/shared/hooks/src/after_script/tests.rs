// A command known for one that writes unread, and a call looked at before and after it, over a repository held in memory.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{brought, said, trees, unread, Look, STARTS, UNNAMED};
use crate::protocol::{Answer, Event};
use karo_os::testkit::git;

// Catches a way of starting a script that leaves no mark, and a mark left for commands that start none.
#[test]
fn a_command_that_starts_a_script_is_known() {
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    for cmd in [
        "python3 e.py",
        "cd /x && /usr/bin/python3.12 - <<'E'\nx\nE",
        "timeout 170 bash x.sh",
        "bash -c 'x'",
        "perl /tmp/x",
        "node x.js",
        "source x.env",
        ". ./x",
        ". env",
        "x.sh",
        "x.py; ls",
        "./x",
        "/tmp/x a",
        "tools/x.sh",
        "\"/a b/x\"; ruby x",
        "X=/a/b.sh ./x",
    ] {
        assert!(STARTS.is_match(cmd), "{cmd}");
    }
    for cmd in [
        "make rust-test",
        "git status",
        "cat a.py",
        "ls ./x",
        "grep python3 x",
        "echo x > /tmp/y.sh",
        "PYTHON=/usr/bin/python3 ls",
        "X=/a/b.sh ls a",
    ] {
        assert!(!STARTS.is_match(cmd), "{cmd}");
    }
}

// Catches a form of a write that names no file and leaves no mark, and a mark left for a command that names all it writes or writes none.
#[test]
fn a_command_that_writes_files_it_does_not_name_is_known() {
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    for cmd in [
        "F=$(git grep -l a -- rust)\nsed -i 's#a#b#g' $F",
        "git grep -l a | xargs sed -i 's/a/b/'",
        "sed 's|a;b|c|' -Ei.bak x",
        "sed --in-place s/a/b/ x",
        "find . -name x -exec sed -i s/a/b/ {} +",
        "git grep -lz a | xargs -0 sh -c 'sed -i s/a/b/ \"$@\"' _",
        "grep -rl a . | while read -r f; do mv t \"$f\"; done",
        "rm `git grep -l a`",
        "git ls-files x | xargs -I{} cp y {}",
        "find x -type f -delete",
        "for f in $(git grep -l a); do echo b >> \"$f\"; done",
    ] {
        assert!(UNNAMED.is_match(cmd), "{cmd}");
    }
    for cmd in [
        "sed -n 1,5p x | grep -i a",
        "git grep -l a | xargs grep b",
        "rm x; echo $y",
        "cp a b",
        "echo $x > y",
        "make rust-test 2>&1",
    ] {
        assert!(!UNNAMED.is_match(cmd), "{cmd}");
    }
}

// Catches an archive unpacked or a patch applied, whose files the command does not name, left unmarked; and a mark left for one that is only
// read or packed.
#[test]
fn a_command_that_unpacks_or_patches_is_known() {
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    for cmd in [
        "git show x | git apply",
        "git -C d am p",
        "(git apply p)",
        "cd d && patch -p1 < p",
        "tar -xf x.tar -C scripts/make",
        "tar xzf x.tgz",
        "tar --extract -f x.tar",
        "git archive develop | sudo tar -x",
        "for a in x; do tar -C d -xf a.tar; done",
        "unzip -d scripts/make x.zip",
        "cpio -idm < x",
        "7z x a.7z",
    ] {
        assert!(unread(cmd), "{cmd}");
    }
    for cmd in [
        "git stash apply",
        "git commit -m 'git apply'",
        "make apply",
        "tar -tf x.tar",
        "tar -cf x.tar d",
        "git archive -o x.tar develop",
        "cpio -o",
        "7z a x.7z d",
        "tar",
    ] {
        assert!(!unread(cmd), "{cmd}");
    }
}

fn event(id: &str) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_use_id": id}),
    }
}

// A repository that holds `a` and `b`.
fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    let d = karo_os::tempdir::TempDir::new(&format!("after-script-{tag}"));
    let at = d.canonicalize().unwrap();
    for f in ["a", "b"] {
        std::fs::write(at.join(f), "old\n").unwrap();
    }
    let s = at.to_string_lossy().into_owned();
    git::run(&s, &["init", "-q"]);
    git::run(&s, &["add", "-A"]);
    git::run(&s, &["commit", "-q", "-m", "base"]);
    d.hold(at)
}

// `file` written ten seconds from now, so that no clock's grain decides a test.
fn write(d: &Path, file: &str, body: &str) {
    std::fs::write(d.join(file), body).unwrap();
    let f = std::fs::File::options()
        .write(true)
        .open(d.join(file))
        .unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
}

// Apply the mark an answer keeps.
fn apply(answers: Vec<Answer>) {
    for a in answers {
        #[rustfmt::skip]
        let Answer::OnPass(w) = a else { panic!() };
        (w.apply)(&w.with);
    }
}

// The names of the files `look` finds changed by `run` in `d`.
fn found(look: &Look, d: &Path, run: impl FnOnce()) -> Vec<String> {
    let id = format!("toolu_{}", d.file_name().unwrap().to_string_lossy());
    let e = event(&id);
    apply(look.before(&e, &[d.to_owned()]));
    run();
    let got = look.after(&e);
    // the mark went with the first look
    assert!(look.after(&e).is_empty());
    assert_eq!(got[0].tree, d.to_string_lossy());
    let base = format!("{}/", got[0].tree);
    let files = got[0].files.iter();
    files
        .map(|f| f.strip_prefix(&base).unwrap().to_owned())
        .collect()
}

const WHOLE: Look = Look {
    name: "whole",
    places: &[],
    token: None,
    by_time: |_| None,
};

// Catches a file changed, made or deleted by a command and missed, one gone before it laid to it, and a look past its places.
#[test]
fn what_a_command_changed_is_found_in_the_looks_places() {
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let d = world("places");
    let all = found(&WHOLE, &d, || {
        write(&d, "a", "new\n");
        write(&d, "new", "new\n");
        std::fs::remove_file(d.join("b")).unwrap();
    });
    assert_eq!(all, ["a", "b", "new"]);
    // `b` was gone before this command; the other two still stand ahead of its mark
    assert_eq!(found(&WHOLE, &d, || {}), ["a", "new"]);
    let one = Look {
        name: "one",
        places: &["a"],
        token: None,
        by_time: |_| None,
    };
    assert_eq!(found(&one, &d, || ()), ["a"]);
}

// Catches a commit the command made passed where the look reads commits, or told where it does not.
#[test]
fn a_commit_is_looked_at_only_with_a_token() {
    // Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
    let d = world("commits");
    let s = d.to_string_lossy().into_owned();
    let commit = |message: &str| {
        write(&d, "a", message);
        git::run(&s, &["add", "-A"]);
        git::run(&s, &["commit", "-q", "-m", message]);
    };
    let with = Look {
        name: "with",
        places: &["a"],
        token: Some("X_OK"),
        by_time: |_| None,
    };
    assert_eq!(found(&with, &d, || commit("one")), ["a"]);
    assert!(found(&WHOLE, &d, || commit("two")).is_empty());
    assert!(found(&with, &d, || commit("three\n\nX_OK: a true reason")).is_empty());
}

// Catches two guards' looks at one call taking each other's mark, and a call with no id marked.
#[test]
fn each_look_has_a_mark_of_its_own_and_a_call_with_no_id_none() {
    let d = world("marks");
    let id = format!("toolu_{}", d.file_name().unwrap().to_string_lossy());
    let e = event(&id);
    for name in ["one", "two"] {
        apply(Look { name, ..WHOLE }.before(&e, &[d.to_path_buf()]));
    }
    for name in ["one", "two"] {
        assert_eq!(Look { name, ..WHOLE }.after(&e).len(), 1, "{name}");
    }
    assert!(WHOLE.before(&event(""), &[d.to_path_buf()]).is_empty());
    assert!(WHOLE.after(&event("")).is_empty());
}

// Catches a tree that only a script's text names, missed.
#[test]
fn a_script_is_read_for_the_trees_it_names() {
    let d = world("names");
    let here = karo_os::tempdir::TempDir::new("after-script-here");
    std::fs::write(here.join("x.py"), format!("R='{}/q'\n", d.display())).unwrap();
    assert!(said("python3 x.py", &here).contains("R='"));
    assert!(trees("python3 x.py", &here).contains(&d));
    assert!(!trees("python3 y.py", &here).contains(&d));
}

// Catches a look after a command that has git open every directory of the tree, 3,801 of them (S3051), in place of asking the one reader
// that goes by git's untracked cache; and a new file missed by it: one in a new directory, one under an old new directory, one staged.
// Asserts STOP_HOOKS_TIME_BUDGET.other_hook_asked_why.
#[test]
fn new_files_are_read_by_the_untracked_cache_wherever_they_stand() {
    let d = world("untracked");
    std::fs::create_dir_all(d.join("was")).unwrap();
    std::fs::write(d.join("was/old"), "old\n").unwrap();
    let _ = karo_base::untracked::scans();
    let mut all = found(&WHOLE, &d, || {
        std::fs::create_dir_all(d.join("n/m")).unwrap();
        write(&d, "n/m/x y", "new\n");
        write(&d, "was/new", "new\n");
        write(&d, "staged", "new\n");
        git::run(&d.to_string_lossy(), &["add", "staged"]);
    });
    // written in the mark's own tick, on a disk whose clock is coarse, it may be told of or not
    all.retain(|f| f != "was/old");
    assert_eq!(all, ["n/m/x y", "staged", "was/new"]);
    assert_eq!(karo_base::untracked::scans(), 1);
}

// Catches a tree told twice where a command moves into a folder of the one it starts in.
// Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
#[test]
fn a_tree_a_command_moves_within_is_looked_at_once() {
    let d = world("moves");
    assert_eq!(trees("cd sub && ls", &d), [d.to_path_buf()]);
}

// Catches a file that a branch holds as it stands laid to the command that ran beside the one that carried it.
// Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
#[test]
fn a_file_that_a_branch_holds_so_was_brought() {
    let d = world("brought");
    let s = d.to_string_lossy().into_owned();
    git::run(&s, &["branch", "held"]);
    git::run(&s, &["checkout", "-q", "-b", "own"]);
    write(&d, "b", "mine\n");
    std::fs::remove_file(d.join("a")).unwrap();
    let [a, b] = ["a", "b"].map(|f| d.join(f).display().to_string());
    assert!(brought(&d, &[&a, &b], &["held"]).is_empty());
    write(&d, "a", "old\n");
    assert_eq!(brought(&d, &[&a, &b], &["held", "refs/heads/own"]), [&a]);
}

// Catches a look that finds its files by their time asking git for them, or telling one written before the command.
// Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
#[test]
fn a_look_by_time_tells_the_files_written_since_its_mark() {
    let d = world("by-time");
    let by_time = Look {
        name: "by-time",
        places: &[],
        token: None,
        by_time: |tree| Some(vec![tree.join("a"), tree.join("none")]),
    };
    assert_eq!(found(&by_time, &d, || write(&d, "a", "new\n")), ["a"]);
}
