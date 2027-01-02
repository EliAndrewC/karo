use std::sync::Mutex;

use super::*;

// A machine whose suites answer from a list, each run taking the next answer; `ratio` its load as told.
struct Told {
    runs: Mutex<BTreeMap<String, Vec<Ran>>>,
    ratio: Option<f64>,
    // each run's suite, and how many were to run at once
    asked: Mutex<Vec<(String, usize)>>,
}

fn green(secs: f64) -> Ran {
    Ran {
        green: true,
        secs,
        waited: 0.0,
        said: String::new(),
    }
}

fn told(ratio: Option<f64>, runs: &[(&str, &[Ran])]) -> Told {
    let runs = runs.iter().map(|(job, r)| ((*job).to_owned(), r.to_vec()));
    Told {
        runs: Mutex::new(runs.collect()),
        ratio,
        asked: Mutex::default(),
    }
}

impl Machine for Told {
    fn suite(&self, job: &str, at_once: usize) -> Ran {
        self.asked.lock().unwrap().push((job.to_owned(), at_once));
        self.runs.lock().unwrap().get_mut(job).unwrap().remove(0)
    }
    fn beside(&self, run: &mut dyn FnMut()) -> Option<f64> {
        run();
        self.ratio
    }
}

fn ask(job: &str, bar: f64) -> Ask {
    Ask {
        owed: Owed {
            job: job.to_owned(),
            by: Vec::new(),
        },
        content: "c1".to_owned(),
        expected: Some(bar / 3.0),
        bar: Some(bar),
    }
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// Would catch each of four suites at once given the parts of one alone (S3748: 32 parts on the memory all share), and a suite run again alone
// timed in the parts of one beside others.
#[test]
fn suites_at_once_share_the_cores_and_one_alone_has_its_own_parts() {
    let shares = [(22, 1), (22, 4), (2, 4), (4, 1)].map(|(cores, n)| parts(cores, n));
    assert_eq!(shares, [8, 5, 1, 4]);
    let machine = told(
        None,
        &[("a", &[green(1.0)]), ("b", &[green(90.0), green(5.0)])],
    );
    run(&[ask("a", 20.0), ask("b", 20.0)], "", &machine);
    let mut asked = machine.asked.into_inner().unwrap();
    asked[..2].sort();
    let asked: Vec<(&str, usize)> = asked.iter().map(|(job, n)| (job.as_str(), *n)).collect();
    assert_eq!(asked, [("a", 2), ("b", 2), ("b", 1)]);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// Would catch a slow suite refused by its first run, one within its bar run again, and one past its bar let by.
#[test]
fn a_suite_past_its_bar_alone_is_named_and_refused() {
    let asks = [
        ask("a", 20.0),
        ask("b", 20.0),
        ask("c", 20.0),
        ask("d", 20.0),
    ];
    let machine = told(
        Some(2.0),
        &[
            ("a", &[green(5.0)]),
            ("b", &[green(90.0), green(30.0)]),
            ("c", &[green(90.0), green(84.0), green(80.0)]),
            ("d", &[green(38.0)]),
        ],
    );
    let out = run(&asks, "", &machine);
    assert!(out.red);
    assert_eq!(out.named, ["c"]);
    let kept = [
        "a c1 5.0 20.0 within",
        "b c1 15.0 20.0 within",
        "c c1 40.0 20.0 past",
        "d c1 19.0 20.0 within",
    ];
    assert_eq!(out.keep, kept);
    let line = "test-c.sh is green, and takes 40.0 s alone on a calm machine, against 6.67 s expected, past its bar of 20.0 s";
    assert!(
        out.said.contains(line) && out.said.contains("a sleep; a wait that runs out"),
        "{}",
        out.said
    );
    assert!(machine.runs.lock().unwrap().values().all(Vec::is_empty));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_split.
// Would catch a suite with no expected time called slow or run again, and its lack left unsaid, with a line of the list or without.
#[test]
fn a_suite_with_no_expected_time_is_said_to_have_none() {
    let mut none = ask("a", 20.0);
    (none.expected, none.bar) = (None, None);
    let mut listed = ask("b", 20.0);
    listed.expected = None;
    let machine = told(None, &[("a", &[green(90.0)]), ("b", &[green(3.0)])]);
    let out = run(&[none.clone(), listed], "", &machine);
    assert!(out.named.is_empty() && !out.red);
    assert_eq!(out.keep, ["a c1 90.0 - within", "b c1 3.0 20.0 within"]);
    let said = "test-a.sh is green (90.0 s): it has no expected time in expected-suites.tsv, so it is not called slow\n";
    assert!(out.said.contains(said), "{}", out.said);
    assert!(out
        .said
        .contains("test-b.sh is green (3.0 s): it has no expected time in expected-suites.tsv\n"));
    assert!(run(&[none], "a c1 90.0 - within\n", &told(None, &[]))
        .named
        .is_empty());
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// Would catch a red suite passed, one red only when run alone passed, and a red suite's green kept.
#[test]
fn a_red_suite_makes_the_call_red_and_keeps_no_answer() {
    let red = Ran {
        green: false,
        secs: 1.0,
        waited: 0.0,
        said: "HOOK TESTS FAILED: a.sh\n".to_owned(),
    };
    let asks = [ask("a", 20.0), ask("b", 20.0), ask("c", 20.0)];
    let runs: [(&str, &[Ran]); 3] = [
        ("a", std::slice::from_ref(&red)),
        ("b", &[green(30.0), red.clone()]),
        ("c", &[green(1.0)]),
    ];
    let out = run(&asks, "", &told(None, &runs));
    assert!(out.red);
    assert_eq!(out.keep, ["c c1 1.0 20.0 within"]);
    assert!(out
        .said
        .contains("test-a.sh is red\nHOOK TESTS FAILED: a.sh"));
    assert!(out
        .said
        .contains("test-b.sh is red\n  green in its first run"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// Would catch a builder stopped by a suite whose guard here lacks the change it asks for, and such a red passed in silence.
#[test]
fn a_red_on_an_older_build_is_shown_and_not_counted() {
    let red = Ran {
        green: false,
        secs: 1.0,
        waited: 0.0,
        said: format!("builder-checks: {OTHER}, so nothing is stamped\nHOOK TESTS FAILED: a.sh\n"),
    };
    let out = run(&[ask("a", 20.0)], "", &told(None, &[("a", &[red])]));
    assert!(!out.red && out.keep.is_empty());
    assert!(out.said.contains("not counted here") && out.said.contains("HOOK TESTS FAILED: a.sh"));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// The runner's own words, where it says them: another wording there would count every such red again.
#[test]
fn the_runner_says_an_older_build_and_a_compiler_wait_in_these_words() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let runner = std::fs::read_to_string(root.join("tests/hooks/hookrun.sh")).unwrap();
    assert!(runner.contains(OTHER) && runner.contains(LEFT_OUT));
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// Would catch a suite run again over the content it was judged on, an answer taken from other content, one not held to a moved bar, and a
// refusal that stands though the machine alone was slow.
#[test]
fn an_answer_stands_for_the_same_content() {
    let kept = "a c1 5.0 20.0 within\nb c1 30.0 20.0 past\nc c0 5.0 20.0 within\nd c1 40.0 20.0 unjudged\nno line of ours\n";
    let asks = [
        ask("a", 20.0),
        ask("b", 20.0),
        ask("c", 20.0),
        ask("d", 20.0),
    ];
    let out = run(
        &asks,
        kept,
        &told(None, &[("b", &[green(7.0)]), ("c", &[green(6.0)])]),
    );
    assert!(out.named.is_empty() && !out.red);
    assert!(out.keep.contains(&"b c1 7.0 20.0 within".to_owned()));
    assert!(out.keep.contains(&"c c1 6.0 20.0 within".to_owned()));
    assert!(out
        .said
        .contains("test-d.sh is green, and took 40.0 s alone"));
    let out = run(&[ask("b", 35.0)], kept, &told(None, &[]));
    assert!(out.named.is_empty());
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// Would catch the seconds read from another line of the runner's output.
#[test]
fn the_seconds_are_of_the_runner_s_last_line() {
    let said = "x (3 s)\nbuilder-checks: test-a.sh green (12.5 s)\n";
    assert_eq!(seconds(said), Some(12.5));
    assert_eq!(seconds("builder-checks: no such suite"), None);
    let said = "builder-checks: test-a.sh, 3.5 s of waiting for a compiler place left out\nbuilder-checks: test-a.sh green (1.0 s)\n";
    assert_eq!(
        [left_out(said), left_out("test-a.sh green (1.0 s)")].map(f64::to_bits),
        [3.5, 0.0].map(f64::to_bits)
    );
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
#[test]
fn a_call_with_other_words_is_told_its_use() {
    let at = Path::new("/");
    assert_eq!(cli(at, &["one".to_owned()]).code, 2);
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// The list as the tree holds it: every line read, each of a suite that is there.
#[test]
fn every_suite_of_the_list_is_there() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let list = judge::listed(&std::fs::read_to_string(root.join(LIST)).unwrap()).unwrap();
    let suites = texts(&root);
    let gone: Vec<&String> = list.keys().filter(|j| !suites.contains_key(*j)).collect();
    assert!(gone.is_empty(), "{gone:?}");
}

// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
// The suites as the tree holds them: would catch one whose opening comment no longer says what it tests, by both files of check-5222.
#[test]
fn the_suites_of_the_tree_are_owed_by_the_changes_of_check_5222() {
    let hooks = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/hooks");
    let suites = ["karo-gate.20", "makefile-layout", "one-build"].map(|job| {
        let text = std::fs::read_to_string(hooks.join(format!("test-{job}.sh"))).unwrap();
        (job.to_owned(), text)
    });
    let suites = suites.into_iter().collect();
    let owed = |path: &str| -> Vec<String> {
        let owed = pick::owed(&suites, &[path.to_owned()]);
        owed.into_iter().map(|o| o.job).collect()
    };
    let refresh = owed("scripts/hooks/lib/tool-refresh.sh");
    assert_eq!(refresh, ["karo-gate.20", "one-build"]);
    assert_eq!(owed("scripts/gates/optimized-build.sh"), ["one-build"]);
    let make = owed("scripts/make/builder-checks.mk");
    assert_eq!(make, ["makefile-layout", "one-build"]);
}

// The command over a real repository, with a runner that answers at once: nothing else shows that git's own words for a tree's content and
// for a file edited meanwhile are the ones read here, and that the recipe's variables do not reach a suite.
mod e2e {
    use super::*;

    fn git(at: &Path, args: &[&str]) -> String {
        let mut git = Command::new("git");
        git.args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"]);
        let done = git.args(args).current_dir(at).output().unwrap();
        let held = done.status.success();
        assert!(held, "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8_lossy(&done.stdout).trim().to_owned()
    }

    // Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
    #[test]
    fn a_changed_suite_is_run_once_and_its_answer_kept() {
        let root = karo_os::tempdir::TempDir::new("guard-suites");
        let root = root.path();
        let put = |file: &str, text: &str| {
            let at = root.join(file);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        };
        // the runner stands in: it writes down each call, and answers as `answer` says
        put(
            "tests/hooks/hookrun.sh",
            "echo \"$4 $5 ${KARO_SUITE_BUILD:-} ${CRATE:-}\" >> .git/calls; echo \"$PARTS_MAX\" > .git/parts; . .git/answer\n",
        );
        put("tests/hooks/test-a.sh", "one\n");
        put(LIST, "# none\n");
        put(RATES, "bar-times\t3\tx\tGUESS\nbar-over\t1\tx\tGUESS\n");
        put(EXPECTED, "echo 'a 10.00'\n");
        git(root, &["init", "-q"]);
        git(root, &["add", "-A"]);
        git(root, &["commit", "-qm", "base"]);
        put(
            ".git/answer",
            "echo \"builder-checks: test-a.sh green (3.5 s)\"\n",
        );
        let suites = || {
            git(root, &["add", "-A"]);
            let tree = git(root, &["write-tree"]);
            cli(root, &["HEAD".to_owned(), tree])
        };
        let calls = || std::fs::read_to_string(root.join(".git/calls")).unwrap_or_default();
        assert_eq!(suites().stdout, "");
        put("tests/hooks/test-a.sh", "two\n");
        assert_eq!(
            suites().stdout,
            "builder-checks: test-a.sh is green (3.5 s)\n"
        );
        assert_eq!(suites().code, 0);
        assert_eq!(calls(), "a builder-checks kept \n");
        let cores = std::thread::available_parallelism().unwrap().get();
        let given = std::fs::read_to_string(root.join(".git/parts")).unwrap();
        assert_eq!(given.trim(), parts(cores, 1).to_string());
        let kept = std::fs::read_to_string(root.join(".git/builder-suites")).unwrap();
        let held = kept.starts_with("a ")
            && kept.ends_with(" 3.5 30.0 within\n")
            && kept.lines().count() == 1;
        assert!(held, "{kept}");
        // past the bar, then edited as it runs: no answer kept
        put(
            ".git/answer",
            "echo \"builder-checks: test-a.sh green (90.0 s)\"; echo x >> tests/hooks/test-a.sh\n",
        );
        put("tests/hooks/test-a.sh", "three\n");
        assert!(suites().stdout.contains("not judged"));
        assert_eq!(
            std::fs::read_to_string(root.join(".git/builder-suites")).unwrap(),
            kept
        );
        put(".git/answer", "echo broken; exit 1\n");
        let red = suites();
        assert_eq!(red.code, 1);
        assert!(
            red.stdout.contains("test-a.sh is red\nbroken\n")
                && red.stdout.contains("fix: mend the suite")
        );
        put(EXPECTED, "echo bad line >&2; exit 1\n");
        assert!(suites().stderr.contains("sums failed: bad line"));
        put(RATES, "no bar\n");
        assert!(suites().stderr.contains("no bar-times"));
        put(LIST, "a twenty standing\n");
        assert_eq!(suites().code, 1);
    }
}

// Would catch a suite that never started read as one that said nothing, a tree with no rates failed, and a step's times lost.
// Asserts HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused.
#[test]
fn what_did_not_start_is_said_and_a_run_s_times_are_kept() {
    let none = || std::io::Error::other("no bash");
    assert_eq!(
        said_of(Err(none())),
        ("  bash did not start: no bash".to_owned(), 0.0)
    );
    assert!(unstarted(none()).ends_with("did not start: no bash"));
    let dir = karo_os::tempdir::TempDir::new("guard-suites-spans");
    let bare = expected(dir.path(), &[]).unwrap();
    assert!(bare.0.is_empty());
    let spans = dir.path().join("spans");
    karo_text::env::set("KARO_STEP_SPANS", spans.display().to_string());
    std::fs::write(&spans, "").unwrap();
    spanned(1.0, true, &["a".to_owned(), "b".to_owned()]);
    let line = std::fs::read_to_string(&spans).unwrap();
    let held = line.starts_with("suites:1.000000:") && line.contains(":1:a,b:cpu=");
    assert!(held, "{line}");
}
