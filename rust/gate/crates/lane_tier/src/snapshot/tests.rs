// The correctness tier's step on a scratch repository in the develop branch layout (its checkout, and the coordinator's tree
// under its `.worktrees/`, named in the registry): its tree made once by the pool, main taken into `staging`, `staging`'s tip
// frozen and run, `develop` moved on green with no owed line, a red owed once and never run again, the wait honored, and every
// line the tier's.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};

use karo_gate_core::ci::fixtures::{commit, git};
use serde_json::Value;

use super::{step, tree, Seen, Tier, RED};
use crate::tier::TIER;

const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";
const MAIN: &str = "refs/remotes/origin/main";

// The tier's lines of the log under `common`, as the tests read them: copies, each log read for the call alone.
fn lines(common: &Path) -> Vec<Value> {
    let log = crate::log::read(common);
    crate::tier::lines(&log).into_iter().cloned().collect()
}

struct World {
    // the described repository; none on real `git`, whose directory is the next field
    told: Option<karo_gate_task_tree::told::Told>,
    _dir: Option<karo_os::tempdir::TempDir>,
    root: PathBuf,
    common: PathBuf,
}

impl World {
    // The world on a repository described, no `git` started (`task_tree`'s `told`, which a test there holds to `git`).
    fn new(tag: &str) -> Self {
        let (dir, root) = Self::place(tag);
        let told = karo_gate_task_tree::told::empty(dir, &root);
        Self::made(Some(told), None, root)
    }

    // The same world on real `git`, for a test that asks what the description does not answer.
    fn real(tag: &str) -> Self {
        let (dir, root) = Self::place(tag);
        Self::made(None, Some(dir), root)
    }

    // The described repository given to a thread the tier starts, for a stand-in on that thread to call first.
    fn sharing(&self) -> impl Fn() + Send + Sync {
        self.told.as_ref().unwrap().sharing()
    }

    // the checkout one directory down, so the side trees made beside it stay inside the scratch directory
    fn place(tag: &str) -> (karo_os::tempdir::TempDir, PathBuf) {
        let dir = karo_os::tempdir::TempDir::new(tag);
        let root = dir.join("clone");
        std::fs::create_dir_all(&root).unwrap();
        (dir, root)
    }

    fn made(
        told: Option<karo_gate_task_tree::told::Told>,
        dir: Option<karo_os::tempdir::TempDir>,
        root: PathBuf,
    ) -> Self {
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "user.email", "t@t"]);
        git(&root, &["config", "user.name", "t"]);
        commit(&root, "a.txt", "a\n");
        for r in [STAGING, DEVELOP, MAIN] {
            git(&root, &["update-ref", r, "HEAD"]);
        }
        karo_gate_core::ci::layout_world::coordinator_tree(&root);
        let common = root.join(".git");
        Self {
            told,
            _dir: dir,
            root,
            common,
        }
    }

    // The repair `id` answered, as its builder's end answers it: the tier takes snapshots again.
    fn answered(&self, id: &str) {
        let log = self.common.join(karo_text::names::POOL_LOG);
        let had = std::fs::read_to_string(&log).unwrap_or_default();
        let done = serde_json::json!({"event": "done", "repair_of": id});
        std::fs::write(&log, format!("{had}{done}\n")).unwrap();
    }

    // The pool's `check` tree, the tier's: `<checkout>/.worktrees/check`.
    fn check_tree(&self) -> PathBuf {
        karo_text::layout::Layout::from_common(&self.common).role_tree("check")
    }

    // A hand-in's stand-in: a commit on `staging`'s tip, `staging` moved to it.
    fn hand_in(&self, file: &str) -> String {
        let side = self.root.with_file_name("hand");
        if !side.is_dir() {
            git(
                &self.root,
                &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
            );
        }
        git(&side, &["checkout", "-q", "--detach", STAGING]);
        karo_gate_core::ci::fixtures::put(&side, file, "x\n");
        git(&side, &["add", file]);
        // a subject of its own: a commit of main's with the same second and subject would read as its copy
        let subject = format!("a hand-in of {file}");
        git(&side, &["commit", "-qm", &subject]);
        let sha = git(&side, &["rev-parse", "HEAD"]);
        git(&self.root, &["update-ref", STAGING, &sha]);
        sha
    }

    fn tip(&self, r: &str) -> String {
        git(&self.root, &["rev-parse", r])
    }
}

// A make stand-in: each target's exit from `codes` (0 where unnamed), its call recorded and a line written to the attempt file.
struct Make {
    codes: Vec<(&'static str, i32)>,
    calls: RefCell<Vec<(PathBuf, String)>>,
}

impl Make {
    fn run(&self, tree: &Path, target: &str, attempt: &Path) -> i32 {
        self.calls
            .borrow_mut()
            .push((tree.to_path_buf(), target.to_owned()));
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        text.push_str("ran ");
        text.push_str(target);
        text.push('\n');
        std::fs::write(attempt, text).unwrap();
        self.codes
            .iter()
            .find(|(t, _)| *t == target)
            .map_or(0, |(_, c)| *c)
    }
}

// The tools' refresh stand-in: a line a call, under the clone's common directory.
fn refreshed(common: &Path) {
    let file = common.join("t71-refreshed");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    std::fs::write(file, format!("{text}refreshed\n")).unwrap();
}

// How many times the tier started the tools' refresh.
fn refreshes(w: &World) -> usize {
    std::fs::read_to_string(w.common.join("t71-refreshed"))
        .unwrap_or_default()
        .lines()
        .count()
}

// The tier's tree at `commit`, standing as the pool brings it ([`tree`]): made at the first ask where the pool makes it, and brought at every
// other, what a run left in it gone. The pool itself reads its registry, its settings and every tree's lines for that, an eighth of these tests'
// time (S2421), so it is asked only for its own words of a commit the tree cannot be brought to.
fn brought(common: &Path, commit: &str) -> Result<PathBuf, String> {
    let root = common.parent().unwrap();
    let at = root.join(karo_text::layout::WORKTREES).join("check");
    let asked = |dir: &Path, words: &[&str]| crate::git::git(dir, words).is_some();
    let stands = |wanted: &&str| {
        if at.is_dir() {
            return asked(&at, &["checkout", "-q", "-f", "--detach", wanted])
                && asked(&at, &["clean", "-fdq"]);
        }
        let to = at.to_string_lossy();
        asked(root, &["worktree", "add", "-q", "--detach", &to, wanted])
    };
    // asked of no commit, the pool takes `staging`'s tip, or where that is gone the checkout's
    let of_none = [STAGING, "refs/heads/main"];
    let wanted = [commit];
    let wanted = if commit.is_empty() {
        &of_none[..]
    } else {
        &wanted
    };
    if wanted.iter().any(stands) {
        return Ok(at);
    }
    tree(common, commit)
}

// The lane's rows as the log under `common` stands, held by nobody but this thread's last reading, and [`let_go`]'s question of them.
fn watched(common: &Path) -> Weak<karo_lane::lane_log::tail::Rows> {
    crate::tier::line(common, "rebuilt", &serde_json::json!({"ok": false})).unwrap();
    Arc::downgrade(&crate::log::read(common))
}

// Whether no reader holds `rows` any more: a line is added and the log read again, which lets this thread's last reading go.
fn let_go(common: &Path, rows: &Weak<karo_lane::lane_log::tail::Rows>) -> bool {
    crate::tier::line(common, "rebuilt", &serde_json::json!({"ok": false})).unwrap();
    drop(crate::log::read(common));
    rows.strong_count() == 0
}

// The commit `develop` was moved to: its tip, since the promotion makes no tick commit on it.
fn develop_at(w: &World) -> String {
    w.tip(DEVELOP)
}

// `staging`'s tip: no merge of a promotion's tick commit lands on it.
fn staging_at(w: &World) -> String {
    w.tip(STAGING)
}

fn checks() -> Vec<String> {
    vec!["rust-test".to_owned(), "hooks-test".to_owned()]
}

fn events(w: &World) -> Vec<String> {
    lines(&w.common)
        .iter()
        .map(|l| l["event"].as_str().unwrap_or_default().to_owned())
        .collect()
}

// The direct route's push, refused in these tests.
fn no_push(_: &Path, _: &str) -> Result<(), String> {
    Err("no push in this test".to_owned())
}

// The mirror's refresh, a no-op in these tests.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the Tier's mirror returns a Result"
)]
fn no_mirror(_: &Path) -> Result<(), String> {
    Ok(())
}

// A runner environment that names nothing.
fn no_env(_: &str) -> Option<String> {
    None
}

#[test]
fn the_empty_environment_names_nothing() {
    assert_eq!(no_env("PATH"), None);
}

#[test]
fn the_stand_ins_refuse_the_push_and_pass_the_mirror_and_the_lane_s_io_error_names_its_file() {
    assert_eq!(
        no_push(Path::new("/t"), "abc"),
        Err("no push in this test".to_owned())
    );
    assert_eq!(no_mirror(Path::new("/t")), Ok(()));
    let r: std::io::Result<()> = Err(std::io::Error::other("full"));
    assert_eq!(
        crate::tier::at(Path::new("/c/a.log"), r),
        Err("lane: /c/a.log: full".to_owned())
    );
    // the file a gate clones, said the same way (each type `at` is used with)
    let f: std::io::Result<std::fs::File> = Err(std::io::Error::other("gone"));
    assert_eq!(
        crate::tier::at(Path::new("/c/a.log"), f).err(),
        Some("lane: /c/a.log: gone".to_owned())
    );
}

// The tier's tree is the pool's `check` tree under the checkout's `.worktrees/`, asked from the coordinator's tree.
#[test]
fn the_production_tree_is_the_pool_s_check_tree() {
    let w = World::new("check-tree-layout");
    let made = tree(&w.common, "").unwrap();
    assert_eq!(made, w.check_tree());
    assert!(made.join(".git").is_file(), "{}", made.display());
    assert_eq!(
        karo_text::layout::common_dir(&made),
        Some(w.common.canonicalize().unwrap())
    );
    // asked again of a commit, what a run left in it gone; and [`brought`] as the pool itself does it, a commit it does not know
    // refused by both
    let (a, b) = (w.hand_in("a.txt"), w.hand_in("b.txt"));
    for asked in [tree, brought] {
        for (at, held) in [(b.as_str(), true), (a.as_str(), false), ("", true)] {
            std::fs::write(made.join("left.txt"), "left\n").unwrap();
            std::fs::write(made.join("a.txt"), "changed\n").unwrap();
            assert_eq!(asked(&w.common, at), Ok(made.clone()));
            assert_eq!(made.join("b.txt").exists(), held, "{at}");
            assert!(git(&made, &["status", "--porcelain"]).is_empty());
        }
        let e = asked(&w.common, "0123456").unwrap_err();
        assert!(e.contains("could not be brought to 0123456"), "{e}");
    }
}

fn one_step(w: &World, m: &Make, wait_s: f64, now: f64, seen: &mut Option<Seen>) -> bool {
    let checks = checks();
    let clock = move || now;
    let t = |c: &str| brought(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| m.run(tree, target, attempt);
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s,
        checks: &checks,
        tree: &t,
        make: &make,
        together: None,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, seen).unwrap()
}

// Would catch: a step that holds the log's rows through a check of minutes, so that the runner's memory cannot be given back meanwhile.
#[test]
fn a_step_holds_no_rows_of_the_log_through_its_checks() {
    let w = World::new("check-holds-none");
    w.hand_in("b.txt");
    let rows = watched(&w.common);
    let seen_gone = RefCell::new(Vec::new());
    let make = |_: &Path, _: &str, _: &Path| {
        seen_gone.borrow_mut().push(let_go(&w.common, &rows));
        0
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &["rust-test".to_owned()],
        tree: &|c: &str| brought(&w.common, c),
        make: &make,
        together: None,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    assert!(step(&tier, &mut None).unwrap());
    assert_eq!(*seen_gone.borrow(), [true]);
}

#[test]
fn a_green_snapshot_moves_develop_and_owes_no_line() {
    let w = World::new("check-green");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    // nothing between develop and staging: nothing run, nothing written
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert!(m.calls.borrow().is_empty());
    assert!(lines(&w.common).is_empty());
    // no promotion has ticked anything: `develop` and `staging` stand at their own tips
    assert_eq!(develop_at(&w), w.tip(DEVELOP));
    assert_eq!(staging_at(&w), w.tip(STAGING));
    let check_tree = w.check_tree();
    assert!(check_tree.is_dir());
    let before = w.tip(DEVELOP);
    let s = w.hand_in("b.txt");
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), s);
    assert_eq!(events(&w), ["snapshot", "run", "moved"]);
    // the move started the tools' refresh, once
    assert_eq!(refreshes(&w), 1);
    let own = lines(&w.common);
    assert!(own.iter().all(|l| l["tier"] == TIER));
    assert_eq!(own[0]["id"], "check-1");
    assert_eq!(own[0]["snapshot"], s.as_str());
    assert_eq!(own[0]["develop"], before.as_str());
    assert_eq!(own[0]["changes"], serde_json::json!([s]));
    assert_eq!(own[1]["code"], 0);
    assert_eq!(own[2]["from"], before.as_str());
    // each check run in the tier's tree at the snapshot, its output the attempt's one file
    let calls = m.calls.borrow();
    let targets: Vec<&str> = calls.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(targets, ["rust-test", "hooks-test"]);
    assert!(calls.iter().all(|(t, _)| t == &check_tree));
    assert_eq!(git(&check_tree, &["rev-parse", "HEAD"]), s);
    let attempt = own[1]["attempt"].as_str().unwrap();
    assert!(attempt.ends_with("karo-lane/attempts/check-1.log"));
    assert_eq!(
        std::fs::read_to_string(attempt).unwrap(),
        "ran rust-test\nran hooks-test\n"
    );
    drop(calls);
    // develop at staging again: nothing more
    assert!(!one_step(&w, &m, 0.0, 100.0, &mut seen));
    assert_eq!(lines(&w.common).len(), 3);
    assert_eq!(refreshes(&w), 1);
}

#[test]
fn a_new_tip_waits_its_seconds_before_it_is_frozen() {
    let w = World::new("check-wait");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    let mut seen = None;
    let s = w.hand_in("b.txt");
    assert!(!one_step(&w, &m, 60.0, 100.0, &mut seen));
    assert_eq!(
        seen,
        Some(Seen {
            tip: s.clone(),
            since: 100.0
        })
    );
    assert!(!one_step(&w, &m, 60.0, 159.0, &mut seen));
    assert!(lines(&w.common).is_empty());
    // a second hand-in restarts the clock
    let s2 = w.hand_in("c.txt");
    assert!(!one_step(&w, &m, 60.0, 161.0, &mut seen));
    assert_eq!(seen.as_ref().unwrap().tip, s2);
    assert!(one_step(&w, &m, 60.0, 221.0, &mut seen));
    assert_eq!(w.tip(DEVELOP), s2);
}

#[test]
fn main_is_taken_into_staging_before_the_snapshot() {
    let w = World::new("check-main");
    let m = Make {
        codes: Vec::new(),
        calls: RefCell::new(Vec::new()),
    };
    commit(&w.root, "m.txt", "main\n");
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    let main = w.tip(MAIN);
    let mut seen = None;
    assert!(one_step(&w, &m, 0.0, 100.0, &mut seen));
    let develop = w.tip(DEVELOP);
    assert_eq!(develop, w.tip(STAGING));
    assert_eq!(
        git(&w.root, &["merge-base", "--is-ancestor", &main, &develop]),
        ""
    );
    let all: Vec<Value> = crate::log::read(&w.common).to_vec();
    assert!(all.iter().any(|l| l["event"] == "take-main"));
}

#[test]
fn a_missing_branch_or_a_tree_that_cannot_be_brought_is_an_error() {
    let w = World::new("check-errors");
    let m = Make {
        codes: vec![("hooks-test", 0)],
        calls: RefCell::new(Vec::new()),
    };
    let checks = checks();
    let clock = || 0.0;
    let make = |tree: &Path, target: &str, attempt: &Path| m.run(tree, target, attempt);
    let refused = |_: &str| Err::<PathBuf, String>("no tree".to_owned());
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &refused,
        make: &make,
        together: None,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    assert_eq!(step(&tier, &mut None), Err("no tree".to_owned()));
    git(&w.root, &["update-ref", "-d", DEVELOP]);
    let real = |c: &str| brought(&w.common, c);
    let tier = Tier {
        tree: &real,
        ..tier
    };
    let e = step(&tier, &mut None).unwrap_err();
    assert!(e.contains("refs/heads/develop names no commit"), "{e}");
    // main that cannot be taken: origin/main gone
    git(&w.root, &["update-ref", DEVELOP, "HEAD"]);
    git(&w.root, &["update-ref", "-d", MAIN]);
    let e = step(&tier, &mut None).unwrap_err();
    let took = "the correctness tier could not take main";
    assert!(e.starts_with(took), "{e}");
    // main back and a change to run: the clock and the stand-in make asked, each target's exit read from its codes
    git(&w.root, &["update-ref", MAIN, "HEAD"]);
    w.hand_in("b.txt");
    assert_eq!(step(&tier, &mut None), Ok(true));
    assert_eq!(m.calls.borrow().len(), 2);
    // a pool that refuses the production tree - its coordinator's tree named but never made: its words the error
    let nowhere = w.root.with_file_name("nowhere");
    std::fs::create_dir_all(nowhere.join(".git")).unwrap();
    karo_gate_core::ci::layout_world::coordinator_of(&nowhere);
    assert!(tree(&nowhere.join(".git"), "").is_err());
}

#[test]
fn the_production_make_runs_the_goal_first_and_appends_its_output() {
    let w = World::new("check-make");
    std::fs::write(
        w.root.join("Makefile"),
        "check-tier:\n\t@:\nok:\n\t@echo fine\nbad:\n\t@echo broke >&2; exit 3\n",
    )
    .unwrap();
    let attempt = w.root.join("attempt.log");
    assert_eq!(super::make(&w.root, "ok", &attempt), 0);
    assert_eq!(super::make(&w.root, "bad", &attempt), 2);
    assert_eq!(
        std::fs::read_to_string(&attempt).unwrap(),
        "== make check-tier ok ==\nfine\n== make check-tier bad ==\nbroke\nmake: *** [Makefile:6: bad] Error 3\n"
    );
    assert_eq!(super::make(&w.root, "ok", &w.root.join("no/such/file")), -1);
}

// Would catch: a check that died with the external drive read as red, the dead run's words read with the second's, or a check's own red run
// twice.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn a_check_the_drive_went_away_under_is_made_again_on_the_laptop() {
    let w = karo_os::testkit::knobs::outside("check-make-drive", "check");
    karo_text::env::set("KARO_BUILDER_CACHE", &w.caches);
    let marker = w.marker.display();
    let recipe = format!(
        "check-tier:\n\t@:\nown:\n\t@echo own; exit 3\ndies:\n\t@if [ -e {marker} ]; then rm {marker}; echo dead; exit 3; fi; echo fine\n"
    );
    std::fs::write(w.tree.join("Makefile"), recipe).unwrap();
    let attempt = w.caches.join("attempt.log");
    std::fs::write(&attempt, "").unwrap();
    assert_eq!(super::make(&w.tree, "own", &attempt), 2);
    assert!(w.cache.is_symlink());
    assert_eq!(super::make(&w.tree, "dies", &attempt), 0);
    assert!(!w.cache.is_symlink());
    let said = std::fs::read_to_string(&attempt).unwrap();
    let held = said.contains("now, empty") && said.contains("own\n");
    assert!(held, "{said}");
    let held_2 = said.contains("went away under this run") && !said.contains("dead\n");
    assert!(held_2, "{said}");
    let held_3 = said.ends_with("== make check-tier dies ==\nfine\n");
    assert!(held_3, "{said}");
    let lines = lines(&w.repo.common);
    let lost: Vec<_> = lines
        .iter()
        .filter(|l| l["event"] == super::DRIVE_LOST)
        .collect();
    assert_eq!((lost.len(), &lost[0]["target"]), (1, &Value::from("dies")));
}

// Would catch the second tree's first build in the compiler place kept for what promotion waits on.
#[test]
fn a_build_nothing_waits_for_takes_no_critical_place() {
    let w = World::new("check-make-apart");
    let recipe = "check-tier:\n\t@:\nok:\n\t@echo place=$$KARO_BUILD_CRITICAL\n";
    std::fs::write(w.root.join("Makefile"), recipe).unwrap();
    let (kept, apart) = (w.root.join("kept.log"), w.root.join("apart.log"));
    assert_eq!(super::make(&w.root, "ok", &kept), 0);
    assert_eq!(super::make_apart(&w.root, "ok", &apart), 0);
    let read = |p: &Path| std::fs::read_to_string(p).unwrap();
    assert!(read(&kept).ends_with("place=1\n"));
    assert!(read(&apart).ends_with("place=\n"));
}

// The goal `target` runs, its variables left out: a suite or crate asked by name is red as the whole run is.
fn named(target: &str) -> &str {
    target.split_whitespace().next().unwrap_or_default()
}

// A make stand-in: `rust-test` red (2) wherever the tree holds one of `bad`, each run's HEAD and the bad files it held recorded;
// a red run with `crate` set writes a red `test` Phase line naming that crate in the clone's event log.
struct ByFile {
    bad: Vec<&'static str>,
    phase: Option<(&'static str, PathBuf)>,
    runs: RefCell<Vec<(String, Vec<&'static str>)>>,
}

impl ByFile {
    fn new(bad: &[&'static str]) -> Self {
        Self {
            bad: bad.to_vec(),
            phase: None,
            runs: RefCell::new(Vec::new()),
        }
    }

    fn run(&self, tree: &Path, target: &str, attempt: &Path) -> i32 {
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        text.push_str("ran ");
        text.push_str(target);
        text.push('\n');
        std::fs::write(attempt, text).unwrap();
        // one crate asked fresh is red as the whole run is, and no run of the snapshot or a prefix
        if target.starts_with("rust-test CRATE=") {
            return 2 * i32::from(self.bad.iter().any(|f| tree.join(f).exists()));
        }
        if target != "rust-test" {
            return 0;
        }
        let held: Vec<&'static str> = self
            .bad
            .iter()
            .copied()
            .filter(|f| tree.join(f).exists())
            .collect();
        self.runs
            .borrow_mut()
            .push((git(tree, &["rev-parse", "HEAD"]), held.clone()));
        if held.is_empty() {
            return 0;
        }
        if let Some((krate, common)) = &self.phase {
            let at =
                karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
            let dir = common.join("karo-events");
            std::fs::create_dir_all(&dir).unwrap();
            let line = serde_json::json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
                "clone": tree.to_string_lossy(), "crates": [krate]});
            std::fs::write(dir.join("_unassigned.jsonl"), format!("{line}\n")).unwrap();
        }
        2
    }
}

fn step_by(w: &World, m: &ByFile, seen: &mut Option<Seen>) -> bool {
    tried(w, m, seen).unwrap()
}

fn tried(w: &World, m: &ByFile, seen: &mut Option<Seen>) -> Result<bool, String> {
    let checks = checks();
    let clock = || 100.0;
    let t = |c: &str| brought(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| m.run(tree, target, attempt);
    let tier = Tier {
        common: &w.common,
        now: &clock,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        together: None,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    step(&tier, seen)
}

fn of(w: &World, event: &str) -> Vec<Value> {
    crate::log::read(&w.common)
        .to_vec()
        .into_iter()
        .filter(|l| l["event"] == event)
        .collect()
}

// Whether `rev` holds `file`.
fn holds(w: &World, rev: &str, file: &str) -> bool {
    karo_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&w.root)
            .args(["cat-file", "-e", &format!("{rev}:{file}")]),
    )
    .unwrap()
    .status
    .success()
}

mod again;
mod asked;
mod beside;
mod busy_day;
mod closes;
mod copies;
mod develop_held;
mod direct;
mod e2e;
mod edges;
mod first;
mod git_tests;
mod leftover;
mod look;
mod loose;
mod order;
mod promoted;
mod records;
mod reported;
mod rest;
mod reverts;
mod ruled;
mod skipped;
mod taken;
mod timed;
mod together;
mod untested;
mod watched;
mod whole;

// Would catch: a check named by an id used before, where a runner's rows lack the log's old snapshots and a count of the rest falls short.
#[test]
fn the_next_snapshot_is_numbered_past_the_last() {
    let line = |event: &str, id: &str| serde_json::json!({"event": event, "id": id});
    let own = [
        line("snapshot", "check-9"),
        line("snapshot", "check-10"),
        line("run", "check-12"),
        line("snapshot", "check-fix-abc"),
    ];
    assert_eq!(super::next(&own.iter().collect::<Vec<_>>()), 11);
    assert_eq!(super::next(&[]), 1);
}
