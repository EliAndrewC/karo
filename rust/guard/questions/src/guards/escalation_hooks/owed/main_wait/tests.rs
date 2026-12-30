// A wait on main refused by `make owe` and `make wait-for`, let through on a reason, and an old one turned to develop.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::guards::escalation_hooks::builds::matched;
use crate::guards::escalation_hooks::owed::reads::Reads;
use crate::guards::escalation_hooks::owed::{cli_held, list, note};
use karo_base::state::field;

fn git(repo: &Path, args: &[&str]) -> String {
    karo_os::testkit::git::run(&repo.to_string_lossy(), args).out
}

// A repository whose develop holds S7 open and S8 finished, its main behind: the clone and develop's commit.
fn world(tag: &str) -> (karo_os::tempdir::Held<PathBuf>, String) {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-owed-main-{tag}"));
    let at = d.canonicalize().unwrap();
    git(&at, &["init", "-q"]);
    git(&at, &["commit", "-q", "--allow-empty", "-m", "a"]);
    let base = git(&at, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&at, &["update-ref", "refs/remotes/origin/main", &base]);
    for f in [
        "open/standalone-tasks/S7.md",
        "closed/standalone-tasks/S8.md",
    ] {
        let file = at.join("specs").join(f);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "x\n").unwrap();
        git(&at, &["add", &format!("specs/{f}")]);
    }
    git(&at, &["commit", "-q", "-m", "b"]);
    let sha = git(&at, &["rev-parse", "HEAD"]).trim().to_owned();
    git(&at, &["update-ref", "refs/heads/develop", &sha]);
    karo_text::env::set("KARO_WAIT_FOR_POLL_S", "1");
    karo_text::env::set("KARO_WAIT_FOR_CEILING_S", "1");
    (d.hold(at), sha)
}

fn run(words: &[&str]) -> (String, i32) {
    let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
    let r = cli_held(&args, &|| ()).unwrap();
    (r.stdout + &r.stderr, r.code)
}

// Would catch a form that waits on main let through, or refused without the command to type instead.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn each_wait_on_main_is_refused_with_its_form_on_develop() {
    let (d, sha) = world("refused");
    let at = d.to_string_lossy().into_owned();
    let on_ref = format!("ref:origin/main {sha}");
    let as_ref = format!("\n  ref:develop {sha}\n");
    for (when, instead) in [
        ("landed:standalone S7", "\n  on-develop:standalone S7\n"),
        (on_ref.as_str(), as_ref.as_str()),
        ("batch:lane-4", "\n  on-develop:<feature> T<n>"),
    ] {
        for (said, code) in [
            run(&["owe", &at, "x", when]),
            run(&["wait-for", &at, when]),
            // a reason of one word, and a placeholder, are none
            run(&["owe", &at, "x", when, "", "", "because"]),
            run(&["wait-for", &at, when, "<why this one must>"]),
        ] {
            assert_eq!(code, 2, "{when}: {said}");
            let (form, past) = (said.find(instead), said.find("MAIN_OK="));
            assert!(form.is_some() && form < past, "{when}: {said}");
        }
    }
    for words in [
        "T152 lands on main",
        "b30151f219 is on origin/main",
        "S7 is merged into main",
        "main is updated",
        "validation moves main",
    ] {
        let (said, code) = run(&["owe", &at, "x", words]);
        assert!(code == 2 && said.contains("MAIN_OK="), "{words}: {said}");
    }
    assert!(list(&d).is_empty());
    for words in [
        "the main session is idle",
        "back to main tree work",
        "a fix in main.rs",
        "once it maintains",
        "moved main.rs into main-x",
        "the page is updated in the main tree",
    ] {
        assert_eq!(run(&["owe", &at, "x", words]).1, 0, "{words}");
    }
}

// Would catch a reason dropped, so that nobody sees why an item waits on main, or an excused item turned.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn a_wait_on_main_with_its_reason_is_kept_and_its_reason_listed() {
    let (d, _) = world("reason");
    let at = d.to_string_lossy().into_owned();
    let why = "the push itself is what is awaited";
    let when = "landed:standalone S8";
    let (said, code) = run(&["owe", &at, "x", when, "", "", why]);
    assert_eq!(code, 0, "{said}");
    let (said, _) = run(&["owed", &at]);
    let shown = format!("(when: {when}; waits on main: {why}; owed ");
    assert!(said.contains(&shown) && !said.contains("HOLDS"), "{said}");
    // its own wait asks for no second reason, and gives up at its ceiling
    assert_eq!(run(&["wait-for", &at, "1"]).1, 1);
    assert_eq!(run(&["wait-for", &at, when, why]).1, 1);
    assert_eq!(run(&["owe", &at, "y", "it is on main", "", "", why]).1, 0);
    assert_eq!(field(&list(&d)[1], "main_ok"), why);
    // a reason on a wait that is not on main is no part of the item
    run(&["owe", &at, "z", "on-develop:standalone S7", "", "", why]);
    assert_eq!(field(&list(&d)[2], "main_ok"), "");
    // a landing in words is sent to the condition its reason allows
    let (said, code) = run(&["owe", &at, "w", "S7 landed", "", "", why]);
    let sent = said.contains("WHEN=\"landed:standalone S7\"");
    assert!(code == 2 && sent, "{said}");
}

fn old(d: &Path) {
    let row = |when: &str, state: &str| {
        let r = json!({"utc": "1970-01-01T00:00:00Z", "at": 0, "note": "n", "when": when, "state": state, "reminded": 0});
        format!("{r}\n")
    };
    let rows = [
        row("landed:standalone S8", "open"),
        row("landed:standalone S7", "open"),
        row("landed:standalone S8", "done"),
        row("batch:lane-4", "open"),
    ];
    std::fs::write(d.join(".git/karo-owed.jsonl"), rows.concat()).unwrap();
}

// Would catch an old item left waiting on main, a closed one rewritten, or the met ones told at every prompt.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn old_items_are_turned_once_and_those_met_are_told_in_one_line() {
    let (d, _) = world("turned");
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    old(&d);
    let reads = Reads::made(&d, "");
    assert_eq!(reads.held, [1]);
    let whens: Vec<String> = list(&d)
        .iter()
        .map(|r| field(r, "when").to_owned())
        .collect();
    let want = [
        "on-develop:standalone S8",
        "on-develop:standalone S7",
        "landed:standalone S8",
        "batch:lane-4",
    ];
    assert_eq!(whens, want);
    assert_eq!(field(&list(&d)[0], "turned"), "landed:standalone S8");
    // a second reading before any prompt loses nothing
    let reads = Reads::made(&d, "");
    let line = "OWED, waited on main, now on develop, and met there: #1\n";
    let first = note(&d, &reads, false).unwrap();
    assert!(first.starts_with(line) && first.contains("#1 n"), "{first}");
    let again = note(&d, &reads, false).unwrap();
    assert!(!again.contains("waited on main") && again.contains("#1 n"));
    // make owed turns and tells them itself
    old(&d);
    let at = d.to_string_lossy().into_owned();
    let (said, _) = run(&["owed", &at]);
    let told = said.starts_with(line) && said.contains("HOLDS NOW");
    assert!(told, "{said}");
    assert!(!run(&["owed", &at]).0.contains("waited on main"));
}

// Would catch the one line lost where a reading is cut off after it turned the items and before it read their conditions, and an item that
// one reading settled settled again by another.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn a_reading_cut_off_after_the_turn_leaves_the_met_items_to_the_next() {
    let (d, _) = world("cut");
    karo_text::env::set("KARO_OWED_NOW", "1000000");
    old(&d);
    assert_eq!(super::turn(&d), [1, 2]);
    assert_eq!(super::told(&d), None);
    Reads::made(&d, "");
    assert!(super::turn(&d).is_empty());
    super::settle(&d, &[1, 2], &[2]);
    let line = "OWED, waited on main, now on develop, and met there: #1";
    assert_eq!(super::told(&d).as_deref(), Some(line));
    assert_eq!(super::told(&d), None);
}

// Would catch items reported as turned that a list that cannot be written kept as they were.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn a_list_that_cannot_be_written_turns_nothing() {
    let (d, _) = world("unwritten");
    old(&d);
    std::fs::create_dir_all(d.join(".git/karo-owed.jsonl.tmp")).unwrap();
    assert!(super::turn(&d).is_empty());
    assert_eq!(field(&list(&d)[0], "when"), "landed:standalone S8");
}

// Each branch of the pattern still matches through its word check.
// Asserts COORDINATOR_KEPT_AWAKE.nothing_waits_on_main.
#[test]
fn each_branch_of_main_named_passes_its_word_check() {
    matched(
        &super::NAMED,
        &[
            "it is at origin/main",
            "467 T05 reaches main",
            "once main holds it",
        ],
    );
}
