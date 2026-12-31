// `make builder-brief` on a described repository (`task_tree/src/told.rs`) and its pool: each sizing refusal before any tree is taken, the block of each kind with
// its marker and its STOP POINT line, shorter than the prefix guard's block, and the pool's refusals passed on.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{git, put};
use karo_lane_facts::{builder_brief::parse, builder_brief::Marker};
use karo_queue::builder_queue::repairs::Repair;
use karo_text::builder_pool;

use super::{run, task_line};
use crate::builder_tree::Env;
use crate::tests::root_of;
use crate::told::{layout_world, Told};
use crate::world::common_of;

const TASKS: &str = "# Tasks\n\n- [ ] T01 the reader misreads a quoted path\n      research: rendering\n- [ ] T02 holds: a guard refuses a hand dispatch, printing the command\n- [ ] T03 the second open one\n- [ ] T04 the third open one\n- [x] T09 done\n";

// The criterion a builder picks its work's shape by, and the coordinator's optional hint (SWEEP=1).
const SHAPE: &str = "SHAPE: one edit in many places (a rename, a moved path): one search for every site, every edit, one check run; a bug or new behavior: its tests with the code, as you go; both: settle the uncertain part, then sweep.\n";
const HINT: &str = "Hint: this task reads as a sweep (the code may overrule it).\n";

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn env(dir: &Path) -> Env {
    Env {
        cache: dir.join("cache"),
        cap: 1,
        builders: 3,
        lights: 0,
        now: "2026-11-26T12:00:00Z".to_owned(),
        lock_tries: 1,
        discard: String::new(),
        reason: String::new(),
        sampler: Vec::new(),
        lane_tree: String::new(),
        apply: Vec::new(),
        staged: false,
        land: Vec::new(),
        beside: Vec::new(),
        limit: Vec::new(),
        knobs: String::new(),
        sched: String::new(),
        built: String::new(),
        waits: String::new(),
        repair_hand: String::new(),
        lane_agent: false,
        session: String::new(),
        config: dir.join("config"),
        holder_ok: String::new(),
        close_out: false,
        release_ok: String::new(),
        tools: dir.join("tools"),
        cgroup: dir.join("cgroup"),
        proc: dir.join("proc"),
    }
}

// The fixture's checkout with a Makefile of two targets and three tasks of feature 9001, in the develop branch layout, described and
// not made: answers the coordinator's tree, a pool tree `.worktrees/<role>` beside it.
fn world(tag: &str) -> (Told, PathBuf) {
    let (dir, root) = layout_world(tag);
    filled(&root);
    (dir, root)
}

// The files of [`world`], committed in `root`.
fn filled(root: &Path) {
    put(
        root,
        "Makefile",
        "X := 1\nbuilder-tree:\n\t@echo\nland: export A = 1\nland:\n",
    );
    task_files(&root.join("specs/open/features/9001-x"), TASKS);
    put(
        root,
        "specs/open/features/9001-x/tasks-done.md",
        "- [x] T08 archived\n",
    );
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the fixture"]);
    karo_gate_task_tree::world::develops(root);
}

fn pool_of(root: &Path) -> Vec<builder_pool::Tree> {
    builder_pool::read(&common_of(root))
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.sized_first.
// Asserts BUILDER_BRIEF_FROM_TOOLING.mechanism_split.
#[test]
fn a_brief_is_sized_before_any_tree_is_taken() {
    let (dir, root) = world("brief-sizing");
    let e = env(&dir);
    let ask = |a: &[&str]| run(&words(a), &root, &e, "");
    for a in [
        &[][..],
        &["T01"],
        &["T01", "9001"],
        &["", "9001", "fix"],
        &["T01", "", "fix"],
    ] {
        let r = ask(a);
        assert_eq!(r.code, 2);
        assert!(r.stderr.starts_with("usage: make builder-brief T=<task(s)> F=<feature> KIND=fix|measurement|build-half|closing-half"), "{}", r.stderr);
    }
    for (a, said) in [
        (&["T01", "9001", "mechanism-build"][..], "KIND=mechanism-build is none of fix, measurement, build-half, closing-half, fixup\nusage: "),
        (&["T01", "9001", "fix", "0"], "JOBS is a count from 1 to 3\nusage: "),
        (&["T01", "9001", "fix", "many"], "JOBS is a count from 1 to 3\n"),
        (&["T01", "9001", "fix", "4"], "JOBS=4: a brief holds at most 3 jobs"),
        (&["T01", "9001", "fix", "4"], "  make builder-brief T=T01 F=9001 KIND=fix JOBS=3\n  make builder-brief T=T01 F=9001 KIND=fix JOBS=1   (after the first reports"),
        (&["T01", "9001", "measurement"], "sized by the THINGS MEASURED as well as its jobs"),
        (&["T01", "9001", "measurement", "1", "some"], "  make builder-brief T=T01 F=9001 KIND=measurement MEASURES=<n>   (at most 6)\n"),
        (&["T01", "9001", "measurement", "", "15"], "MEASURES=15: a measurement brief measures at most 6 things (a GUESS knob"),
        (&["T01", "9001", "measurement", "", "15"], "  make builder-brief T=T01 F=9001 KIND=measurement MEASURES=6\n  make builder-brief T=T01 F=9001 KIND=measurement MEASURES=9   (the rest"),
        (&["T01", "9999", "fix"], "no feature 9999 in this tree ("),
        (&["T07", "9001", "fix"], "specs/open/features/9001-x/tasks.md has no task T07 (make task-add F=9001 KIND=<kind>/<domain> TITLE=\"...\" files one)\n"),
        // a bundle is sized as one brief: each task's line read, a mechanism among them still two builders
        (&["T01,T07", "9001", "fix"], "tasks.md has no task T07 ("),
        (&["T01 T02", "9001-x", "fix"], "T02's line names a new mechanism (\"a guard refuses\"), which is TWO builders from the start"),
        (&["T01,T02", "9001", "fix"], "  make builder-brief T=T01,T02 F=9001 KIND=build-half   (builds"),
        (&["T01,T09", "9001", "measurement", "", "7"], "  make builder-brief T=T01,T09 F=9001 KIND=measurement MEASURES=6\n"),
    ] {
        let r = ask(a);
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{a:?}");
        assert!(r.stderr.starts_with("builder-brief: refused - ") && r.stderr.contains(said), "{}", r.stderr);
        // a size or a mechanism is one no time clears, told by its first line, as the runner reads it; a feature or a task not
        // there yet can clear by itself
        let first = r.stderr.lines().next().unwrap();
        let clears = ["is none of", "no feature 9999", "has no task T07"].iter().any(|w| first.contains(w));
        assert_eq!(karo_lane_facts::builder_brief::stands(first), !clears, "{first}");
    }
    // a mechanism briefed as one fix: two builders, named; the build half, and the fix on its escape, are sized
    let one = ask(&["T02", "9001", "fix"]);
    assert_eq!(one.code, 2);
    assert!(one.stderr.contains("T02's line names a new mechanism (\"a guard refuses\"), which is TWO builders from the start"), "{}", one.stderr);
    assert!(one.stderr.contains("  make builder-brief T=T02 F=9001 KIND=build-half   (builds and tests, ends at a handoff)\n  make builder-brief T=T02 F=9001 KIND=closing-half   (after it reports"), "{}", one.stderr);
    assert!(one
        .stderr
        .contains("SIZING_OK=\"<reason, two words or more>\""));
    assert_eq!(
        run(&words(&["T02", "9001", "fix"]), &root, &e, "short").code,
        2
    );
    // nothing above took a tree
    assert!(pool_of(&root).is_empty());
    let outside = dir.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let lost = run(&words(&["T01", "9001", "fix"]), &outside, &e, "");
    assert_eq!(
        (lost.code, lost.stderr.as_str()),
        (2, "builder-brief: not in a git repository\n")
    );
    let escaped = run(
        &words(&["T02", "9001", "fix"]),
        &root,
        &e,
        "the line names the guard it repairs",
    );
    assert_eq!(escaped.code, 0, "{}", escaped.stderr);
    assert!(escaped
        .stderr
        .contains("briefed as one fix on SIZING_OK: the line names the guard it repairs\n"),);
    // the pool's own refusal is this command's: the cap of one is held by T02
    let full = ask(&["T01", "9001", "fix"]);
    assert_eq!((full.code, full.stdout.as_str()), (2, ""));
    assert!(full.stderr.contains("the pool is at its cap of 1"),);
}

// A block's length as a real brief's would be: the fixture's tree, feature and task read as a real pool tree's path, feature
// directory and task id, each longer than the fixture's, or a real brief could pass the cap while the fixture's counted under it.
// The fixture's checkout reads as the real one, `/karo`, whose pool trees are `/karo/.worktrees/<role>` as the fixture's are,
// and the rest of its temp directory as the same: its paths under `TempDir`'s own subdirectory are longer than a real tree's, which
// is not what the cap is about. A brief again's line of its own is left out: it stands second, so what it repeats of the brief
// before is the rest alone.
fn real_length(out: &str, dir: &Path) -> usize {
    let own = |l: &&str| !l.starts_with("GO ON FROM IT: ");
    let out: String = out.split_inclusive('\n').filter(own).collect();
    out.replace(&*root_of(dir).to_string_lossy(), "/karo")
        .replace(&*dir.to_string_lossy(), "/karo")
        .replace("9001-x", "462-efficiency-backlog")
        // the scratch prefix names the feature too: a real one's id is three digits to the fixture's four
        .replace("9001-t01-", "462-t600-")
        .replace("T01", "T600")
        .replace("t01-", "t600-")
        .chars()
        .count()
}

// One kind's block asked of [`run`], with what every kind's block holds checked: under the cap, its STOP POINT line, no
// consult, and its hand-in after what its stop point ends at.
fn checked(dir: &Path, root: &Path, e: &Env, a: &[&str]) -> karo_gate_core::Reply {
    let r = run(&words(a), root, e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    // the dispatch names the builder's defined agent, which omits the root CLAUDE.md
    assert!(r.stderr.contains("builder-brief: dispatch it as subagent_type \"builder\" (.claude/agents/builder.md: no root CLAUDE.md loaded), no model\n"), "{}", r.stderr);
    // shorter than the block `agent-prefix-hooks` refuses a repeat of (its `SHARED`, 2,000 characters), counted as a real brief
    let n = real_length(&r.stdout, dir);
    assert!(n < 2000, "{n}");
    // a builder reads the rules every builder holds and its own kind's part, not the session's whole rules file
    // a measurement has none of its own
    let own = if a[2] == "measurement" {
        ". Scratch".to_owned()
    } else {
        format!(", {}.md", a[2])
    };
    let read = format!("\nRead first: docs/instructions/builder/common.md{own}");
    assert!(r.stdout.contains(&read), "{}", r.stdout);
    // `context_cap_hooks/split.rs` knows a code builder by this line
    assert!(r.stdout.lines().any(|l| l.starts_with("STOP POINT (")),);
    // no consult, and no coverage-as-you-go line (coverage is the landing tier's)
    assert!(r.stdout.contains("\nMake no advisor call.\n"));
    assert!(!r.stdout.contains("as if coverage ran"));
    // every kind hands in itself, through `make builder-done` alone, after what its stop point ends at
    let end = "final message its 3-line headline. Never land, push or rewrite history.\n";
    assert!(r.stdout.ends_with(end), "{}", r.stdout);
    let after = match a[2] {
        "build-half" => "the handoff written",
        "measurement" => "the record and checklist written",
        _ => "review CLEAR",
    };
    let line = format!(
        "HAND IN last, {after}, your one commit: `make builder-done T={} F=9001 MSG=",
        a[0]
    );
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    r
}

// The hand-in line: the builder that has the context answers a refusal. Would catch a claims refusal named again, which no hand-in
// makes.
const HAND_IN: &str = "HAND IN last, review CLEAR, your one commit: `make builder-done T=T01 F=9001 MSG=\"<subject>\"` [GUARD=\"<why>\"]. A conflict: resolve, `git add`, rerun; a refusal: answer, rerun.\n";

// Asserts BUILDER_BRIEF_FROM_TOOLING.block_short.
#[test]
fn each_kind_s_block_opens_with_its_marker_and_stays_short() {
    // Asserts TESTS_WRITTEN_WITH_CODE.run_with_the_code.
    // Asserts TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first.
    // Asserts HISTORY_NEVER_REWRITTEN.rewrite_refused.
    let (dir, root) = world("brief-block");
    let e = env(&dir);
    let tree = root.with_file_name("b1");
    let handoff = common_of(&root).join("karo-handoffs/9001-T01-build.md");
    let ask = |a: &[&str]| checked(&dir, &root, &e, a);
    let hand_in = HAND_IN;
    let marker = |kind: &str, jobs: usize| Marker {
        feature: "9001".to_owned(),
        task: "T01".to_owned(),
        kind: kind.to_owned(),
        jobs,
        tree: tree.clone(),
    };
    let fix = ask(&["T01", "specs/open/features/9001-x/", "fix"]);
    assert!(fix.stderr.contains("is NEW and held by 9001 T01: COLD"),);
    assert_eq!(
        fix.stdout.lines().next(),
        Some(marker("fix", 1).line().as_str())
    );
    assert_eq!(parse(&fix.stdout), Some(marker("fix", 1)));
    let t = tree.display();
    for words in [
        "\nBlocks: none\n".to_owned(),
        format!("Tree (held for T01): {t} - `cd` there each command, work ONLY there, make/remove no worktree. `export SPECIFY_FEATURE=9001-x SPECIFY_FEATURE_DIRECTORY=specs/open/features/9001-x`\n"),
        "Read first: docs/instructions/builder/common.md, fix.md. Scratch: `/tmp/9001-t01-*`; builds, repo copies: `".to_owned(),
        // the block names the plan read, so a builder takes it without opening the rules file
        "Read plan sections by `make plan-section T=T01` only.\n".to_owned(),
        "STOP POINT (fix): the approach known, the plan section, `make decide`, the plan review it dispatches (no `make plan-delta`); beside it, the work as SHAPE says - its tests run with the code, first only for a bug you have not seen happen. Small change: fix.md. No claims step.\n".to_owned(),
        "CHECKS, first tier only: `make builder-checks CRATE=\"<the crates you changed>\"`; closing-checks, static, hooks-test, coverage: the landing tier's (a batch gate's coverage repair: `make crate-checks`). Long runs, repeat till done: `timeout 170 make ...`; review: `make wait-reply FORM=plan-review` once, last; no sleep, no turn end.\n".to_owned(),
        format!("{SHAPE}Make no advisor call.\n"),
        "FILE what you find and leave: `make task-add F=9001 TITLE=\"<what it is>\" DESCRIPTION=\"<to know a duplicate>\" DETAILS=\"<paths, figures>\"`.\n".to_owned(),
        // the full report to a file, the final message its three-line headline
        "REPORT to <git common dir>/karo-reports/9001-T01.md, form printed by green checks; final message its 3-line headline.".to_owned(),
        hand_in.to_owned(),
    ] {
        assert!(fix.stdout.contains(&words), "{words}\n{}", fix.stdout);
    }
    // Asserts DEFECTS_FIXED_WHERE_FOUND.factory_fault_to_factory: told in another project's tree alone
    assert!(!fix.stdout.contains("FACTORY=1"));
    karo_text::env::set("KARO_PROJECT_TREE", &tree);
    let other = ask(&["T01", "9001", "fix"]).stdout;
    assert!(other.contains("the same with `F=standalone FACTORY=1`"));
    karo_text::env::set("KARO_PROJECT_TREE", "");
    assert!(!fix.stdout.contains("ORDER:") && !fix.stdout.contains("LOADS"));
    assert!(!fix.stdout.contains("LIGHT TREE"));
    // the tree the task already holds, every option given
    let build = ask(&[
        "T01",
        "9001",
        "build-half",
        "3",
        "",
        "rust/guard rust/gate/crates/task",
        "9001 T02",
        "1",
    ]);
    assert!(build.stderr.contains("9001 T01 already holds it"),);
    assert_eq!(parse(&build.stdout), Some(marker("build-half", 3)));
    for words in [
        "\nBlocks: 9001 T02\n".to_owned(),
        "ORDER: the 3 jobs in order; short of room, finish one, stop, report the rest.\n"
            .to_owned(),
        "This task LOADS the machine: it runs ALONE in its batch, bounded.\n".to_owned(),
        format!(
            "STOP POINT (build half): build it with its tests; END by about 200k at a handoff, {}:",
            handoff.display()
        ),
        "No plan section, `make decide`, plan review or claims step.\n".to_owned(),
        "`make builder-checks CRATE=\"rust/guard rust/gate/crates/task\"`".to_owned(),
        SHAPE.to_owned(),
    ] {
        assert!(build.stdout.contains(&words), "{words}\n{}", build.stdout);
    }
}

#[test]
fn a_task_s_line_is_found_open_or_archived() {
    let all = "# Tasks\n- [ ] T1 one\n  - [x] T2 two\n- [ ] T10 ten\nT3 loose\n- [\n";
    assert_eq!(task_line(all, "T2").as_deref(), Some("  - [x] T2 two"));
    assert_eq!(task_line(all, "T10").as_deref(), Some("- [ ] T10 ten"));
    assert_eq!((task_line(all, "T3"), task_line(all, "T")), (None, None));
}

#[test]
fn a_feature_is_found_by_its_number_and_an_archived_task_by_its_line() {
    let (dir, root) = world("brief-feature");
    let e = env(&dir);
    // a file named like a feature, and a feature directory that is the number alone
    put(&root, "specs/open/features/9002-notes", "a file\n");
    task_files(
        &root.join("specs/open/features/9003"),
        "- [ ] T01 the only one\n",
    );
    karo_gate_task_tree::world::filed_on_develop(&root);
    let file = run(&words(&["T01", "9002", "fix"]), &root, &e, "");
    assert!(file.stderr.contains("no feature 9002 in this tree ("),);
    let bare = run(&words(&["T01", "9003", "fix"]), &root, &e, "");
    assert_eq!(bare.code, 0, "{}", bare.stderr);
    assert!(bare
        .stdout
        .contains("SPECIFY_FEATURE=9003 SPECIFY_FEATURE_DIRECTORY=specs/open/features/9003`"));
    // an archived task still has a line, but is ticked: refused before the pool is asked
    let done = run(&words(&["T08", "9001", "fix"]), &root, &e, "");
    assert!(
        done.stderr.contains("refused - T08 is ticked"),
        "{}",
        done.stderr
    );
    // the binary's verb
    let said = crate::builder_brief::cli(&[], &root);
    assert!(said.stderr.starts_with("usage: make builder-brief"));
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.bundle_whole.
#[test]
fn a_bundle_is_briefed_as_one_builder_on_the_tree_held_for_it() {
    let (dir, root) = world("brief-bundle");
    let mut e = env(&dir);
    e.cap = 2;
    let tree = root.with_file_name("b1");
    // spaces or commas between the tasks: the marker names them joined by commas, the pool holds the tree for both
    let both = run(&words(&["T01 T03", "9001", "build-half"]), &root, &e, "");
    assert_eq!(both.code, 0, "{}", both.stderr);
    let marker = parse(&both.stdout).unwrap();
    assert_eq!((marker.task.as_str(), &marker.tree), ("T01,T03", &tree));
    assert_eq!(pool_of(&root)[0].tasks, ["T01", "T03"]);
    let handoff = common_of(&root).join("karo-handoffs/9001-T01-T03-build.md");
    for words in [
        "Tree (held for T01,T03): ".to_owned(),
        // the feature too, so two features' builders of one task number never share a file
        "Scratch: `/tmp/9001-t01-*`; builds, repo copies: `".to_owned(),
        format!("END by about 200k at a handoff, {}:", handoff.display()),
    ] {
        assert!(both.stdout.contains(&words), "{words}\n{}", both.stdout);
    }
    // the bundle again, and one task of it alone, are handed the tree they hold
    for t in ["T03,T01", "T03"] {
        let again = run(&words(&[t, "9001", "closing-half"]), &root, &e, "");
        assert_eq!(again.code, 0, "{}", again.stderr);
        assert_eq!(parse(&again.stdout).map(|m| m.tree), Some(tree.clone()));
    }
    // a task the hold does not name, bundled with one it does: the pool would hand the held tree out, and the guard refuse its block
    let wider = run(&words(&["T01,T04", "9001", "fix"]), &root, &e, "");
    assert_eq!((wider.code, wider.stdout.as_str()), (2, ""));
    let said = format!("builder-brief: refused - {} is held by 9001 T01,T03, which does not hold T04: a bundle is one hold, taken whole. Brief what holds it, and T04 in a tree of its own:\n  make builder-brief T=T01,T03 F=9001 KIND=fix\n  make builder-brief T=T04 F=9001 KIND=fix\n", tree.display());
    assert_eq!(wider.stderr, said);
    assert_eq!(pool_of(&root).len(), 1);
}

// A TICKED TASK IS REFUSED before any tree is taken, open in tasks.md or archived, alone or in a bundle: its work has landed, so it
// is no work to brief. The refusal names the lane repair's route and the filing of new work.
#[test]
fn a_ticked_task_is_refused_before_any_tree_is_taken_naming_the_repair_route() {
    let (dir, root) = world("brief-ticked");
    let mut e = env(&dir);
    e.cap = 2;
    let said = |t: &str| {
        format!("builder-brief: refused - {t} is ticked: its work has landed, and a builder's tree for it would build beside that landing (470 T26). A lane repair is briefed for its entry: make builder-next prints its command whole, with REPAIR=<r<n>>. New work on a landed task is filed first: make task-add F=9001 KIND=<kind>/<domain> TITLE=\"...\", then brief that task\n")
    };
    for (t, ticked) in [
        ("T09", "T09"),
        ("T08", "T08"),
        ("T01,T09", "T09"),
        ("T08 T09", "T08, T09"),
    ] {
        let r = run(&words(&[t, "9001", "fix"]), &root, &e, "");
        assert_eq!((r.code, r.stdout.as_str(), r.stderr), (2, "", said(ticked)));
    }
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // an open task is briefed
    let open = run(&words(&["T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(open.code, 0, "{}", open.stderr);
}

// [`run`], a departure refusal answered as it asks: the escape naming the start and the pick, `e.sched` its reason, numbered,
// since one text serves one brief by hand. With no reason in `e` it is [`run`].
fn past(args: &[String], cwd: &Path, e: &Env, sizing_ok: &str) -> karo_gate_core::Reply {
    static ASKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let mut e = e.clone();
    let why = std::mem::take(&mut e.sched);
    let said = run(args, cwd, &e, sizing_ok);
    let form = said.stderr.split("SCHED_OK=\"").nth(1);
    let Some((names, _)) = form
        .and_then(|f| f.split_once(": <why"))
        .filter(|_| !why.is_empty())
    else {
        return said;
    };
    let n = ASKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    e.sched = format!("{names}: {why}, ask {n}");
    run(args, cwd, &e, sizing_ok)
}

// A task whose line's `(waits: ...)` clause names a task with an open box is refused before any tree is taken, naming the wait,
// `SCHED_OK` or none, the clause after its tags or ending its line; a bundle's own task is no wait, and once the box is ticked the
// task is briefed.
// Asserts BUILDER_SCHEDULING_POLICY.wait_never_passed.
#[test]
fn a_task_whose_wait_has_not_landed_is_refused_naming_the_wait() {
    let (dir, root) = world("brief-unlanded");
    let mut e = env(&dir);
    e.cap = 2;
    e.sched = "a test's pass of the pick".to_owned();
    let tasks = |t04: &str| {
        format!("# Tasks\n\n- [ ] T01 the reader\n- [{t04}] T04 the measurement\n- [ ] T05 [kind: local/tooling] step 1 (waits: T04 lands)\n- [ ] T06 (waits: T01, T04 land) both\n- [ ] T07 quotes its (waits: T04 lands) in prose\n")
    };
    task_files(&root.join("specs/open/features/9001-x"), tasks(" "));
    karo_gate_task_tree::world::filed_on_develop(&root);
    let said = |t: &str, on: &str| {
        format!("builder-brief: refused - {t} waits on {on}, which its line's (waits: ...) names and whose box is open: not landed yet (499 T41). Brief it once {on} lands; a wait that no longer holds is reworded out of its line first\n")
    };
    for (t, refused, on) in [
        ("T05", "T05", "T04"),
        ("T06", "T06", "T01, T04"),
        ("T04,T06", "T06", "T01"),
    ] {
        let r = past(&words(&[t, "9001", "fix"]), &root, &e, "");
        assert_eq!(
            (r.code, r.stdout.as_str(), r.stderr),
            (2, "", said(refused, on))
        );
    }
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // a bundle holding what its task waits on, and a clause quoted in the prose, wait on nothing
    let bundle = past(&words(&["T04,T05", "9001", "fix"]), &root, &e, "");
    assert_eq!(bundle.code, 0, "{}", bundle.stderr);
    let prose = past(&words(&["T07", "9001", "fix"]), &root, &e, "");
    assert_eq!(prose.code, 0, "{}", prose.stderr);
    // T04 landed, its box ticked: T05 is briefed
    task_files(&root.join("specs/open/features/9001-x"), tasks("x"));
    let landed = past(&words(&["T05", "9001", "fix"]), &root, &e, "");
    assert_eq!(landed.code, 0, "{}", landed.stderr);
}

// A task whose line waits until a UTC time still ahead is refused before any tree is taken, and briefed once it has come.
// Found 2026-12-21: 501 T24 and T40, their dates in prose, were each briefed and their builders stopped.
// Asserts BUILDER_SCHEDULING_POLICY.wait_never_passed.
#[test]
fn a_task_whose_time_has_not_come_is_refused_naming_the_time() {
    let (dir, root) = world("brief-untimely");
    let e = env(&dir);
    let tasks = |time: &str| format!("# Tasks\n\n- [ ] T01 (waits: {time}) the cap\n");
    task_files(
        &root.join("specs/open/features/9001-x"),
        tasks("2999-01-01T00:00Z"),
    );
    let brief = || run(&words(&["T01", "9001", "fix"]), &root, &e, "");
    let no = brief();
    assert_eq!((no.code, no.stdout.as_str()), (2, ""));
    let said = "builder-brief: refused - T01 waits until 2999-01-01T00:00:00Z, which its line's (waits: ...) names";
    assert!(no.stderr.starts_with(said), "{}", no.stderr);
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    task_files(
        &root.join("specs/open/features/9001-x"),
        tasks("2026-01-01T00:00Z"),
    );
    let come = brief();
    assert_eq!(come.code, 0, "{}", come.stderr);
}

// A piece of an overhaul whose trials run is refused before any tree is taken, past the date its line gives and past `SCHED_OK`, and the
// piece named as the trial is briefed. Found 2026-12-31: 13 pieces let go after a trial ten times too slow.
// Asserts BUILDER_SCHEDULING_POLICY.wait_never_passed.
#[test]
fn a_piece_of_an_overhaul_in_its_trials_is_refused_unless_it_is_the_trial() {
    let (dir, root) = world("brief-rollout");
    let mut e = env(&dir);
    e.sched = "a test's pass of the pick".to_owned();
    let d = root.join("specs/open/features/9001-x");
    task_files(&d, "# Tasks\n\n- [ ] T01 [shape: Overhaul, rollout] one (waits: 2026-01-01T00:00Z)\n- [ ] T02 [shape: Overhaul, rollout] two\n".to_owned());
    let spec = std::fs::read_to_string(d.join("spec.md")).unwrap_or_default();
    put(
        &root,
        "specs/open/features/9001-x/spec.md",
        &format!("{spec}\n**Shape**: Overhaul\n"),
    );
    put(
        &root,
        "specs/open/features/9001-x/shape.md",
        "**Phase**: trials\n**Trial**: T02\n",
    );
    karo_gate_task_tree::world::filed_on_develop(&root);
    let no = past(&words(&["T01", "9001", "fix"]), &root, &e, "");
    assert_eq!((no.code, no.stdout.as_str()), (2, ""));
    let said =
        "builder-brief: refused - T01 waits on the trials of its overhaul: 9001 is still in trials";
    assert!(no.stderr.starts_with(said), "{}", no.stderr);
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    let trial = past(&words(&["T02", "9001", "fix"]), &root, &e, "");
    assert_eq!(trial.code, 0, "{}", trial.stderr);
}

// A fix's block and a measurement's name their plan section and review, the hand-in waiting on them, and each its own steps.
#[test]
fn a_fix_s_and_a_measurement_s_block_name_their_steps_and_hand_in() {
    // Asserts TESTS_WRITTEN_WITH_CODE.run_with_the_code.
    // Asserts TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first.
    let (dir, root) = world("brief-tier");
    let e = env(&dir);
    let ask = |a: &[&str]| {
        let r = run(&words(a), &root, &e, "");
        assert_eq!(r.code, 0, "{}", r.stderr);
        let n = real_length(&r.stdout, &dir);
        assert!(n < 2000, "{n}");
        r.stdout
    };
    let fix = ask(&["T01", "9001", "fix"]);
    assert!(fix.contains("STOP POINT (fix): the approach known, the plan section, `make decide`, the plan review"), "{fix}");
    assert!(fix.contains("the work as SHAPE says - its tests run with the code, first only for a bug you have not seen happen"), "{fix}");
    let hand_in = fix.contains("HAND IN last, review CLEAR, your one commit: `make builder-done");
    assert!(hand_in, "{fix}");
    // the coordinator's sweep hint, given by SWEEP=1, follows the SHAPE line; the block stays under the cap with it
    let swept = super::hinted(&words(&["T01", "9001", "fix"]), &root, &e, "", true);
    assert_eq!(swept.code, 0, "{}", swept.stderr);
    assert!(
        swept
            .stdout
            .contains(&format!("\n{SHAPE}{HINT}Make no advisor")),
        "{}",
        swept.stdout
    );
    let n = real_length(&swept.stdout, &dir);
    assert!(n < 2000, "{n}");
    assert!(!fix.contains(HINT), "{fix}");
    let measured = ask(&["T01", "9001", "measurement", "1", "2"]);
    let lever = measured.contains("file each priced lever; then the plan section");
    assert!(lever, "{measured}");
    // a measurement changes no source, so it is given no SHAPE line, nor the hint
    assert!(!measured.contains("SHAPE:"), "{measured}");
    let hand_in =
        measured.contains("HAND IN last, the record and checklist written, your one commit");
    assert!(hand_in, "{measured}");
    // the measurement's HAND IN line names the account its hand-in refuses without; no other kind's does
    let account =
        " MSG: each task on `Completes: T<n>` or `Leaves open: T<n> -> T<filed>`. A conflict";
    assert!(measured.contains(account), "{measured}");
    assert!(!fix.contains("Completes:"), "{fix}");
}

// A check run is waited on in 170 s blocks, since a subagent's foreground call is moved to the background at 180 s, and a plan
// review by its reply; and a repair's fix block names the coverage repair's `make crate-checks` only where a red its REPAIR line
// names is coverage (the cap).
#[test]
fn the_checks_line_names_the_170_s_wait_and_a_repair_s_coverage_note_only_on_a_coverage_red() {
    let (dir, root) = world("brief-wait");
    let at = |units: &[&str]| {
        let r = Repair {
            kind: "fix".to_owned(),
            units: units.iter().map(|&u| u.to_owned()).collect(),
            ..Repair::default()
        };
        super::block(
            &ask_of("T01"),
            ("9001", "9001-x"),
            &root.with_file_name("b1"),
            (&dir, &dir.join("h.md"), None),
            (Some(&r), "", false, &[]),
        )
    };
    // a fix waits on its plan review by its reply, `make wait-reply FORM=plan-review`
    let wait = " Long runs, repeat till done: `timeout 170 make ...`; review: `make wait-reply FORM=plan-review` once, last; no sleep, no turn end.\n";
    let note = " (a batch gate's coverage repair: `make crate-checks`).";
    let covered = at(&["rust/x/src/f1.rs cover-run"]);
    assert!(covered.contains(&format!("{note}{wait}")), "{covered}");
    let linted = at(&["rust/x lint"]);
    assert!(!linted.contains(note), "{linted}");
    // a repair's line leaves the landing tier's checks to common.md, which says them whole
    let short = format!("CRATE=\"<the crates you changed>\"`.{wait}");
    assert!(linted.contains(&short), "{linted}");
}

// A fix's ask of 9001 for repair r3.
fn ask_of(t: &str) -> super::Ask<'_> {
    super::Ask {
        task: t,
        feature: "9001",
        kind: "fix",
        jobs: 1,
        measures: "",
        crates: "",
        blocks: "",
        load: false,
        repair: "r3",
        close_out: "",
        sweep: false,
        procedure: None,
        plan: None,
    }
}

// a hand brief into a tree a live builder of the session holds
mod alive;
mod arbiter;
// a task whose line names its standing evidence of being built
mod built;
mod cap;
mod crate_checks;
mod departs;
mod develop;
mod kind_blocks;
mod repair_words;
// a close-out's fix round briefed past the pick and the count, its tree held for the close-out
mod close_out;
// a lane repair briefed by REPAIR= alone
mod featureless;
mod light;
// the pick builder-next offers is the one the brief takes
mod offered;
mod owed;
// a tagged task's brief carries its procedure, after its opening check
mod procedure;
// a red promotion's one repair
mod promotion;
mod repairs;
mod runner;
// a fix round of a conversion reads the conversion's source notes
mod sources;
// a brief again in a held tree
mod again;
mod taskless;
mod tick_only;
// a `main` repair's plan steps name the feature its reds trace to
mod traced;

// The brief's line of the pool's log records the builder-reuse it was briefed under, and at `warm` the session is told it may send
// the block to a builder that has reported; the block itself is the same, so its length under the cap does not move.
#[test]
fn a_brief_records_its_builder_reuse_and_at_warm_tells_the_session() {
    let (dir, root) = world("brief-reuse");
    karo_os::testkit::knobs::write(
        &root,
        &serde_json::json!({"builder-reuse": {"state": "warm"}}).to_string(),
    );
    let e = env(&dir);
    let r = checked(&dir, &root, &e, &["T01", "9001", "fix"]);
    assert!(r.stderr.contains("builder-brief: builder-reuse is warm (make tiers): this block may go whole by SendMessage to a builder that has reported and holds no tree"), "{}", r.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"kind\":\"fix\",\"reuse\":\"warm\",\"hand\":true}"));
}

// The brief's feature directory is where the feature stands, the new layout too; the old layout's path where it stands nowhere.
#[test]
fn the_brief_names_the_feature_directory_where_it_stands() {
    let dir = karo_gate_core::ci::fixtures::scratch("brief-home-in");
    assert_eq!(super::home_in(&dir, "9001-x"), "specs/open/features/9001-x");
    std::fs::create_dir_all(dir.join("specs/open/features/9001-x")).unwrap();
    assert_eq!(super::home_in(&dir, "9001-x"), "specs/open/features/9001-x");
}

// A standalone task is briefed by its id: its tree held for it, its home the feature the builder's commands name, its own file its line.
#[test]
fn a_standalone_task_is_briefed_from_its_file() {
    let (dir, root) = world("brief-standalone");
    let own = "---\nid: S2\ntitle: a bath\ntype: Lane\nkind: local/tooling\n---\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S2.md", own);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S2: filed"]);
    karo_gate_task_tree::world::develops(&root);
    let r = run(&words(&["S2", "standalone", "fix"]), &root, &env(&dir), "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    for said in [
        "BUILDER-BRIEF standalone S2 KIND=fix",
        "Tree (held for S2)",
        "SPECIFY_FEATURE_DIRECTORY=specs/open/standalone-tasks`",
        "make plan-section T=S2",
        "make builder-done T=S2 F=standalone",
    ] {
        assert!(r.stdout.contains(said), "{said}: {}", r.stdout);
    }
    assert_eq!(pool_of(&root)[0].holder(), "standalone S2");
}
