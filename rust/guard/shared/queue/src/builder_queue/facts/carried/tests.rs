// What a branch holds, carried over its moves. Each test has a repository of its own, what is told being the process's: a real one, as the one in memory
// does not know `--left-right`.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use super::held;
use crate::builder_queue::facts::{git_ok, held_by_each};

const BRANCH: &str = "refs/heads/staging";

fn git(clone: &Path, args: &[&str]) -> String {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let said = git_ok(clone, &[&who[..], args].concat()).unwrap();
    said.trim().to_owned()
}

fn set(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|t| (*t).to_owned()).collect()
}

// The id of one more commit in `clone`.
fn next(clone: &Path) -> String {
    git(clone, &["commit", "-q", "--allow-empty", "-m", "one more"]);
    git(clone, &["rev-parse", "HEAD"])
}

fn stand(clone: &Path, at: &str) {
    git(clone, &["update-ref", BRANCH, at]);
}

// Would catch: a commit the branch gained read as lacking still, by its whole name or a short one, one it held lost over the move, one that
// it lacks read as held, a branch set back that keeps what it lost, and a move that asks git of every commit again.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_moved_branch_holds_what_it_held_and_what_it_gained() {
    let clone = karo_os::testkit::clone_at("queue-carried");
    let one = next(&clone);
    let (two, three) = (next(&clone), next(&clone));
    stand(&clone, &one);
    let asks: RefCell<Vec<String>> = RefCell::default();
    let told = |commits: &[&str]| {
        let answer = |args: &[&str]| {
            asks.borrow_mut().push(args.join(" "));
            git_ok(&clone, args)
        };
        held(&clone, &answer, &[(BRANCH, commits.to_vec())]).remove(0)
    };
    let all = [one.as_str(), &two, &two[..10], &three, "no-such", ""];
    assert_eq!(told(&all), set(&[&one]));
    asks.take();
    assert_eq!(told(&all), set(&[&one]));
    assert_eq!(asks.take(), Vec::<String>::new(), "nothing moved");
    stand(&clone, &two);
    assert_eq!(told(&all), set(&[&one, &two, &two[..10]]));
    let moved = format!("rev-list --left-right {one}...{two}");
    assert_eq!(asks.take(), [moved], "the move alone is asked");
    // what is asked first after a move is read beside what was carried
    assert_eq!(told(&[&one, &one[..10]]), set(&[&one, &one[..10]]));
    stand(&clone, &one);
    assert_eq!(told(&all), set(&[&one]), "set back");
}

// Would catch: an answer over a git that failed kept as the branch's own, at the first ask or over a move.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_git_that_failed_is_asked_again() {
    let clone = karo_os::testkit::clone_at("queue-carried-failed");
    let one = next(&clone);
    let two = next(&clone);
    stand(&clone, &one);
    let told = |fails: bool| {
        let answer = |args: &[&str]| (!fails).then(|| git_ok(&clone, args)).flatten();
        held(&clone, &answer, &[(BRANCH, vec![&one, &two])]).remove(0)
    };
    assert_eq!(told(true), set(&[]));
    assert_eq!(told(false), set(&[&one]));
    stand(&clone, &two);
    assert_eq!(told(true), set(&[]));
    assert_eq!(told(false), set(&[&one, &two]));
}

// Would catch: the runner's own answers other than a command's, and a branch there is none of kept as one that holds nothing.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn the_runner_is_told_as_a_command_is() {
    crate::builder_queue::lasting::RUNNER.set(true);
    let clone = karo_os::testkit::clone_at("queue-carried-runner");
    let one = next(&clone);
    let told = || held_by_each(&clone, &[(BRANCH, vec![&one]), ("HEAD", vec![&one])]);
    assert_eq!(told(), [set(&[]), set(&[&one])]);
    stand(&clone, &one);
    assert_eq!(told(), [set(&[&one]), set(&[&one])]);
}
