// A check that a fix went onto `develop` without: promotion runs it once its tools hold the fix, ends the debt on a green, and takes the
// fix back out of `develop` and `staging` on a red.

use serde_json::json;
use std::fmt::Write as _;

use super::*;
use crate::snapshot::skipped::{ask, owe, EVENT};
use crate::tier::line;
use karo_gate_land_filing::fast_track;

const CHECK: &str = "rust-changed";

// `staging` holds a change that waits, then the fix; `develop` the fix alone, put there without [`CHECK`].
struct Put {
    w: World,
    from: String,
    fix: String,
    to: String,
}

fn put_on(tag: &str) -> Put {
    let w = World::new(tag);
    let from = w.tip(DEVELOP);
    w.hand_in("waits.txt");
    let fix = w.hand_in("fix.txt");
    git(&w.root, &["checkout", "-q", "--detach", DEVELOP]);
    git(&w.root, &["cherry-pick", &fix]);
    let to = w.tip("HEAD");
    // a debt whose move was lost, `develop` never at its commit
    owe(&w.common, CHECK, &fix, (&from, &w.tip(STAGING))).unwrap();
    owe(&w.common, CHECK, &fix, (&from, &to)).unwrap();
    fast_track::put(&w.root, &from, &fix, &to).unwrap();
    Put { w, from, fix, to }
}

impl Put {
    // The runner's tools built from `commit`, as its `rebuilt` line says it.
    fn built(&self, commit: &str, ok: bool) {
        line(
            &self.w.common,
            "rebuilt",
            &json!({"ok": ok, "built": commit}),
        )
        .unwrap();
    }

    // One pass of the debts, the check answering `code` and printing `said`: the targets it was asked as.
    fn asked(&self, code: i32, said: &str) -> Vec<String> {
        let calls = RefCell::new(Vec::new());
        let rows = watched(&self.w.common);
        let make = |tree: &Path, target: &str, attempt: &Path| {
            assert_eq!(git(tree, &["rev-parse", "HEAD"]), self.to);
            calls.borrow_mut().push(target.to_owned());
            // the log is not held through a check of minutes
            assert!(let_go(&self.w.common, &rows));
            std::fs::write(attempt, said).unwrap();
            code
        };
        let tree = |c: &str| brought(&self.w.common, c);
        let tier = Tier {
            common: &self.w.common,
            now: &|| 100.0,
            wait_s: 0.0,
            checks: &[],
            tree: &tree,
            make: &make,
            together: None,
            push: &no_push,
            mirror: &no_mirror,
            refresh: &refreshed,
            env: &no_env,
            second: None,
        };
        ask(&tier).unwrap();
        calls.into_inner()
    }

    fn states(&self) -> Vec<String> {
        let all = of(&self.w, EVENT);
        let said = all.iter().filter(|l| l["to"] == self.to.as_str());
        said.map(|l| l["state"].as_str().unwrap().to_owned())
            .collect()
    }

    fn last_owed(&self) -> Value {
        of(&self.w, "owed").pop().unwrap()
    }

    fn files(&self, r: &str) -> String {
        git(&self.w.root, &["ls-tree", "--name-only", r])
    }
}

// Catches a debt nobody pays, one judged by the tools that were broken, and one dropped by a run that judged nothing.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
#[test]
fn the_skipped_check_runs_once_its_tools_hold_the_fix_and_a_green_ends_it() {
    let p = put_on("skipped-green");
    p.built(&p.from, true);
    p.built("", true);
    p.built(&p.to, false);
    assert!(
        p.asked(0, "").is_empty(),
        "the tools do not hold the fix yet"
    );
    p.built(&p.w.tip(DEVELOP), true);
    // a check that could not start, and one left to validation, are asked again
    let own = [format!("{CHECK} RUST_OWN={}", p.from)];
    assert_eq!(p.asked(-1, ""), own);
    assert_eq!(p.asked(0, "x: not run in promotion: 'rust test'\n"), own);
    assert_eq!(p.states(), ["owed"]);
    assert_eq!(p.asked(0, "fine\n"), own);
    assert_eq!(p.states(), ["owed", "green"]);
    assert_eq!(p.last_owed()["info"], true);
    assert_eq!(p.w.tip(DEVELOP), p.to);
    assert!(p.asked(0, "").is_empty(), "paid once");
}

// Catches a fix left on `develop` after the check it skipped went red, and a GM not told of it.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.gm_told_each_time.
#[test]
fn a_red_takes_the_fix_out_of_both_branches_and_says_so() {
    let p = put_on("skipped-red");
    p.built(&p.to, true);
    assert_eq!(p.asked(2, "broke\n").len(), 1);
    assert_eq!(p.states(), ["owed", "out"]);
    assert_eq!(p.files(DEVELOP), "a.txt");
    assert_eq!(p.files(STAGING), "a.txt\nwaits.txt");
    git(
        &p.w.root,
        &["merge-base", "--is-ancestor", DEVELOP, STAGING],
    );
    assert_eq!(of(&p.w, "eject")[0]["change"], p.fix.as_str());
    let said = p.last_owed();
    let said = said["line"].as_str().unwrap();
    assert!(
        said.contains("TELL THE GM") && said.contains("taken back out"),
        "{said}"
    );
    assert_eq!(refreshes(&p.w), 1);
    // a runner killed before that last line asks again, and finds the fix out already
    owe(&p.w.common, CHECK, &p.fix, (&p.from, &p.to)).unwrap();
    let kept: String = std::fs::read_to_string(crate::log::path(&p.w.common))
        .unwrap()
        .lines()
        .filter(|l| !l.contains("\"out\""))
        .fold(String::new(), |mut folded, l| {
            let _ = writeln!(folded, "{l}");
            folded
        });
    std::fs::write(crate::log::path(&p.w.common), kept).unwrap();
    p.built(&p.to, true);
    let develop = p.w.tip(DEVELOP);
    p.asked(2, "broke\n");
    assert_eq!(p.states().last().unwrap(), "out");
    assert_eq!(p.w.tip(DEVELOP), develop);
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
#[test]
fn a_fix_that_later_work_on_develop_builds_on_stands_and_is_said_to() {
    let p = put_on("skipped-stands");
    git(&p.w.root, &["checkout", "-q", "--detach", DEVELOP]);
    commit(&p.w.root, "fix.txt", "built on\n");
    git(&p.w.root, &["update-ref", DEVELOP, "HEAD"]);
    p.built(&p.to, true);
    p.asked(2, "broke\n");
    assert_eq!(p.states(), ["owed", "stands"]);
    assert_eq!(p.files(DEVELOP), "a.txt\nfix.txt");
    let said = p.last_owed();
    let said = said["line"].as_str().unwrap();
    assert!(said.contains("still on develop"), "{said}");
}

// Catches an error that ends promotion's runner at each pass where `staging` cannot take the revert.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
#[test]
fn work_on_develop_that_staging_cannot_take_leaves_the_fix_and_says_so() {
    let p = put_on("skipped-apart");
    git(&p.w.root, &["checkout", "-q", "--detach", DEVELOP]);
    commit(&p.w.root, "waits.txt", "another\n");
    git(&p.w.root, &["update-ref", DEVELOP, "HEAD"]);
    p.built(&p.to, true);
    p.asked(2, "broke\n");
    assert_eq!(p.states(), ["owed", "stands"]);
    let said = p.last_owed();
    assert!(said["line"].as_str().unwrap().contains("does not merge"));
}

// Catches a red fix said to be out where every swap was lost to another writer.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
#[test]
fn a_swap_lost_each_time_is_said_and_the_fix_stands() {
    let p = put_on("skipped-lost");
    let beside = ["one.txt", "two.txt"].map(|file| {
        git(&p.w.root, &["checkout", "-q", "--detach", &p.to]);
        commit(&p.w.root, file, "x\n");
        let made = p.w.tip("HEAD");
        // staging holds each before develop does, as every writer of develop puts it
        git(&p.w.root, &["checkout", "-q", "--detach", STAGING]);
        git(&p.w.root, &["merge", "-q", "-m", file, &made]);
        git(&p.w.root, &["update-ref", STAGING, "HEAD"]);
        made
    });
    p.built(&p.to, true);
    karo_gate_land_base::testkit::held::rival(DEVELOP, [&beside[0], &beside[1]], usize::MAX);
    p.asked(2, "broke\n");
    karo_os::spawn::answering(None);
    assert_eq!(p.states(), ["owed", "stands"]);
    let said = p.last_owed();
    assert!(said["line"].as_str().unwrap().contains("was lost 3 times"));
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
#[test]
fn a_check_of_what_changed_is_asked_from_before_the_fix() {
    use crate::snapshot::skipped::words;
    assert_eq!(words("hooks-changed", "abc"), "hooks-changed HOOKS_OWN=abc");
    assert_eq!(words("rust-changed", "abc"), "rust-changed RUST_OWN=abc");
    assert_eq!(words("builder-steps", "abc"), "builder-steps");
}

// Catches a red fix that later work on `staging` builds on said to be out of it, and a repair that does not name whose fix it is.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
// SLOW: a whole step of the tier is run on a repository in memory, since what is asked is where the branches end up
#[test]
fn a_fix_that_later_work_on_staging_builds_on_is_said_to_stand_there() {
    let p = put_on("skipped-held");
    p.w.hand_in("specs/open/features/9-x/plan.md");
    git(&p.w.root, &["checkout", "-q", "--detach", STAGING]);
    // a file of its own too, so that it is never reverted with the fix
    karo_gate_core::ci::fixtures::put(&p.w.root, "own.txt", "x\n");
    commit(&p.w.root, "fix.txt", "built on\n");
    git(&p.w.root, &["update-ref", STAGING, "HEAD"]);
    let done =
        json!({"event": "done", "tree": "t", "detail": "9 T1", "handed_in": true, "commit": p.fix});
    let pool = p.w.common.join(karo_text::names::POOL_LOG);
    std::fs::write(pool, format!("{done}\n")).unwrap();
    p.built(&p.to, true);
    p.asked(2, "broke\n");
    let owed = of(&p.w, "owed");
    let told = |l: &&Value| {
        l["line"]
            .as_str()
            .is_some_and(|s| s.contains("its revert not to be made"))
    };
    assert_eq!(owed.iter().filter(told).count(), 1, "{owed:?}");
    let repair = crate::repairs::read(&p.w.common).pop().unwrap();
    assert_eq!(
        (&repair["feature"], &repair["tasks"]),
        (&json!("9-x"), &json!(["T1"]))
    );
}
