// The kept git over a real repository: no description of one stands in for a process that is asked again and again.

use super::{batch, id, listed, OPEN};
use crate::ref_tips::Reading;
use crate::tempdir::TempDir;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// A real repository, and the object id of each of `texts` in it.
fn world(tag: &str, texts: &[&str]) -> (TempDir, PathBuf, Vec<String>) {
    let d = TempDir::new(&format!("objects-{tag}"));
    let (clone, _) = crate::testkit::linked_worktree(d.path());
    let ids = texts.iter().map(|t| put(&clone, t)).collect();
    (d, clone, ids)
}

fn put(clone: &Path, text: &str) -> String {
    let mut git = Command::new("git");
    git.arg("-C")
        .arg(clone)
        .args(["hash-object", "-w", "--stdin"]);
    let mut git = git
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    git.stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let said = git.wait_with_output().unwrap().stdout;
    String::from_utf8(said).unwrap().trim().to_owned()
}

fn said(id: &str, text: &str) -> String {
    format!("{id} blob {}\n{text}\n", text.len())
}

fn ask(clone: &Path, names: &str) -> Option<String> {
    batch(clone, names.to_owned()).map(|b| String::from_utf8(b).unwrap())
}

// Would catch a body cut short taken for whole, and a git that said nothing taken for an answer.
#[test]
fn a_reply_cut_short_is_an_error() {
    let read = |text: &str| {
        let mut out = Vec::new();
        let mut from = text.as_bytes();
        super::reply(&mut from, &mut out)
            .map(|()| out)
            .map_err(|e| e.kind())
    };
    let eof = Err(std::io::ErrorKind::UnexpectedEof);
    assert_eq!(read("a blob 2\nhi\n"), Ok(b"a blob 2\nhi\n".to_vec()));
    assert_eq!(read("no missing\n"), Ok(b"no missing\n".to_vec()));
    assert_eq!(read("a blob 10\nhi"), eof);
    assert_eq!(read(""), eof);
}

// Would catch a reading that starts a git past the answer its caller gave, and a refusal taken for its output.
#[test]
fn a_reading_takes_the_answer_it_was_given() {
    let reading = Reading::begin();
    for (code, want) in [(0, Some("said".to_owned())), (256, None)] {
        let before =
            crate::spawn::answering(Some(std::rc::Rc::new(move |_: &Command, _: &str| {
                Some(std::process::Output {
                    status: std::os::unix::process::ExitStatusExt::from_raw(code),
                    stdout: b"said".to_vec(),
                    stderr: Vec::new(),
                })
            })));
        assert_eq!(ask(Path::new("/nowhere"), "a\n"), want);
        crate::spawn::answering(before);
    }
    drop(reading);
}

// The process ids of the gits kept.
fn kept() -> Vec<u32> {
    OPEN.with_borrow(|o| o.values().map(|s| s.child.id()).collect())
}

// Would catch: an object's text asked of git again, one that was missing still told as missing once it is there,
// and one read put twice to what answers in a git's place, so that a test counts two reads where one git ran (r811).
#[test]
fn what_an_id_holds_is_asked_once_and_a_missing_one_again() {
    let (_d, clone, ids) = world("once", &["a"]);
    let asks = || crate::spawn::SPAWNED.get();
    let (name, want) = (format!("{}\n", ids[0]), Some(said(&ids[0], "a")));
    let puts = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = std::rc::Rc::clone(&puts);
    let answers = std::rc::Rc::new(move |_: &Command, _: &str| {
        count.set(count.get() + 1);
        None
    });
    let given = crate::spawn::answering(Some(answers));
    assert_eq!((ask(&clone, &name), puts.get()), (want.clone(), 1));
    crate::spawn::answering(given);
    let before = asks();
    assert_eq!((ask(&clone, &name), asks()), (want, before));
    // the id git gives a blob that holds `b`
    let later = "63d8dbd40c23542e740659a7168a0ce3138ea748";
    let missing = Some(format!("{later} missing\n"));
    assert_eq!(ask(&clone, &format!("{later}\n")), missing);
    assert_eq!(put(&clone, "b"), later);
    assert_eq!(ask(&clone, &format!("{later}\n")), Some(said(later, "b")));
}

// Would catch: a git started for each read of a reading, one left running after it, and an object written meanwhile read as missing.
#[test]
fn one_git_answers_a_reading_and_ends_with_it() {
    let (_d, clone, ids) = world("one", &["a\n", ""]);
    let both = ids.iter().fold(String::new(), |s, i| s + i + "\n");
    let want = said(&ids[0], "a\n") + &said(&ids[1], "");
    assert_eq!(ask(&clone, &both), Some(want.clone()));
    assert!(kept().is_empty(), "no reading, no git kept");
    let outer = Reading::begin();
    assert_eq!(ask(&clone, &both), Some(want));
    let first = kept();
    assert_eq!(first.len(), 1);
    {
        let _inner = Reading::begin();
        let later = put(&clone, "later");
        let names = format!("no-such-name\n{later}\n");
        let want = format!("no-such-name missing\n{}", said(&later, "later"));
        assert_eq!(ask(&clone, &names), Some(want));
    }
    assert_eq!(kept(), first, "the inner reading's end keeps the outer's");
    drop(outer);
    assert!(kept().is_empty());
    assert!(!Path::new(&format!("/proc/{}", first[0])).exists());
}

// Would catch: git and its reader each waiting on the other, where the names or the bodies pass what a pipe holds.
#[test]
fn many_names_and_long_bodies_are_read_whole() {
    let long = "x".repeat(300_000);
    let (_d, clone, ids) = world("many", &[&long, "b"]);
    let _reading = Reading::begin();
    let wide = "w".repeat(9_000);
    let mut names = format!("{}\n", ids[0]).repeat(3) + &format!("{}\n", ids[1]).repeat(2_000);
    names += &format!("{wide}\n{}\n", ids[1]);
    let want = said(&ids[0], &long).repeat(3) + &said(&ids[1], "b").repeat(2_000);
    let want = want + &format!("{wide} missing\n") + &said(&ids[1], "b");
    assert!(ask(&clone, &names) == Some(want));
}

// Would catch: a kept git that died giving no text, or half of one, to the read that finds it dead.
#[test]
fn a_kept_git_that_died_is_asked_anew() {
    let (_d, clone, ids) = world("died", &["a"]);
    let _reading = Reading::begin();
    let names = format!("{}\n", ids[0]);
    let want = Some(said(&ids[0], "a"));
    assert_eq!(ask(&clone, &names), want);
    let old = kept();
    OPEN.with_borrow_mut(|o| {
        let git = &mut o.get_mut(&clone).unwrap().child;
        git.kill().unwrap();
        git.wait().unwrap();
    });
    assert_eq!(ask(&clone, &names), want);
    assert!(kept().is_empty(), "the dead one is let go");
    assert_eq!(ask(&clone, &names), want);
    assert_ne!(kept(), old);
}

// Would catch: a directory that is no repository read as one whose files are all missing.
#[test]
fn a_git_that_cannot_answer_is_told_from_a_missing_object() {
    let d = TempDir::new("objects-none");
    let _reading = Reading::begin();
    assert_eq!(ask(&d.path().join("nowhere"), "a\n"), None);
}

// Would catch: a folder's entries read wrongly out of its object, one folder's taken for the next one's, and a place that is no folder, is not
// there, or is said to hold nothing, read as an empty one.
#[test]
fn folders_are_read_out_of_their_own_objects() {
    let entry = |mode: &str, name: &str, id: u8| {
        [format!("{mode} {name}\0").as_bytes(), &[id; 20]].concat()
    };
    let object = |kind: &str, body: &[u8]| {
        let head = format!("{} {kind} {}\n", "9".repeat(40), body.len());
        [head.as_bytes(), body, b"\n"].concat()
    };
    // an id's bytes may be a zero or a line's end
    let a = [entry("40000", "b c", 0), entry("100644", "one.md", 10)].concat();
    let answer = move |_: &Command, asks: &str| {
        let one = |name: &str| match name {
            "x:a" => object("tree", &a),
            "x:d" => object("tree", &entry("120000", "link", 255)),
            "x:file" => object("blob", b"plain text"),
            "x:empty" => object("tree", b""),
            _ => format!("{name} missing\n").into_bytes(),
        };
        Some(std::process::Output {
            status: std::process::ExitStatus::default(),
            stdout: asks.lines().flat_map(one).collect(),
            stderr: Vec::new(),
        })
    };
    let before = crate::spawn::answering(Some(std::rc::Rc::new(answer)));
    let at = Path::new("/no-such-repository/folders");
    let of = |homes: &[&str]| {
        listed(
            at,
            "x",
            &homes.iter().map(|h| format!("{h}/")).collect::<Vec<_>>(),
        )
    };
    let told = [
        of(&["a", "d"]),
        of(&["a", "gone"]),
        of(&["file"]),
        of(&["empty"]),
    ];
    let ids = ["a", "gone", "empty"].map(|n| id(at, &format!("x:{n}")));
    crate::spawn::answering(before);
    let rows = [
        format!("040000 tree {}\ta/b c\n", "00".repeat(20)),
        format!("100644 blob {}\ta/one.md\n", "0a".repeat(20)),
        format!("120000 blob {}\td/link\n", "ff".repeat(20)),
    ];
    assert_eq!(told, [Some(rows.concat()), None, None, None]);
    assert_eq!(ids, [Some("9".repeat(40)), None, None]);
}
