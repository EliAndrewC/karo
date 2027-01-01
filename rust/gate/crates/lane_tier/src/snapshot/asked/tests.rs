// What is cut out of a run's output, the second tree's first build, and the looks at a file that grows.

use super::*;

const RED: &str = "== make check-tier rust-test ==
rust-checks: AGAIN {\"crate\":\"rust/a\",\"failed\":[\"t::x\",\"t::y\"],\"passed\":[]}
rust-checks: test FAILED on rust/a
test t::x ... FAILED
test t::y ... FAILED

failures:

---- t::x stdout ----
thread 't::x' panicked at rust/a/src/x.rs:5:9:
    late

---- t::y stdout ----
thread 't::y' panicked at rust/a/src/y.rs:7:9:
wrong

failures:
    t::x
    t::y

test result: FAILED. 3 passed; 2 failed; 0 ignored

rust-checks: test FAILED on rust/b
failures:

---- u::z stdout ----
thread 'u::z' panicked at rust/b/src/z.rs:1:1:
bad

failures:
    u::z

test result: FAILED. 0 passed; 1 failed; 0 ignored

rust-checks: 2 crate(s) failed test - fix the failing test cargo names
answer: test failed\trust/a\tt::x\tt::y
answer: test failed\trust/b\tu::z
answer: test done 2
";

fn cleared<'a>(all: &'a [(&'a str, &'a str)]) -> impl Fn(&str, &str) -> bool + 'a {
    move |dir, name| all.contains(&(dir, name))
}

// Would catch a real failure cut out with one that passed at last, and a passed one left for a change to be charged with.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn only_the_tests_that_passed_at_last_are_cut_out_of_the_output() {
    let (text, gone) = without(RED, &cleared(&[("rust/a", "t::x")]));
    assert!(gone.is_empty());
    let held = !text.contains("t::x stdout") && !text.contains("x.rs");
    assert!(held, "{text}");
    let left = failed(&text).unwrap();
    let names: BTreeSet<&str> = left.iter().map(|f| f.name.as_str()).collect();
    assert!(names.into_iter().eq(["t::y", "u::z"]));
    assert!(text.contains("wrong"), "{text}");
    // a crate with none left goes whole, and the count follows
    let both = [("rust/a", "t::x"), ("rust/a", "t::y")];
    let (text, gone) = without(RED, &cleared(&both));
    assert_eq!(gone, ["rust/a"]);
    assert_eq!(failed(&text).unwrap().len(), 1);
    assert!(text.contains("rust-checks: 1 crate(s) failed test"));
    let all = [both[0], both[1], ("rust/b", "u::z")];
    let (text, gone) = without(RED, &cleared(&all));
    assert_eq!(gone, ["rust/a", "rust/b"]);
    assert!(failed::red(&text).is_empty(), "{text}");
    let words = text.lines().filter(|l| !l.starts_with("answer: "));
    assert!(words.eq(["== make check-tier rust-test =="]), "{text}");
}

// Would catch a crate still charged by its own red line in the event log after its failures were taken out.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_crate_whose_failures_are_gone_leaves_the_event_lines_too() {
    let left = Left {
        attempt: PathBuf::new(),
        red: Vec::new(),
        gone: vec!["rust/a".to_owned()],
    };
    let of = |step: &str, crates: &[&str]| json!({"step": step, "crates": crates});
    let events = vec![
        of("test", &["rust/a/"]),
        of("test", &["rust/a", "rust/b"]),
        of("test", &[]),
        of("build", &["rust/a"]),
    ];
    let want = vec![
        of("test", &["rust/b"]),
        of("test", &[]),
        of("build", &["rust/a"]),
    ];
    assert_eq!(left.events(events), want);
}

// Would catch a line read in two halves, one read twice, or the lines of a run made again passed over because the file was cut under it.
#[test]
fn a_file_is_read_by_whole_lines_as_it_grows() {
    let dir = karo_os::tempdir::TempDir::new("asked-gained");
    let file = dir.join("a.log");
    let mut read = 0;
    assert_eq!(gained(&file, &mut read), "");
    std::fs::write(&file, "one\ntw").unwrap();
    assert_eq!(gained(&file, &mut read), "one\n");
    std::fs::write(&file, "one\ntwo\n").unwrap();
    assert_eq!(gained(&file, &mut read), "two\n");
    assert_eq!(gained(&file, &mut read), "");
    std::fs::write(&file, "one\n").unwrap();
    assert_eq!(gained(&file, &mut read), "");
    std::fs::write(&file, "one\nnew\n").unwrap();
    assert_eq!(gained(&file, &mut read), "new\n");
}

// Would catch a whole crate's pass, by a `develop` older than the question by name, taken for a test's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_crate_not_there_lacks_its_tests_and_a_run_with_no_answer_names_none() {
    let dir = karo_os::tempdir::TempDir::new("asked-ask");
    let attempt = dir.join("a.log");
    let names = ["t::x".to_owned()];
    let asked = Mutex::new(String::new());
    let run = |target: &str| {
        *asked.lock().unwrap() = target.to_owned();
        0
    };
    let a = ask(&dir, ("rust/a", &names), &attempt, &run);
    assert_eq!((a.code, a.lacking.as_slice()), (0, &names[..]));
    assert!(asked.lock().unwrap().is_empty());
    std::fs::create_dir_all(dir.join("rust/a")).unwrap();
    let a = ask(&dir, ("rust/a", &names), &attempt, &run);
    assert!(a.passed.is_empty() && a.lacking.is_empty());
    let target = asked.into_inner().unwrap();
    assert_eq!(
        target,
        "rust-test CRATE=rust/a AGAIN=t::x KARO_RUST_FRESH=1"
    );
}

// Would catch `develop` taken for red because its tool refused the question.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn a_run_that_judged_nothing_is_no_answer() {
    let of = |code: i32, said: &str| Answer {
        code,
        said: said.to_owned(),
        ..Answer::default()
    };
    assert!(!of(2, "usage: karo-gate rust\n").judged());
    assert!(of(2, "answer: test broke\trust/a\nanswer: test done 1\n").judged());
    assert!(of(0, "").judged());
    let answered = Answer {
        failed: vec!["t::x".to_owned()],
        ..of(2, "")
    };
    assert!(answered.judged());
}

// Would catch the second tree built at every start of the runner, as where its size is one its own build passes, never emptied, or its
// first build never made.
// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first.
#[test]
fn the_second_tree_is_built_once_and_again_when_it_has_grown_to_twice_that() {
    let dir = karo_os::tempdir::TempDir::new("asked-built");
    let (common, cache) = (dir.join("common"), dir.join("cache"));
    let checkout = dir.join("tree");
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    std::fs::create_dir_all(checkout.join("rust/a")).unwrap();
    std::fs::create_dir_all(checkout.join("rust/b")).unwrap();
    let ran = Mutex::new(Vec::new());
    let tree = |_: &str| Ok(checkout.clone());
    let make = |_: &Path, target: &str, _: &Path| {
        ran.lock().unwrap().push(target.to_owned());
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("lib"), vec![1_u8; 40_000]).unwrap();
        0
    };
    let second = Second {
        tree: &tree,
        make: &make,
        look: LOOK,
    };
    // `develop` was asked nothing yet: nothing to build, and the next start looks again
    built(&common, &second, &cache).unwrap();
    assert!(ran.lock().unwrap().is_empty());
    for c in ["rust/a", "rust/b", "rust/a"] {
        line(&common, "asked-develop", &json!({"crate": c})).unwrap();
    }
    built(&common, &second, &cache).unwrap();
    let first = ran.lock().unwrap().clone();
    let of = |c: &str| format!("rust-test CRATE={c} AGAIN=none::none KARO_RUST_FRESH=1");
    assert_eq!(first, [of("rust/a"), of("rust/b")]);
    // what it held is kept, and it is built again only once grown past twice that
    let done = common.join(log::DIR).join("develop-built");
    let kept = || std::fs::read_to_string(&done).unwrap();
    let held = kept();
    assert_eq!(held.parse(), Ok(size_kib(&cache).unwrap()));
    let starts = |runs: usize| {
        built(&common, &second, &cache).unwrap();
        assert_eq!(ran.lock().unwrap().len(), runs);
    };
    starts(2);
    std::fs::write(cache.join("more"), vec![1_u8; 30_000]).unwrap();
    starts(2);
    std::fs::write(cache.join("more"), vec![1_u8; 90_000]).unwrap();
    starts(4);
    assert!(!cache.join("more").exists(), "emptied first");
    assert_eq!(kept(), held);
    // a file from before the size was kept takes the size as it is found, and one with no directory beside it is left
    std::fs::write(&done, "").unwrap();
    starts(4);
    assert_eq!(kept(), held);
    std::fs::remove_dir_all(&cache).unwrap();
    starts(4);
    assert_eq!(kept(), held);
    // a tree that cannot be brought is said, and ends nothing but the build
    let none = |_: &str| Err("no tree".to_owned());
    let broken = Second {
        tree: &none,
        make: &make,
        look: LOOK,
    };
    std::fs::remove_file(&done).unwrap();
    readied(&common, &broken, &dir);
    let lane = log::read(&common);
    assert_eq!(lane.last().unwrap()["why"], "no tree");
}

// Catches a test the package lacks, or one it was not asked by name, taken for a pass of `develop`'s, by which a batch's own failure would be
// cleared.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn each_test_asked_is_read_from_the_one_form_of_answer() {
    use karo_project::answer::told;
    let dir = karo_os::tempdir::TempDir::new("asked-form");
    std::fs::create_dir_all(dir.join("shop")).unwrap();
    let list = |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).to_owned()).collect() };
    let read = |names: &[&str], ends: &[End]| {
        let attempt = dir.join("a.log");
        let _ = std::fs::remove_file(&attempt);
        let ends: Vec<_> = ends
            .iter()
            .map(|e| ("shop".to_owned(), e.clone()))
            .collect();
        let run = |_: &str| {
            std::fs::write(&attempt, told("test", &ends)).unwrap();
            0
        };
        let a = ask(&dir, ("shop", &list(names)), &attempt, &run);
        (a.passed, a.failed, a.lacking)
    };
    let (none, abc) = (Vec::<String>::new(), ["a", "b", "c"]);
    let mixed = [End::Lacks(list(&["a"])), End::Failed(list(&["b"]))];
    assert_eq!(
        read(&abc, &mixed),
        (list(&["c"]), list(&["b"]), list(&["a"]))
    );
    let all = |n: &[&str]| (list(n), none.clone(), none.clone());
    assert_eq!(read(&abc, &[End::Part]), all(&abc));
    let gone = (none.clone(), none.clone(), list(&abc));
    assert_eq!(read(&abc, &[End::NotRun]), gone);
    // a name that cannot be asked runs the whole package: its failure is told, its pass is no word of the test
    let odd = ["t[1, 2]"];
    assert_eq!(
        by_name("shop", &list(&odd)),
        "rust-test CRATE=shop KARO_RUST_FRESH=1"
    );
    assert_eq!(read(&odd, &[End::Passed]), all(&[]));
    let red = [End::Failed(list(&["t[1, 2]", "other"]))];
    assert_eq!(read(&odd, &red), (none.clone(), list(&odd), none.clone()));
    assert_eq!(read(&abc, &[End::Broke]), all(&[]));
}

// Would catch a panic beside the run taken for a question with no answer.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_question_that_panicked_is_said() {
    assert_eq!(lost::<(), _>("a panic"), Err(LOST.to_owned()));
}

// Would catch `develop` asked of a rerun in which nothing failed twice.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_rerun_that_all_passed_is_not_told_on() {
    let dir = karo_os::tempdir::TempDir::new("asked-none");
    let attempt = dir.join("a.log");
    let row = |failed: &str| {
        format!("rust-checks: AGAIN {{\"crate\":\"rust/a\",\"failed\":[{failed}]}}\n")
    };
    std::fs::create_dir_all(dir.join(log::DIR)).unwrap();
    std::fs::write(&attempt, row("") + &row("\"t::x\"")).unwrap();
    let tree = |_: &str| Err("no tree".to_owned());
    let make = |_: &Path, _: &str, _: &Path| 7;
    let second = Second {
        tree: &tree,
        make: &make,
        look: LOOK,
    };
    let b = Beside {
        common: &dir,
        id: "check-1",
        s: "s",
        d: "d",
        attempt: &attempt,
        second: &second,
    };
    let (tell, told) = mpsc::channel();
    looked(b, &AtomicBool::new(true), &tell).unwrap();
    drop(tell);
    let told: Vec<Twice> = told.iter().collect();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].names, ["t::x"]);
    // looking alone asks neither
    assert_eq!((second.tree)("d"), Err("no tree".to_owned()));
    assert_eq!((second.make)(&dir, "t", &attempt), 7);
}
