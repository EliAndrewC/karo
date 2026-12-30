// `make promotion-fix` on a repository in memory: the pool tree of repair r9 stands at `staging`'s tip, one change ahead of `develop`,
// after check-7 went red. What is not green, not whole or not that repair's moves nothing, and a green moves `develop` once.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, held, put};
use karo_gate_core::Reply;
use karo_gate_land_base::branches::{DEVELOP, STAGING};
use karo_gate_land_base::testkit::held::rival;
use karo_gate_task_brief::builder_done::Words;
use karo_lane::repair_type::WHY_PROMOTION;
use karo_text::builder_pool;
use serde_json::{json, Value};

use super::{promotion_fix, CONFLICT, TRIES};
use crate::snapshot::{Tier, REVERTS};
use crate::tier::{lines, CLOSES, TAKEN};

const FILED: &str = "specs/open/features/9-x/notes.md";
const SPEC: &str = "specs/open/features/448-y/spec.md";

struct World {
    _dir: karo_os::tempdir::TempDir,
    root: PathBuf,
    common: PathBuf,
    // The builder's tree, held for r9.
    tree: PathBuf,
}

impl World {
    fn new(tag: &str) -> Self {
        let dir = karo_os::tempdir::TempDir::new(tag);
        let root = dir.join("clone");
        std::fs::create_dir_all(&root).unwrap();
        held(&root, &["-b", "main"]);
        for (k, v) in [("user.email", "t@t"), ("user.name", "t")] {
            git(&root, &["config", k, v]);
        }
        put(&root, "a.rs", "one\ntwo\nthree\n");
        put(&root, SPEC, "# Y\n\n**Status**: Open\n");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "the start"]);
        git(&root, &["update-ref", DEVELOP, "main"]);
        git(&root, &["update-ref", "refs/remotes/origin/main", "main"]);
        let common = root.join(".git");
        let tree = dir.join("b1");
        let w = Self {
            _dir: dir,
            root,
            common,
            tree,
        };
        w.on(DEVELOP, STAGING, &[("w.rs", "red\n")]);
        let at = w.tree.to_string_lossy().into_owned();
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &at, STAGING],
        );
        w.entry(WHY_PROMOTION);
        w.hold("r9");
        w
    }

    // `files` committed on `from`, in a tree beside the clone, and `to` moved to it: the commit.
    fn on(&self, from: &str, to: &str, files: &[(&str, &str)]) -> String {
        let side = self.root.with_file_name("side");
        if !side.is_dir() {
            let at = side.to_string_lossy().into_owned();
            git(&self.root, &["worktree", "add", "-q", "--detach", &at]);
        }
        git(&side, &["checkout", "-q", "--detach", from]);
        for (rel, text) in files {
            put(&side, rel, text);
        }
        git(&side, &["add", "-A"]);
        git(
            &side,
            &["commit", "-qm", &format!("{} on {from}", files[0].0)],
        );
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&self.root, &["update-ref", to, &sha]);
        sha
    }

    fn develop_takes(&self, rel: &str, text: &str) -> String {
        self.on(DEVELOP, DEVELOP, &[(rel, text)])
    }

    // The entry r9 filed, its `why`.
    fn entry(&self, why: &str) {
        let e = json!({"utc": "2026-12-30T21:00:00Z", "repair": "r9", "feature": "main", "tasks": [], "kind": "integrate",
                       "ejected": [], "batch": "check-7", "why": why, "units": [], "attempt": ""});
        put(&self.common, "karo-lane/repairs.jsonl", &format!("{e}\n"));
    }

    fn hold(&self, task: &str) {
        let held = builder_pool::Tree {
            tree: self.tree.clone(),
            feature: "main".to_owned(),
            tasks: vec![task.to_owned()],
            since: String::new(),
        };
        builder_pool::write(&self.common, &[held]).unwrap();
        let brief = json!({"event": "brief", "tree": self.tree, "detail": format!("main {task}"), "kind": "fix", "repair": task});
        put(&self.common, "builder-pool.log", &format!("{brief}\n"));
    }

    fn tip(&self, r: &str) -> String {
        git(&self.root, &["rev-parse", r])
    }

    fn holds(&self, r: &str, file: &str) -> String {
        git(&self.root, &["show", &format!("{r}:{file}")])
    }

    // The command with every check green: its reply and the checks run.
    fn green(&self) -> (Reply, Vec<String>) {
        self.run(&self.tree, ("mended", ""), &|_| 0)
    }

    // The command at `cwd` with MSG and GUARD, each check's exit `code`'s of its target.
    fn run(
        &self,
        cwd: &Path,
        (msg, guard): (&str, &str),
        code: &dyn Fn(&str) -> i32,
    ) -> (Reply, Vec<String>) {
        let did = RefCell::new(Vec::new());
        let checks = ["rust-changed", "hooks-changed", "lint-changed"].map(str::to_owned);
        let tier = Tier {
            common: &self.common,
            now: &|| 100.0,
            wait_s: 0.0,
            checks: &checks,
            tree: &|_| Err("the tier's tree is the runner's".to_owned()),
            make: &|tree, target, attempt| {
                assert_eq!(tree, self.tree);
                assert!(attempt.ends_with("karo-lane/attempts/promotion-fix-r9.log"));
                did.borrow_mut().push(target.to_owned());
                code(target)
            },
            push: &|_, _| Err("nothing blocking is here".to_owned()),
            mirror: &|_| Ok(()),
            refresh: &|_| did.borrow_mut().push("refresh".to_owned()),
            // a review is looked for twice, 10 ms apart
            env: &|name| (name == super::review::WAIT).then(|| "0.01".to_owned()),
            second: None,
        };
        let r = promotion_fix(&tier, cwd, Words::plain(msg, guard));
        (r, did.into_inner())
    }

    // A stop of exit `code` holding `words`, `develop` still at `d` and no line written.
    fn stopped(&self, r: &Reply, (code, words): (i32, &str), d: &str) {
        assert_eq!(r.code, code, "{}{}", r.stdout, r.stderr);
        assert!(r.stderr.contains(words), "{}", r.stderr);
        assert_eq!(self.tip(DEVELOP), d);
        assert!(lines(&self.common).is_empty());
    }
}

const ALL: [&str; 3] = ["rust-changed", "hooks-changed", "lint-changed"];

// The checks run, each once a round, for `rounds` rounds, then the refresh of a move.
fn rounds(rounds: usize) -> Vec<String> {
    let all = ALL.iter().cycle().take(rounds * ALL.len());
    all.chain(&["refresh"]).map(|s| (*s).to_owned()).collect()
}

// Would catch a fixed tree sent through a second promotion, a move no reader of the lane's log sees, and one made twice.
#[test]
fn a_green_tree_is_committed_and_develop_moved_to_it_once_with_no_snapshot() {
    let w = World::new("promotion-fix");
    let (before, staging) = (w.tip(DEVELOP), w.tip(STAGING));
    put(&w.tree, "w.rs", "mended\n");
    // a lint red is told and holds nothing, as at a promotion
    let lint = |t: &str| i32::from(t == "lint-changed");
    let (r, did) = w.run(&w.tree, ("the red mended\n\nwhat was wrong", ""), &lint);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(did, rounds(1));
    let to = w.tip(DEVELOP);
    assert_eq!(w.holds(DEVELOP, "w.rs"), "mended");
    assert_eq!(git(&w.root, &["rev-parse", &format!("{to}^")]), staging);
    // fails with: staging holds it, with nothing more to promote
    assert_eq!(w.tip(STAGING), to);
    let said = git(&w.root, &["log", "-1", "--format=%B", &to]);
    let held = said.starts_with("the red mended\n\nwhat was wrong");
    assert!(held, "{said}");
    let own = lines(&w.common);
    let events: Vec<&Value> = own.iter().map(|l| &l["event"]).collect();
    assert_eq!(events, ["run", "moved"]);
    for l in own.iter() {
        assert_eq!((&l["id"], &l["repair"]), (&json!("check-7"), &json!("r9")));
        assert_eq!(l["snapshot"], to.as_str());
        assert_eq!(l["reported"], json!(["lint-changed"]));
    }
    assert_eq!(
        (&own[0]["code"], &own[1]["from"]),
        (&json!(0), &json!(before))
    );
    drop(own);
    let (r, did) = w.green();
    // the repair is answered and the tree free, so the command is refused there
    assert_eq!((r.code, did.len(), w.tip(DEVELOP)), (2, 0, to));
}

// Would catch a red let through, a red named alone where two stand, and a tree whose committed work a second run refuses.
#[test]
fn a_red_moves_nothing_and_names_every_red_and_the_next_run_goes_on_from_it() {
    let w = World::new("promotion-fix-red");
    let d = w.tip(DEVELOP);
    put(&w.tree, "w.rs", "half\n");
    let (r, did) = w.run(&w.tree, ("half", ""), &|_| 2);
    w.stopped(
        &r,
        (1, "red in make rust-changed, make hooks-changed - "),
        &d,
    );
    assert!(r.stderr.contains("promotion-fix-r9.log"), "{}", r.stderr);
    assert_eq!(did, ALL);
    // nothing changed since: the commit made is the one checked
    let at = git(&w.tree, &["rev-parse", "HEAD"]);
    let (r, _) = w.green();
    assert_eq!((r.code, w.tip(DEVELOP)), (0, at));
}

// Would catch a tree that carries onto `develop` what a promotion is held for.
#[test]
fn a_doubled_task_id_and_a_closing_feature_are_refused_with_every_check_green() {
    let w = World::new("promotion-fix-held");
    let d = w.tip(DEVELOP);
    let task = "---\nid: F448.T126\ntitle: b\ntype: Lane\n---\n\nWhy.\n";
    put(
        &w.tree,
        "specs/open/features/448-y/tasks/F448.T126.md",
        task,
    );
    put(
        &w.tree,
        "specs/open/features/448-y/tasks-done.md",
        "- [x] T126 b\n",
    );
    let (r, did) = w.green();
    w.stopped(&r, (1, &format!("held for {TAKEN} - ")), &d);
    assert!(r.stderr.contains("T126"), "{}", r.stderr);
    assert_eq!(did, ALL);
    git(
        &w.tree,
        &["rm", "-q", "specs/open/features/448-y/tasks-done.md"],
    );
    put(
        &w.tree,
        SPEC,
        "# Y\n\n**Status**: Done 2026-12-30 (449 T1)\n",
    );
    let (r, _) = w.green();
    w.stopped(&r, (1, &format!("held for {CLOSES} - ")), &d);
    assert!(r.stderr.contains("448-y"), "{}", r.stderr);
}

// Would catch code of `develop`'s that no check read beside the mend, and a check run again for a filing.
#[test]
fn documents_develop_took_are_merged_unchecked_and_code_is_checked_again() {
    let w = World::new("promotion-fix-documents");
    let filed = w.develop_takes(FILED, "filed\n");
    let (r, did) = w.green();
    assert_eq!((r.code, did), (0, rounds(1)), "{}", r.stderr);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{DEVELOP}^2")]), filed);
    assert_eq!(w.holds(DEVELOP, FILED), "filed");
    let w = World::new("promotion-fix-code");
    w.develop_takes("c.rs", "code\n");
    let (r, did) = w.green();
    assert_eq!((r.code, did), (0, rounds(2)), "{}", r.stderr);
    assert_eq!(
        (w.holds(DEVELOP, "c.rs"), w.holds(DEVELOP, "w.rs")),
        ("code".into(), "red".into())
    );
}

// Would catch a conflict thrown away, resolved with its markers in, or landed with its resolution unchecked.
#[test]
fn a_conflict_with_develop_is_left_in_the_tree_and_its_resolution_checked() {
    let w = World::new("promotion-fix-conflict");
    put(&w.tree, "a.rs", "one\nmine\nthree\n");
    let d = w.develop_takes("a.rs", "one\ntheirs\nthree\n");
    let (r, _) = w.green();
    w.stopped(&r, (CONFLICT, "does not merge in clean"), &d);
    assert!(r.stderr.contains("a.rs"), "{}", r.stderr);
    let left = std::fs::read_to_string(w.tree.join("a.rs")).unwrap();
    assert!(left.contains("mine") && left.contains("theirs"), "{left}");
    // asked again unresolved: the merge stands as it was
    let (r, did) = w.green();
    w.stopped(&r, (2, "an unmerged path stands: a.rs"), &d);
    assert!(did.is_empty(), "{did:?}");
    assert_eq!(git(&w.tree, &["rev-parse", "MERGE_HEAD"]), d);
    put(&w.tree, "a.rs", "one\nmine and theirs\nthree\n");
    git(&w.tree, &["add", "a.rs"]);
    let (r, did) = w.green();
    assert_eq!((r.code, did), (0, rounds(1)), "{}", r.stderr);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{DEVELOP}^2")]), d);
    assert_eq!(w.holds(DEVELOP, "a.rs"), "one\nmine and theirs\nthree");
}

// Would catch the last step never asked, or the checks and the move made a second time for its conflict.
#[test]
fn a_conflict_on_the_way_back_into_staging_is_finished_by_the_same_command_with_no_check() {
    let w = World::new("promotion-fix-back");
    put(&w.tree, "w.rs", "mended\n");
    w.on(STAGING, STAGING, &[("w.rs", "newer\n")]);
    let (r, did) = w.green();
    assert_eq!((r.code, did), (4, rounds(1)), "{}", r.stderr);
    assert!(r.stdout.contains("develop is moved to"), "{}", r.stdout);
    let to = w.tip(DEVELOP);
    assert_eq!(w.holds(DEVELOP, "w.rs"), "mended");
    put(&w.tree, "w.rs", "mended and newer\n");
    git(&w.tree, &["add", "w.rs"]);
    let (r, did) = w.green();
    assert_eq!((r.code, did.len()), (0, 0), "{}", r.stderr);
    assert_eq!(w.tip(DEVELOP), to);
    assert_eq!(w.holds(STAGING, "w.rs"), "mended and newer");
}

// Would catch a filing that wins the swap undone by the move, and a command that never ends beside a busy `develop`.
#[test]
fn a_lost_swap_is_made_again_over_what_won_it_and_given_up_after_the_tries() {
    let w = World::new("promotion-fix-swap");
    let d = w.tip(DEVELOP);
    let filed = w.develop_takes(FILED, "filed\n");
    git(&w.root, &["update-ref", DEVELOP, &d]);
    rival(DEVELOP, [&d, &filed], 1);
    let (r, did) = w.green();
    karo_os::spawn::answering(None);
    assert_eq!((r.code, did), (0, rounds(1)), "{}", r.stderr);
    assert_eq!(
        (w.holds(DEVELOP, FILED), w.holds(DEVELOP, "w.rs")),
        ("filed".into(), "red".into())
    );
    // `develop` goes between two filings for as long as it is asked
    let w = World::new("promotion-fix-swaps");
    let d = w.tip(DEVELOP);
    let one = w.develop_takes(FILED, "one\n");
    git(&w.root, &["update-ref", DEVELOP, &d]);
    let other = w.develop_takes("specs/open/features/9-x/more.md", "other\n");
    rival(DEVELOP, [&one, &other], usize::MAX);
    let (r, did) = w.green();
    karo_os::spawn::answering(None);
    assert_eq!((r.code, did.len()), (1, ALL.len()), "{}", r.stderr);
    let words = format!("moved under each of {TRIES} tries");
    assert!(r.stderr.contains(&words), "{}", r.stderr);
}

// Would catch a builder of any other work who puts it onto `develop` past promotion.
#[test]
fn any_other_tree_is_refused_and_so_is_a_run_with_no_words() {
    let w = World::new("promotion-fix-other");
    let d = w.tip(DEVELOP);
    let none = |r: &(Reply, Vec<String>), words: &str| {
        w.stopped(&r.0, (2, words), &d);
        assert!(r.1.is_empty(), "{:?}", r.1);
    };
    none(
        &w.run(&w.tree, (" ", ""), &|_| 0),
        "make promotion-fix MSG=",
    );
    // the clone itself, held by nobody
    none(
        &w.run(&w.root, ("m", ""), &|_| 0),
        "is not held for the repair of a red promotion",
    );
    w.hold("r8");
    none(&w.green(), "is not held for");
    w.hold("r9");
    w.entry("develop");
    none(&w.green(), "is not held for");
    // no repository at all
    let r = w.run(Path::new("/"), ("m", ""), &|_| 0).0;
    assert!(
        r.stderr.contains("git rev-parse --show-toplevel failed"),
        "{}",
        r.stderr
    );
}

// Would catch a guard file changed with no reason in the commit, and the hand-in's command named in place of this one.
#[test]
fn an_edit_of_a_guard_file_owes_its_reason_and_a_revert_in_progress_is_committed() {
    let w = World::new("promotion-fix-guard");
    let d = w.tip(DEVELOP);
    let hook = "Makefile";
    put(&w.tree, hook, "all: ;\n");
    let (r, _) = w.green();
    w.stopped(&r, (2, "GUARD_EDIT_OK"), &d);
    assert!(r.stderr.contains("make promotion-fix MSG="), "{}", r.stderr);
    assert!(!r.stderr.contains("builder-done"), "{}", r.stderr);
    // the marker `git revert -n` leaves
    let dir = PathBuf::from(git(&w.tree, &["rev-parse", "--absolute-git-dir"]));
    std::fs::write(dir.join("REVERT_HEAD"), format!("{d}\n")).unwrap();
    let (r, _) = w.run(&w.tree, ("m", "a hook the mend needs"), &|_| 0);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let said = git(&w.root, &["log", "-1", "--format=%B", DEVELOP]);
    let held = said.contains("GUARD_EDIT_OK: a hook the mend needs");
    assert!(held, "{said}");
    assert!(!dir.join("REVERT_HEAD").exists());
}

#[test]
fn a_branch_that_is_not_there_is_named() {
    let w = World::new("promotion-fix-refs");
    git(&w.root, &["update-ref", "-d", DEVELOP]);
    let (r, _) = w.green();
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("names no commit"), "{}", r.stderr);
}

// Would catch a red promotion's repair stopped before its tests by what landed on `staging` after its tree was taken.
#[test]
fn a_repair_s_check_asks_nothing_of_a_newer_staging() {
    let w = World::new("promotion-fix-make");
    let recipe =
        "check-tier:\n\t@:\nok:\n\t@echo \"$$KARO_BUILD_CRITICAL $$STAGING_CONFLICT_OK\"\n";
    std::fs::write(w.root.join("Makefile"), recipe).unwrap();
    let kept = w.root.join("kept.log");
    assert_eq!(crate::snapshot::make_fix(&w.root, "ok", &kept), 0);
    let said = std::fs::read_to_string(&kept).unwrap();
    let held = said.ends_with("\n1 a red promotion's repair takes staging once\n");
    assert!(held, "{said}");
}

// Would catch a move whose lines are lost for good where the command was killed between the swap and the last of what follows it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_command_killed_after_the_swap_is_finished_by_the_next_run_with_no_check() {
    let w = World::new("promotion-fix-killed");
    let (d, to) = (w.tip(DEVELOP), w.tip(STAGING));
    let dir = PathBuf::from(git(&w.tree, &["rev-parse", "--absolute-git-dir"]));
    let kept = |repair: &str| {
        let run = json!({"id": "check-7", "repair": repair, "snapshot": to, "from": d, "code": 0, "minutes": 2.0,
                         "reported": [], "checks": [], "review": "r9-1"});
        std::fs::write(dir.join(super::MOVE), run.to_string()).unwrap();
    };
    // killed before the swap: nothing is said moved, and the checks run
    kept("r9");
    let (r, did) = w.run(&w.tree, ("m", ""), &|_| 2);
    w.stopped(&r, (1, "red in "), &d);
    assert_eq!(did, ALL);
    // killed after it; a filing has moved `develop` on since
    git(&w.root, &["update-ref", DEVELOP, &to]);
    w.develop_takes(FILED, "filed\n");
    let (r, did) = w.green();
    assert_eq!((r.code, did), (0, rounds(0)), "{}", r.stderr);
    let own = lines(&w.common);
    let events: Vec<&Value> = own.iter().map(|l| &l["event"]).collect();
    assert_eq!(events, ["run", "moved"]);
    assert_eq!(own[1]["from"], d.as_str());
    assert_eq!(own[1]["snapshot"], to.as_str());
    assert_eq!(own[1]["review"], "r9-1");
    assert!(!dir.join(super::MOVE).exists());
    // another repair's is not this one's move
    let w = World::new("promotion-fix-killed-other");
    let dir = PathBuf::from(git(&w.tree, &["rev-parse", "--absolute-git-dir"]));
    let run = json!({"repair": "r8", "snapshot": w.tip(DEVELOP)});
    std::fs::write(dir.join(super::MOVE), run.to_string()).unwrap();
    let (r, did) = w.green();
    assert_eq!((r.code, did), (0, rounds(1)), "{}", r.stderr);
}

// Asserts DEVELOP_KEEPS_TICKED_WORK.standing_revert_holds_snapshot.
// Would catch work that `develop` holds taken off it by this road, which no snapshot is asked about.
#[test]
fn an_eject_still_reverting_what_develop_holds_is_refused_with_every_check_green() {
    let w = World::new("promotion-fix-reverts");
    let handed = w.on(STAGING, STAGING, &[("f.rs", "fixed\n")]);
    git(&w.root, &["update-ref", DEVELOP, &handed]);
    git(&w.tree, &["checkout", "-q", "--detach", &handed]);
    git(&w.tree, &["rm", "-q", "f.rs"]);
    let short = &handed[..10];
    let msg = format!("eject: revert 448-y T440 ({short}) of snapshot {short} - red");
    git(&w.tree, &["commit", "-qm", &msg]);
    let (r, did) = w.green();
    w.stopped(&r, (1, &format!("held for {REVERTS} - ")), &handed);
    assert!(r.stderr.contains("f.rs"), "{}", r.stderr);
    assert_eq!(did, ALL);
    // put back as `develop` has it, the way on the decision names
    put(&w.tree, "f.rs", "fixed\n");
    let (r, _) = w.green();
    assert_eq!((r.code, w.holds(DEVELOP, "f.rs")), (0, "fixed".into()));
}

// Would catch a changed refusal put onto `develop` with its decision unanswered, a refusal that names the wrong command, and the
// message's line not taken as the answer.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_changed_refusal_is_committed_only_with_its_decision_answered_for() {
    let w = World::new("promotion-fix-rule");
    let d = w.tip(DEVELOP);
    put(
        &w.tree,
        "docs/process/NEW_RULE/CLAUDE.md",
        "The rule.\n\n- `bites`: it bites.\n",
    );
    put(&w.tree, "docs/process/NEW_RULE/why.md", "Why.\n");
    let code = format!(
        "// {}: NEW_RULE.bites\nfn f() {{\n    refuse(1);\n}}\n",
        "PROCESS"
    );
    put(&w.tree, "rust/gate/new.rs", &code);
    let head = git(&w.tree, &["rev-parse", "HEAD"]);
    let (r, did) = w.green();
    w.stopped(&r, (2, "rust/gate/new.rs:3 (`f`)"), &d);
    assert!(
        r.stderr.contains("run make promotion-fix again"),
        "{}",
        r.stderr
    );
    assert_eq!((did.len(), git(&w.tree, &["rev-parse", "HEAD"])), (0, head));
    let said = "mended\n\nRule unchanged: NEW_RULE - its message reworded alone";
    let (r, _) = w.run(&w.tree, (said, ""), &|_| 0);
    assert_eq!(r.code, 0, "{}", r.stderr);
}

// Would catch a merge's own changed refusal let through because the commit is a merge, one its other parent brought asked again, and
// a refused merge no longer in progress.
// Asserts DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in.
#[test]
fn a_merge_is_asked_what_neither_parent_holds() {
    let w = World::new("promotion-fix-rule-merge");
    let rule = (
        "docs/process/NEW_RULE/CLAUDE.md",
        "The rule.\n\n- `bites`: it bites.\n",
    );
    let why = ("docs/process/NEW_RULE/why.md", "Why.\n");
    let theirs = format!(
        "// {}: NEW_RULE.bites\nfn g() {{\n    refuse(2);\n}}\n",
        "PROCESS"
    );
    let side = w.on(
        DEVELOP,
        "refs/heads/other",
        &[rule, why, ("rust/gate/theirs.rs", &theirs)],
    );
    git(&w.tree, &["merge", "-q", "--no-ff", "--no-commit", &side]);
    put(
        &w.tree,
        "rust/gate/ours.rs",
        &theirs.replace("fn g", "fn ours").replace("(2)", "(3)"),
    );
    let d = w.tip(DEVELOP);
    let (r, _) = w.green();
    w.stopped(&r, (2, "rust/gate/ours.rs:3 (`ours`)"), &d);
    assert!(!r.stderr.contains("theirs.rs"), "{}", r.stderr);
    assert_eq!(git(&w.tree, &["rev-parse", "MERGE_HEAD"]), side);
}

// The world's clone at `review-tier` `staged-to-develop`.
fn reviewed_world(tag: &str) -> World {
    let w = World::new(tag);
    let home = karo_lane_facts::knobs::clone_of(&w.common);
    let staged = r#"{"review-tier": {"state": "staged-to-develop"}}"#;
    karo_os::testkit::knobs::write(&home, staged);
    w
}

impl World {
    // The reply `text` recorded for the review `id`, as its agent records it.
    fn replied(&self, id: &str, text: &str) {
        let reply = self.common.join(format!("{id}.reply"));
        std::fs::write(&reply, text).unwrap();
        let args = ["record", id, reply.to_str().unwrap()];
        let r = crate::review::cli(&args, &self.common, &self.tree, "2026-12-30T22:00:00Z");
        assert_eq!(r.code, 0, "{} {}", r.stdout, r.stderr);
    }

    // The red snapshot check-7's review asked, of `changes`.
    fn asked(&self, changes: &[&str]) {
        let owed =
            json!({"id": "check-7", "batch": "check-7", "review": "b.md", "changes": changes});
        crate::tier::line(&self.common, "owed", &owed).unwrap();
    }

    // The reviews asked so far, each with the changes it reads.
    fn reviews(&self) -> Vec<(String, Vec<String>)> {
        let own = lines(&self.common);
        let owed = own.iter().filter(|l| l["event"] == "owed");
        let read = |l: &Value| serde_json::from_value(l["changes"].clone()).unwrap();
        owed.map(|l| (l["id"].as_str().unwrap().to_owned(), read(l)))
            .collect()
    }

    // The command with every check green, stopped for its review: `words` told and `develop` still at `d`.
    fn held(&self, words: &str, d: &str) {
        let (r, _) = self.green();
        assert_eq!(r.code, 1, "{}{}", r.stdout, r.stderr);
        assert!(r.stderr.contains(words), "{}", r.stderr);
        assert_eq!(self.tip(DEVELOP), d);
    }
}

const CLEAR: &str = "VERDICT: CLEAR\n";

fn found(on: &str, what: &str) -> String {
    let on = &on[..10];
    format!("FINDING {on} | redo | dependent: no | occurred: yes | {what}\nVERDICT: FINDINGS\n")
}

// Would catch a mend put onto `develop` that no review read, a review asked at each run, and a `moved` line the push to main cannot ask by.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_mend_waits_for_a_review_of_all_it_carries_where_the_tier_asks_one() {
    let w = reviewed_world("promotion-fix-review");
    let (d, change) = (w.tip(DEVELOP), w.tip(STAGING));
    put(&w.tree, "w.rs", "mended\n");
    w.held("the tier review r9-1 is not recorded yet", &d);
    let mend = git(&w.tree, &["rev-parse", "HEAD"]);
    let all = vec![change, mend.clone()];
    assert_eq!(w.reviews(), [("r9-1".to_owned(), all.clone())]);
    // a filing taken meanwhile is no change to review, and the same review is waited for
    w.develop_takes(FILED, "filed\n");
    let d = w.tip(DEVELOP);
    w.held("the tier review r9-1 is not recorded yet", &d);
    assert_eq!(w.reviews().len(), 1);
    w.replied("r9-1", CLEAR);
    let (r, _) = w.green();
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(w.holds(DEVELOP, "w.rs"), "mended");
    let own = lines(&w.common);
    let moved = own.iter().find(|l| l["event"] == "moved").unwrap();
    assert_eq!(
        (&moved["review"], &moved["id"]),
        (&json!("r9-1"), &json!("check-7"))
    );
}

// Would catch the red snapshot's own review passed over, its findings kept from the builder, a finding held against a mend that answers
// it, and a run again with nothing changed that asks a new review.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn the_red_snapshot_s_review_is_waited_for_and_its_findings_mended_before_a_new_one() {
    let w = reviewed_world("promotion-fix-review-red");
    let (d, change) = (w.tip(DEVELOP), w.tip(STAGING));
    w.asked(&[&change]);
    put(&w.tree, "w.rs", "mended\n");
    w.held("the tier review check-7 is not recorded yet", &d);
    w.replied("check-7", &found(&change, "the guard lets it through"));
    for _ in 0..2 {
        w.held("the guard lets it through", &d);
        assert_eq!(w.reviews().len(), 1);
    }
    put(&w.tree, "w.rs", "mended whole\n");
    w.held("the tier review r9-1 is not recorded yet", &d);
    assert_eq!(w.reviews()[1].1.len(), 3);
    // its own finding is told and answered the same way
    let mend = git(&w.tree, &["rev-parse", "HEAD"]);
    w.replied("r9-1", &found(&mend, "half of it"));
    w.held("tier review finding f2 on ", &d);
    git(
        &w.tree,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "Decisions:\n- it is whole",
        ],
    );
    w.held("the tier review r9-2 is not recorded yet", &d);
    w.replied("r9-2", CLEAR);
    let (r, _) = w.green();
    assert_eq!((r.code, w.reviews().len()), (0, 3), "{}", r.stderr);
}

// Would catch findings the brief told already asked to be mended twice, and a green review of the red snapshot taken for one of the mend.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_mend_is_read_after_a_review_told_by_the_brief_and_after_a_green_one() {
    let w = reviewed_world("promotion-fix-review-brief");
    let (d, change) = (w.tip(DEVELOP), w.tip(STAGING));
    w.asked(&[&change]);
    w.replied("check-7", &found(&change, "wrong"));
    let told = json!({"id": "check-7", "spent": true, "told": [change]});
    crate::tier::line(&w.common, "review-released", &told).unwrap();
    put(&w.tree, "w.rs", "mended\n");
    w.held("the tier review r9-1 is not recorded yet", &d);
    let w = reviewed_world("promotion-fix-review-green");
    let (d, change) = (w.tip(DEVELOP), w.tip(STAGING));
    w.asked(&[&change]);
    w.replied("check-7", CLEAR);
    put(&w.tree, "w.rs", "mended\n");
    w.held("the tier review r9-1 is not recorded yet", &d);
    // the red gone with nothing changed: the snapshot's own review has read it all
    let w = reviewed_world("promotion-fix-review-same");
    w.asked(&[&w.tip(STAGING)]);
    w.replied("check-7", CLEAR);
    let (r, _) = w.green();
    assert_eq!((r.code, w.reviews().len()), (0, 1), "{}", r.stderr);
}

// Would catch a conflict's resolution, written by the builder, put onto `develop` unread, and a tree with nothing to review held for one.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_resolution_is_reviewed_and_a_tree_with_no_change_asks_nothing() {
    let w = reviewed_world("promotion-fix-review-merge");
    put(&w.tree, "a.rs", "one\nmine\nthree\n");
    let d = w.develop_takes("a.rs", "one\ntheirs\nthree\n");
    assert_eq!(w.green().0.code, CONFLICT);
    put(&w.tree, "a.rs", "one\nboth\nthree\n");
    git(&w.tree, &["add", "a.rs"]);
    w.held("the tier review r9-1 is not recorded yet", &d);
    let merge = git(&w.tree, &["rev-parse", "HEAD"]);
    let asked = w.reviews();
    assert_eq!((asked[0].1.len(), asked[0].1.last()), (3, Some(&merge)));
    // `develop` holds the whole of the tree already
    let w = reviewed_world("promotion-fix-review-none");
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    let (r, _) = w.green();
    assert_eq!((r.code, w.reviews().len()), (0, 0), "{}", r.stderr);
}
