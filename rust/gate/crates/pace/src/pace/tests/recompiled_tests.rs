// What was compiled again, needlessly or since a library under it had changed: a low crate, a top one on it, whose tests stand on a kit too.

use serde_json::{json, Value};

use super::super::lines::{read, read_compiles};
use super::super::recompiled::{recompiled, Kinds};
use super::{time, unit, World, T0};

// A build of a session: the task, the tree, the step and the crates made.
type Built<'a> = (&'a str, &'a str, &'a str, Vec<Value>);

const NONE: Kinds = [(0, 0.0); 3];

fn lib(name: &str, text: &str, secs: f64) -> Value {
    unit(name, text, "opt 0", secs, "none")
}

fn tests(name: &str, text: &str, secs: f64) -> Value {
    let mut u = lib(name, text, secs);
    u["kind"] = json!(format!("test-lib-{name}"));
    u
}

fn served(mut u: Value) -> Value {
    u["served"] = json!(true);
    u
}

// What the last of `builds`, two minutes apart, compiled again.
fn last(tag: &str, builds: &[Built]) -> Kinds {
    last_after(tag, builds, 2)
}

// The same where each began `apart` minutes after the one before, a build taking one.
fn last_after(tag: &str, builds: &[Built], apart: u32) -> Kinds {
    let w = World::new(tag);
    let kit = "[package]\nname = \"karo_kit\"\n";
    w.file("rust/shared/kit/Cargo.toml", kit);
    let top = "[package]\nname = \"karo_over\"\n\n[dependencies]\nkaro_under = { path = \"../under\" }\nserde = \"1\"\n\n[dev-dependencies]\nkaro_kit = { path = \"../kit\" }\n";
    w.file("rust/shared/over/Cargo.toml", top);
    let under = "[package]\nname = \"karo_under\"\n";
    w.file("rust/shared/under/Cargo.toml", under);
    w.commit("the crates");
    for (n, (task, tree, step, units)) in (1..).zip(builds) {
        let more = json!({"units": units, "sid": format!("s{n}")});
        w.line((task, tree), step, apart * n, &more);
    }
    let span = (time("2026-12-25T00:00:00Z"), time(T0));
    let got = recompiled(&w.place.common, None, span).unwrap();
    let sid = format!("s{}", builds.len());
    let mut of = got.iter().filter(|((s, _), _)| *s == sid);
    of.next().map_or(NONE, |(_, kinds)| *kinds)
}

fn over(low: &str) -> Vec<Value> {
    vec![lib("karo_under", low, 5.0), lib("karo_over", "o", 40.0)]
}

// THE FAULT OF 2026-12-30 (S3106): S2431's crates called needless since their own text was the old one, though a library under them had
// changed. Catches that, one compiled again over all the same passed as due, and one that the cache served counted.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_crate_over_a_changed_library_is_not_needless_and_is_told_apart() {
    let first = ("S1", "b2", "build", over("a"));
    let of = |tag, then| last(tag, &[first.clone(), ("S1", "b2", "build", then)]);
    assert_eq!(
        of("again-under", over("b")),
        [(0, 0.0), (0, 0.0), (1, 40.0)]
    );
    assert_eq!(of("again-same", over("a")), [(2, 45.0), (0, 0.0), (0, 0.0)]);
    let all = over("a").into_iter().map(served).collect();
    assert_eq!(of("again-served", all), NONE);
    // another task's in the same tree is no crate of this one's compiled again, but it is there
    let another = ("S9", "b2", "build", over("a"));
    let then = |low| [another.clone(), ("S1", "b2", "build", over(low))];
    assert_eq!(last("again-other", &then("b")), NONE);
    assert_eq!(last("again-stood", &then("a"))[0], (2, 45.0));
}

// Catches the text of a library under a crate read from its tests, whose change makes no library again, and one that a tool's build made
// again not seen: two of the four crates left on 2026-12-30 were of that kind.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_libraries_under_a_crate_are_those_its_tree_last_made() {
    let first = ("S1", "b2", "build", over("a"));
    let top = || ("S1", "b2", "build", vec![lib("karo_over", "o", 40.0)]);
    let its_tests = ("S1", "b2", "build", vec![tests("karo_under", "b", 9.0)]);
    let got = last("again-tests", &[first.clone(), its_tests, top()]);
    assert_eq!(got, [(1, 40.0), (0, 0.0), (0, 0.0)]);
    let tool = ("S1", "b2", "tool-build", vec![lib("karo_under", "b", 9.0)]);
    let got = last("again-tool", &[first, tool, top()]);
    assert_eq!(got, [(0, 0.0), (0, 0.0), (1, 40.0)]);
}

// Catches a program or tests whose text went to another and back called needless, which no cache keeps, where a library's is; and tests held
// by what the crate alone stands on.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn tests_are_needless_only_where_the_tree_still_held_them() {
    let go = |of: fn(&str, &str, f64) -> Value, texts: &[&str]| -> Vec<Built<'static>> {
        let one = |t: &&str| ("S1", "b2", "build", vec![of("karo_over", t, 7.0)]);
        texts.iter().map(one).collect()
    };
    assert_eq!(last("again-back", &go(tests, &["a", "b", "a"])), NONE);
    assert_eq!(last("again-held", &go(tests, &["a", "a"]))[0], (1, 7.0));
    assert_eq!(last("again-lib", &go(lib, &["a", "b", "a"]))[0], (1, 7.0));
    let kit = |text| vec![lib("karo_kit", text, 1.0), tests("karo_over", "a", 7.0)];
    let both = [
        ("S1", "b2", "build", kit("k")),
        ("S1", "b2", "build", kit("l")),
    ];
    assert_eq!(last("again-kit", &both), [(0, 0.0), (0, 0.0), (1, 7.0)]);
}

// Catches a library that another tree had, the cache not serving it, left out; one counted whose tree tells nothing of a library under it,
// so that nobody can say; and another's tests, which no cache keeps.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_library_another_tree_had_is_told_where_it_was_surely_the_same() {
    let there = || ("S9", "b1", "build", over("a"));
    let here = |units| ("S1", "b2", "build", units);
    let got = last("again-there", &[there(), here(over("a"))]);
    assert_eq!(got, [(0, 0.0), (2, 45.0), (0, 0.0)]);
    // promotion's lines name a library's kind by one word, and no seconds
    let mut bare = over("a");
    for u in &mut bare {
        u["kind"] = json!("lib");
        u["secs"] = json!(null);
    }
    let promoted = [("", "check", "build", bare), here(over("a"))];
    assert_eq!(last("again-bare", &promoted)[1], (2, 45.0));
    let alone = here(vec![lib("karo_over", "o", 40.0)]);
    assert_eq!(last("again-untold", &[there(), alone]), NONE);
    // one whose build there had not ended is no kept result yet
    let w = [there(), here(over("a"))];
    assert_eq!(last_after("again-beside", &w, 0), NONE);
    let its = |tree| ("S1", tree, "build", vec![tests("karo_under", "a", 9.0)]);
    assert_eq!(last("again-its", &[its("b1"), its("b2")]), NONE);
}

// Catches a crate made again for a file from outside it called needless, and one over it too: `lane_flow`'s tests on 2026-12-30, which
// compile in a gate's script; and a file of its own, though it is written by a longer way, taken for one from outside.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_file_from_outside_a_crate_is_a_new_text() {
    let for_file = |file: &str| {
        let mut all = over("a");
        all[0]["why"] = json!(format!(
            "file /x/.worktrees/b2/rust/shared/under/src/{file}"
        ));
        all
    };
    let of = |tag, file| {
        let then = ("S1", "b2", "build", for_file(file));
        last(tag, &[("S1", "b2", "build", over("a")), then])
    };
    let outside = of("again-out", "../../../../scripts/x.sh");
    assert_eq!(outside, [(0, 0.0), (0, 0.0), (1, 40.0)]);
    assert_eq!(of("again-in", "../src/lib.rs")[0], (2, 45.0));
}

// Catches a library that a task had taken on, which the manifests name no more, left out of what a crate stands on: for the crate that took it on, and for one over that.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn a_library_that_a_task_had_taken_on_is_under_what_stands_on_its_crate() {
    let all = |kit: &str, why: &str| {
        let mut all = over("a");
        all[0]["why"] = json!(why);
        all.push(lib("karo_kit", kit, 1.0));
        all
    };
    let of = |tag, why| {
        let first = ("S1", "b2", "build", all("k", "none"));
        last(tag, &[first, ("S1", "b2", "build", all("l", why))])
    };
    assert_eq!(of("again-given", "dep karo_kit")[2], (2, 45.0));
    assert_eq!(of("again-named", "none")[0], (2, 45.0));
}

// Catches a practice run's compile not held against what another tree had made before the run, whose lines stand in the shared logs alone, and a
// build that stands in both logs counted as its own needless second. The crate has a dependency that a
// feature alone turns on, as `karo_os` has `karo_git_seam`: catches what another tree made passed over since a tool's build tells no text of that.
// Asserts TASK_USAGE_LOGGED.ttt_told_one_way.
#[test]
fn the_logs_kept_of_a_run_are_read_with_the_shared_ones() {
    let w = World::new("again-kept");
    let on_late = "[package]\nname = \"karo_under\"\n\n[dependencies]\nkaro_late = { path = \"../late\", optional = true }\n";
    w.file("rust/shared/under/Cargo.toml", on_late);
    let late = "[package]\nname = \"karo_late\"\n";
    w.file("rust/shared/late/Cargo.toml", late);
    w.commit("the crates");
    for (n, tree) in [(1, "b1"), (2, "b2")] {
        let units = vec![lib("karo_under", "a", 5.0)];
        let more = json!({"units": units, "sid": format!("s{n}")});
        w.line(("S1", tree), "build", 2 * n, &more);
    }
    let own = w.place.common.join("kept");
    std::fs::create_dir_all(own.join("karo-events")).unwrap();
    let logs = std::fs::read_dir(w.place.common.join("karo-events")).unwrap();
    let logs = logs.map(|f| f.unwrap().path());
    let logs: Vec<_> = logs.filter(|at| at.is_file()).collect();
    let texts = logs.iter().map(|at| std::fs::read_to_string(at).unwrap());
    let all: String = texts.collect();
    let (run, before): (Vec<&str>, Vec<&str>) = all.lines().partition(|l| l.contains("\"s2\""));
    std::fs::write(own.join("karo-events/x.jsonl"), run.join("\n") + "\n").unwrap();
    let span = (time("2026-12-25T00:00:00Z"), time(T0));
    let got = || recompiled(&w.place.common, Some(&own), span).unwrap();
    let both = got();
    assert_eq!(
        both.values().collect::<Vec<_>>(),
        [&[(0, 0.0), (1, 5.0), (0, 0.0)]]
    );
    for at in &logs {
        std::fs::write(at, "").unwrap();
    }
    std::fs::write(&logs[0], before.join("\n") + "\n").unwrap();
    assert_eq!(got(), both);
}

// Catches a crate compiled again for coverage left out (S3324's 297 crates of 2026-12-31 were), one held against an ordinary build of the same
// text or that build against it, and the text of a library that a coverage compile made taken for what stands under an ordinary build's crate.
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn a_coverage_compile_is_held_against_coverage_compiles_alone() {
    let on = |step, units| ("S1", "b2", step, units);
    let cover = |low| on("cover-build", over(low));
    let build = |low| on("build", over(low));
    let same = [(2, 45.0), (0, 0.0), (0, 0.0)];
    let due = [(0, 0.0), (0, 0.0), (1, 40.0)];
    assert_eq!(last("cover-same", &[cover("a"), cover("a")]), same);
    assert_eq!(last("cover-under", &[cover("a"), cover("b")]), due);
    assert_eq!(last("cover-first", &[build("a"), cover("a")]), NONE);
    assert_eq!(last("cover-none", &[cover("a"), build("a")]), NONE);
    // each is held against the last of its own kind, whatever stood between
    let between = [cover("a"), build("b"), cover("a")];
    assert_eq!(last("cover-between", &between), same);
    let between = [build("a"), cover("b"), build("a")];
    assert_eq!(last("build-between", &between), same);
}

// Catches a library of a coverage compile called needless, or had by another tree, though no cache keeps what such a compile makes.
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn no_cache_keeps_a_library_made_for_coverage() {
    let low = |tree, text| {
        (
            "S1",
            tree,
            "cover-build",
            vec![lib("karo_under", text, 5.0)],
        )
    };
    let back = [low("b2", "a"), low("b2", "b"), low("b2", "a")];
    assert_eq!(last("cover-back", &back), NONE);
    assert_eq!(last("cover-there", &[low("b1", "a"), low("b2", "a")]), NONE);
}

// Catches `make pace` given the coverage compiles that `make ttt` asks for, and `make ttt` the tests and waits that it asks nothing of (S3586).
// Asserts TASK_USAGE_LOGGED.ttt_nothing_reads_wrong.
#[test]
fn coverage_compiles_are_read_only_where_they_are_asked_for() {
    let w = World::new("cover-read");
    let more = json!({"make": "rust-recheck", "units": over("a")});
    w.line(("S1", "b2"), "cover-build", 1, &more);
    let span = (time("2026-12-25T00:00:00Z"), time(T0));
    assert!(read(&w.place.common, span).is_empty());
    assert_eq!(read_compiles(&w.place.common, span).len(), 1);
    for step in ["test", "slot-wait", "check", "build", "tool-build"] {
        w.line(("S1", "b2"), step, 2, &json!({}));
    }
    let read = read_compiles(&w.place.common, span);
    assert!(read.len() == 3 && read.iter().all(|l| l.makes() || l.covers()));
}
