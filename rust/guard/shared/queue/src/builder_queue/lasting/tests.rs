use super::{print, Lasting, Stamped, RUNNER};
use karo_os::testkit::clone_at;

// Would catch: an answer made again at each ask, one kept past a change of what it is read from, or kept where the asker is no runner or git
// gave no print.
#[test]
fn an_answer_is_kept_while_its_print_reads_the_same() {
    let (kept, made) = (Lasting::new(), std::cell::Cell::new(0));
    let clone = clone_at("lasting");
    let ask = |held: bool, p: Option<&str>| {
        kept.get(
            (&clone, held),
            || p.map(str::to_owned),
            || {
                made.set(made.get() + 1);
                made.get()
            },
        )
    };
    assert_eq!((ask(true, Some("a")), ask(true, Some("a"))), (1, 1));
    assert_eq!((ask(true, Some("b")), ask(true, Some("b"))), (2, 2));
    assert_eq!((ask(false, Some("b")), ask(true, None)), (3, 4));
    let other = kept.get((&clone.join("other"), true), || Some("b".to_owned()), || 9);
    assert_eq!((other, ask(true, Some("b"))), (9, 2));
}

// Would catch: a kept answer that outlives the runner's bound, as one made on a git read that failed would.
#[test]
fn an_answer_lapses_whatever_its_print_says() {
    let kept = Lasting::default();
    let at = std::path::Path::new("/r");
    let ask = |v: u8| kept.get((at, true), || Some("a".to_owned()), || v);
    assert_eq!((ask(1), ask(2)), (1, 1));
    let long = std::time::Duration::from_secs(super::HELD_SECS);
    let mut held = kept.0.lock().unwrap();
    let m = held.get_mut(at).unwrap();
    m.0 = m.0.checked_sub(long).unwrap();
    drop(held);
    assert_eq!(ask(3), 3);
}

// Would catch: an answer made from another kept for a time of its own, past that other's, or asked for while the kept one stands.
#[test]
fn an_answer_given_from_another_lapses_with_it() {
    let (kept, at) = (Lasting::new(), std::path::Path::new("/r"));
    let now = std::time::Instant::now();
    let ask = |p: &str, given: Option<(u64, u8)>| {
        let from = |(secs, v)| {
            (
                now.checked_sub(std::time::Duration::from_secs(secs))
                    .unwrap(),
                v,
            )
        };
        kept.get_or(
            (at, true),
            || Some(p.to_owned()),
            || given.map(from),
            || 1_u8,
        )
    };
    assert_eq!((ask("a", Some((5, 2))), ask("a", Some((5, 3)))), (2, 2));
    assert_eq!(ask("b", Some((super::HELD_SECS, 4))), 4);
    assert_eq!(ask("b", None), 1);
}

// Would catch: a print that a new commit, a moved branch or a line added to a file leaves the same, or one given where git answers nothing.
#[test]
fn a_print_moves_with_the_commit_a_branch_and_a_file() {
    let clone = clone_at("lasting-print");
    let git = |args: &[&str]| super::git_ok(&clone, args).unwrap();
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = || git(&[&who[..], &["commit", "-q", "--allow-empty", "-m", "more"]].concat());
    // no commit yet, so no print
    assert_eq!(print(&clone, &[], &[]), None);
    commit();
    let file = clone.join("log");
    let all = || print(&clone, &[], std::slice::from_ref(&file)).unwrap();
    let first = all();
    assert_eq!(all(), first);
    std::fs::write(&file, "a\n").unwrap();
    let written = all();
    assert_ne!(written, first);
    git(&["update-ref", "refs/heads/more", "HEAD"]);
    let moved = all();
    assert_ne!(moved, written);
    let one = || print(&clone, &["refs/heads/other"], &[]).unwrap();
    let before = one();
    git(&["update-ref", "-d", "refs/heads/more"]);
    assert_eq!(one(), before);
    commit();
    assert_ne!(one(), before);
    assert_eq!(print(&clone.join("none"), &[], &[]), None);
}

// Would catch: an answer kept over what the asker's own memo read before the print was taken, or an asker whose memo is gone after it.
#[test]
fn an_answer_is_made_with_nothing_the_asker_s_memo_kept() {
    use crate::builder_queue::memo;
    let at = std::path::Path::new("/memo");
    let kept = Lasting::new();
    let read = |v: u8| memo::kept("lasting-test", at, || v);
    let _scope = memo::Scope::begin();
    assert_eq!(read(1), 1);
    assert_eq!(kept.get((at, true), || Some("a".to_owned()), || read(2)), 2);
    assert_eq!(read(3), 1);
}

// Would catch: an answer kept over a move of either branch, or by no print where one of them is no branch.
#[test]
fn the_tips_move_with_each_branch_and_are_none_without_one() {
    let clone = clone_at("lasting-tips");
    let git = |args: &[&str]| super::git_ok(&clone, args).unwrap();
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = || git(&[&who[..], &["commit", "-q", "--allow-empty", "-m", "more"]].concat());
    let put = |branch: &str| git(&["update-ref", branch, "HEAD"]);
    commit();
    put(*super::STAGING);
    assert_eq!(super::tips(&clone), None);
    put(*super::DEVELOP);
    let first = super::tips(&clone).unwrap();
    commit();
    put(*super::STAGING);
    let second = super::tips(&clone).unwrap();
    put(*super::DEVELOP);
    let third = super::tips(&clone).unwrap();
    assert!(first != second && second != third);
}

// Would catch: an answer read from a revision's own objects made again though none moved, or kept past their move, or kept by a command, or
// made under a git that gave no stamp and kept.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn an_answer_is_kept_by_its_stamp_in_the_runner_alone() {
    let (kept, made) = (Stamped::new(), std::cell::Cell::new(0));
    let clone = clone_at("stamped");
    let ask = |stamp: Option<&str>| {
        let read = || {
            made.set(made.get() + 1);
            made.get()
        };
        *kept.get(&clone, || stamp.map(str::to_owned), read)
    };
    assert_eq!((ask(Some("a")), ask(Some("a"))), (1, 2));
    RUNNER.set(true);
    assert_eq!((ask(Some("a")), ask(Some("a"))), (3, 3));
    assert_eq!((ask(Some("b")), ask(Some("b"))), (4, 4));
    assert_eq!((ask(None), ask(Some("b"))), (5, 4));
    // one made while git failed to read a revision
    let failed = || karo_records::features::tasks::all_text_at(&clone.join("none"), "HEAD", "1");
    let of = Stamped::new();
    let read = |text: &str| {
        let stamp = || Some("c".to_owned());
        let of = of.get(&clone, stamp, || format!("{text}{}", failed()));
        of.to_string()
    };
    assert_eq!((read("x"), read("y")), ("x".to_owned(), "y".to_owned()));
    RUNNER.set(false);
}

// Catches an answer made again while what it was read from stands.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_answer_is_given_again_while_its_print_stands() {
    let kept: Lasting<u32> = Lasting::new();
    let at = std::path::Path::new("/reached/lasting");
    let print = || Some("p".to_owned());
    let first = kept.get((at, true), print, giving(1));
    let second = kept.get((at, true), print, giving(2));
    assert_eq!((first, second), (1, 1));
}

fn giving(v: u32) -> impl FnOnce() -> u32 {
    move || v
}
