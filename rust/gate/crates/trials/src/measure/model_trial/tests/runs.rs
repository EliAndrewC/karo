// A trial's runs: started, held to their limit and to the first answer of a wave, and told of their price before they start.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{case, cli, lines, meta, transcript, words, world, Trial};

#[test]
fn the_runs_start_and_their_cost_is_told() {
    let (top, t, out, _) = case("mt-runs", "the prompt", &["--head"]);
    let there = out.display().to_string();
    let got = cli(&words(&["run", &there, "--runs", "1"]), &t);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stdout.starts_with("started run 1: pid "));
    let pid = std::fs::read_to_string(out.join("run-1.pid")).unwrap();
    assert_eq!(pid.split_whitespace().count(), 2);
    let _ = (0..2000).find(|_| {
        std::thread::sleep(std::time::Duration::from_millis(2));
        std::fs::read_to_string(out.join("run-1.json")).is_ok_and(|t| t.ends_with('}'))
    });
    std::fs::write(out.join("run-2.json"), "{").unwrap();
    let got = cli(&words(&["usage", &there]), &t);
    assert_eq!(got.stdout, "recorded  model=opus turns=1 in=110 out=7\nrun-1  models=['m'] turns=3 in=1,000 out=5 2 s cost=$0.50\nrun-2  not finished\n", "{}", got.stderr);
    assert_eq!(
        std::fs::read_to_string(out.join("run-1-reply.md")).unwrap(),
        "the reply"
    );
    let sub = t.projects.join("-karo/sess/subagents");
    assert_eq!(cli(&words(&["collect", &there]), &t).code, 1);
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::copy(top.join("agent-a.jsonl"), sub.join("agent-z.jsonl")).unwrap();
    std::fs::write(out.join("run-3.json"), "{\"session_id\": \"\"}").unwrap();
    let got = cli(&words(&["collect", &there]), &t);
    assert_eq!(got.code, 0, "{}", got.stdout);
    assert_eq!(
        std::fs::read_to_string(out.join("reply-1.md")).unwrap(),
        "CLEAR and OK and OK"
    );
}

#[test]
fn an_as_subagent_run_dispatches_the_check_once() {
    let (_dir, t, out, _) = case("mt-sub", "p", &["--head", "--as-subagent"]);
    let cmd = t.run_command(&out, &meta(&out));
    assert_eq!(&cmd[1..4], ["-p", "--model", "sonnet"]);
    assert!(
        cmd.last()
            .unwrap()
            .contains("subagent_type \"spec-fidelity\"")
            && cmd.last().unwrap().contains("prompt.txt")
    );
    assert!(cmd.contains(&"{\"disableAllHooks\": true}".to_owned()));
}

// Catches a session's own agent run with no effort asked, which Claude Code would run at the user's and not its row's (S3057).
// Asserts CHECK_AGENT_PINS_ITS_TIER.session_tier_named.
#[test]
fn a_run_asked_no_effort_is_told_its_rows() {
    let (_dir, t, out, _) = case("mt-effort", "p", &["--head"]);
    std::fs::create_dir_all(t.clone.join(".settings")).unwrap();
    let rows = r#"{"spec-fidelity": {"effort": "low"}}"#;
    std::fs::write(t.clone.join(karo_lane_facts::row_effort::ROWS), rows).unwrap();
    let mut meta = meta(&out);
    meta["effort"] = serde_json::Value::Null;
    let cmd = t.run_command(&out, &meta).join(" ");
    assert!(cmd.contains("--agent spec-fidelity --effort low"), "{cmd}");
}

#[test]
fn run_all_starts_what_is_unfinished_and_holds_its_limit() {
    let (top, t, out, _) = case("mt-all", "p", &["--head"]);
    std::fs::write(out.join("run-1.json"), "{}").unwrap();
    std::fs::create_dir(top.join("not-a-case")).unwrap();
    let got = cli(
        &words(&[
            "run-all",
            &top.display().to_string(),
            "--runs",
            "3",
            "--parallel",
            "1",
        ]),
        &t,
    );
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(got.stdout.contains("all 2 run(s) finished"));
    assert_eq!(
        std::fs::read_to_string(out.join("run-1.json")).unwrap(),
        "{}"
    );
    assert!(std::fs::read_to_string(out.join("run-3.json"))
        .unwrap()
        .contains("the reply"));
}

// A stand-in for Claude Code that logs `start`, answers into the transcript its own shell names, logs `reply`, and works on a little.
fn answering(top: &Path, t: &Trial) -> PathBuf {
    let log = top.join("order");
    let script = format!(
        "#!/bin/sh\necho start >> {log}\nd={projects}/$(pwd -P | tr -c 'a-zA-Z0-9\\n' -)\nmkdir -p $d\nsleep 0.03\necho reply >> {log}\necho '{{\"type\": \"assistant\"}}' > $d/$$.jsonl\nsleep 0.01\nprintf '{{}}'\n",
        log = log.display(),
        projects = t.projects.display()
    );
    crate::write_executable(Path::new(&t.claude), &script);
    log
}

// Asserts AGENT_SHARED_PROMPT_IN_FILE.first_of_a_wave_alone. It would catch several runs of a case started at once, each writing the
// same opening to the cache.
#[test]
fn the_first_run_of_a_wave_is_answered_before_the_next_starts() {
    for verb in ["run", "run-all"] {
        let (top, t, out, _) = case(&format!("mt-wave-{verb}"), "p", &["--head"]);
        let log = answering(&top, &t);
        let on = if verb == "run" { &out } else { top.path() };
        let got = cli(
            &words(&[verb, &on.display().to_string(), "--runs", "2"]),
            &t,
        );
        assert_eq!(got.code, 0, "{}", got.stderr);
        // `run` leaves its runs going, and they write into the scratch directory
        let ended = |i: usize| {
            std::fs::read_to_string(out.join(format!("run-{i}.json"))).is_ok_and(|t| t == "{}")
        };
        let _ = (0..2000).find(|_| {
            std::thread::sleep(std::time::Duration::from_millis(2));
            (1..=2).all(ended)
        });
        let order = std::fs::read_to_string(log).unwrap();
        assert!(order.starts_with("start\nreply\nstart\n"), "{order}");
    }
}

// Asserts AGENT_SHARED_PROMPT_IN_FILE.first_of_a_wave_alone. It would catch a wait where the opening is warm, and none where it has
// lapsed, was never answered, or is the dispatching session's and not the check's.
#[test]
fn an_opening_is_warm_once_answered_and_for_the_caches_life() {
    let (_dir, t, out, _) = case("mt-warm", "p", &["--head"]);
    let tree = std::fs::canonicalize(super::super::case::arm_checkout(&out, "")).unwrap();
    let name = tree.display().to_string();
    let home = t.projects.join(name.replace(['/', '.', '_'], "-"));
    let sub = home.join("s/subagents");
    std::fs::create_dir_all(&sub).unwrap();
    let (plain, nested) = (json!({}), json!({"as_subagent": true}));
    let own = home.join("s.jsonl");
    std::fs::write(&own, "{\"type\": \"user\"}\n").unwrap();
    assert!(!t.warm(&out, &plain));
    std::fs::write(&own, "{\"type\": \"assistant\"}\n").unwrap();
    assert!(t.warm(&out, &plain) && !t.warm(&out, &nested));
    std::fs::copy(&own, sub.join("agent-a.jsonl")).unwrap();
    assert!(t.warm(&out, &nested));
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(301);
    let file = std::fs::File::options().append(true).open(&own).unwrap();
    file.set_modified(old).unwrap();
    assert!(!t.warm(&out, &plain));
}

// It would catch a wave held for ever by a first run that never answers.
#[test]
fn a_first_run_never_answered_holds_the_next_for_a_while_only() {
    let (_dir, t, out, _) = case("mt-held", "p", &["--head"]);
    let mut child = std::process::Command::new("sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let most = std::time::Duration::from_millis(20);
    t.hold(&out, &json!({}), &mut child, most);
    assert!(matches!(child.try_wait(), Ok(None)));
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn a_run_that_cannot_start_says_so() {
    let (_dir, mut t, out, _) = case("mt-nostart", "p", &["--head"]);
    t.claude = "/nonexistent/claude".to_owned();
    assert_eq!(
        cli(
            &words(&["run", &out.display().to_string(), "--runs", "1"]),
            &t
        )
        .code,
        2
    );
    let root = out.parent().unwrap().display().to_string();
    assert_eq!(cli(&words(&["run-all", &root, "--runs", "1"]), &t).code, 2);
}

// Runs `run-all` on `root`, one run a case.
fn run_all(t: &Trial, root: &Path, more: &[&str]) -> crate::Reply {
    let root = root.display().to_string();
    let mut args = words(&["run-all", &root, "--runs", "1"]);
    args.extend(words(more));
    cli(&args, t)
}

// Catches a dear trial started with nobody told, one laid out in two folders priced without what the other spent or has still to run, and a `--told` that is no time gone by.
// Asserts WORK_PRICED_BEFORE_START.replay_trial_priced.
#[test]
fn a_trial_of_a_point_is_told_first_with_its_parts_together() {
    let (top, t, out, _) = case("mt-price", "p", &["--head"]);
    let arm = |name: &str| top.join(format!("standalone-s1-{name}"));
    std::fs::create_dir(arm("with")).unwrap();
    std::fs::rename(&out, arm("with").join("c")).unwrap();
    // the checkout goes by its case's place, so the moved case gets one
    std::fs::create_dir(super::super::case::arm_checkout(&arm("with").join("c"), "")).unwrap();
    let done = arm("without").join("c");
    std::fs::create_dir_all(&done).unwrap();
    std::fs::write(done.join("meta.json"), "{}").unwrap();
    std::fs::write(done.join("run-1.json"), r#"{"total_cost_usd": 10.0}"#).unwrap();
    // two more wait in that folder, none of them begun
    for n in ["d", "e"] {
        std::fs::create_dir(arm("without").join(n)).unwrap();
        std::fs::write(arm("without").join(n).join("meta.json"), "{}").unwrap();
    }
    // 10 dollars spent, 10 to come here and 20 there, of the 40 a point takes where no log tells
    let got = run_all(&t, &arm("with"), &[]);
    assert_eq!(got.code, 2);
    let said =
        "1 run(s) to start, at most 2 at once: about 0.25 points of the week (10.00 dollars)";
    assert!(got.stderr.contains(said), "{}", got.stderr);
    assert!(got.stderr.contains(
        "1 run(s) finished for 0.25 points and 3 to come: about 1.00 points.\nNOTHING IS STARTED"
    ));
    for no in ["yes", "2999-01-01T00:00:00Z"] {
        let got = run_all(&t, &arm("with"), &["--told", no]);
        assert!(got.stderr.contains("not a UTC time gone by"), "{no}");
    }
    assert!(!arm("with").join("c/run-1.json").exists());
    let got = run_all(&t, &arm("with"), &["--told", "2026-12-31T00:00:00Z"]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    assert!(arm("with").join("c/run-1.json").exists());
}

// Catches a first run priced at nothing: with none finished, its recorded run's tokens tell.
// Asserts WORK_PRICED_BEFORE_START.replay_trial_priced.
#[test]
fn a_first_run_is_priced_by_its_recorded_one() {
    let (top, t, out, _) = case("mt-first", "p", &["--head"]);
    let recorded = meta(&out)["recorded"].as_str().unwrap().to_owned();
    let usage = json!({"input_tokens": 2_000_000, "cache_read_input_tokens": 10_000_000, "output_tokens": 900_000});
    let call =
        json!({"type": "assistant", "message": {"id": "m", "model": "opus", "usage": usage}});
    lines(Path::new(&recorded), &[call]);
    // at Sonnet's price, 2.5, 0.1 and 10 dollars a million: 15, and 2.6 times that
    let got = run_all(&t, &top, &[]);
    assert_eq!(got.code, 0, "{}", got.stderr);
    std::fs::remove_file(out.join("run-1.json")).unwrap();
    let root = top.display().to_string();
    let got = cli(&words(&["run-all", &root, "--runs", "2"]), &t);
    assert!(got.stderr.contains("(78.00 dollars)"), "{}", got.stderr);
}

// Catches a run started on an overloaded machine, and one held for ever by an overload long over.
// Asserts WORK_PRICED_BEFORE_START.replay_trial_priced.
#[test]
fn no_run_starts_while_the_machine_is_overloaded() {
    let (top, t, out, _) = case("mt-full", "p", &["--head"]);
    let common = karo_text::layout::common_dir(&t.clone).unwrap();
    let note = karo_text::names::lane_dir(&common).join(karo_text::names::OVERLOAD);
    std::fs::create_dir_all(note.parent().unwrap()).unwrap();
    let last = |ago: f64| {
        let text = json!({"last": super::super::price::now() - ago}).to_string();
        karo_os::file_swap::put(&note, text.as_bytes()).unwrap();
    };
    last(0.0);
    std::thread::scope(|s| {
        let ran = s.spawn(|| run_all(&t, &top, &[]));
        std::thread::sleep(std::time::Duration::from_millis(40));
        let begun = out.join("run-1.json").exists();
        last(400.0);
        assert_eq!(ran.join().unwrap().code, 0);
        assert!(!begun);
    });
    assert!(out.join("run-1.json").exists());
}

// Catches three replays a trial where it is three in all: a run waits while other trials hold every place.
// Asserts WORK_PRICED_BEFORE_START.replay_trial_priced.
#[test]
fn the_places_are_shared_by_every_trial() {
    let (top, t, out, _) = case("mt-places", "p", &["--head"]);
    let common = karo_text::layout::common_dir(&t.clone).unwrap();
    let take = || super::super::price::place(&common, 3).unwrap();
    let others = [take(), take(), take()];
    assert!(others.iter().all(Option::is_some) && take().is_none());
    std::thread::scope(|s| {
        let ran = s.spawn(|| run_all(&t, &top, &[]));
        std::thread::sleep(std::time::Duration::from_millis(40));
        let begun = out.join("run-1.json").exists();
        drop(others);
        assert_eq!(ran.join().unwrap().code, 0);
        assert!(!begun);
    });
    assert!(out.join("run-1.json").exists());
}
