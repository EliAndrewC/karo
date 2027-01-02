// `prepare`: a case built at the commit its run was at, and what is said where it is no fair re-run.

use serde_json::json;

use super::{case, cli, git, lines, meta, transcript, words, world, Trial};

#[test]
fn prepare_builds_a_case_at_head_with_the_tested_model() {
    let (_dir, t, out, got) = case(
        "mt-prepare",
        "read /karo/specs/x, /karo/map-data/z and /karo/.worktrees/other/karo/y",
        &["--head", "--omit-claude-md", "yes"],
    );
    assert_eq!(got.code, 0, "{}{}", got.stdout, got.stderr);
    let tree = super::super::case::arm_checkout(&out, "");
    let there = tree.display();
    assert_eq!(
        std::fs::read_to_string(out.join("prompt.txt")).unwrap(),
        format!("read {there}/specs/x, {there}/map-data/z and {there}/karo/y")
    );
    assert_eq!(
        std::fs::read_to_string(out.join("recorded-reply.md")).unwrap(),
        "CLEAR and OK and OK"
    );
    let m = meta(&out);
    assert_eq!(
        m["commit"].as_str().unwrap(),
        git(&t.clone, &["rev-parse", "HEAD"])
    );
    assert_eq!(m["model"], "sonnet");
    assert_eq!(m["omitClaudeMd"], true);
    let agent = std::fs::read_to_string(tree.join(".claude/agents/spec-fidelity.md")).unwrap();
    assert!(agent.contains("model: sonnet\nomitClaudeMd: true\n---"));
    let again = cli(
        &words(&[
            "prepare",
            m["recorded"].as_str().unwrap(),
            &out.display().to_string(),
            "--head",
            "--model",
            "other",
            "--omit-claude-md",
            "no",
            "--as-subagent",
        ]),
        &t,
    );
    assert_eq!(again.code, 0);
    assert_eq!(meta(&out)["omitClaudeMd"], false);
    assert_eq!(meta(&out)["as_subagent"], true);
}

// A run recorded in a session clone `/karo/.clones/<name>` names no tree, even where a stale repository is left under the main
// checkout's `.clones/`, so its case is read at the trial tree's own HEAD of the time, which is a guess and said to be one.
#[test]
fn a_run_recorded_in_a_session_clone_is_read_at_the_trial_tree_s_head() {
    let (top, t) = world("mt-commit");
    let main = top.join("m");
    let stale = main.join(".clones/judged");
    let (from, to) = (main.display().to_string(), stale.display().to_string());
    git(&main, &["clone", "-q", &from, &to]);
    git(
        &stale,
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "stale",
        ],
    );
    let head = git(&t.clone, &["rev-parse", "HEAD"]);
    assert_ne!(head, git(&stale, &["rev-parse", "HEAD"]));
    let tr = transcript(&top, "/karo/.clones/judged/specs/x");
    let mut rs = super::super::records_of(&tr);
    rs[0]["timestamp"] = json!("2999-01-01T00:00:00Z");
    rs[0]["cwd"] = json!("/karo/.clones/judged");
    lines(&tr, &rs);
    let out = top.join("case");
    let (a, b) = (tr.display().to_string(), out.display().to_string());
    let got = cli(&words(&["prepare", &a, &b]), &t);
    assert_eq!(got.code, 1, "{}{}", got.stdout, got.stderr);
    assert_eq!(meta(&out)["commit"].as_str().unwrap(), head);
}

// The commit given by hand, which reads no reflog, and one that names nothing.
#[test]
fn prepare_takes_the_commit_by_hand_and_refuses_one_that_names_nothing() {
    let (top, t) = world("mt-at");
    let head = git(&t.clone, &["rev-parse", "HEAD"]);
    let tr = transcript(&top, "/karo/.worktrees/judged/specs/x");
    let mut rs = super::super::records_of(&tr);
    rs[0]["timestamp"] = json!("2999-01-01T00:00:00Z");
    rs[0]["cwd"] = json!("/karo/.worktrees/judged");
    lines(&tr, &rs);
    let a = tr.display().to_string();
    let by_hand = top.join("case2");
    let c = by_hand.display().to_string();
    assert_eq!(
        cli(&words(&["prepare", &a, &c, "--at", &head[..9]]), &t).code,
        0
    );
    assert_eq!(meta(&by_hand)["commit"].as_str().unwrap(), head);
    assert_eq!(
        cli(&words(&["prepare", &a, &c, "--at", "nosuchrev"]), &t).code,
        2
    );
}

#[test]
fn prepare_names_what_is_not_a_fair_re_run() {
    let (top, t, out, got) = case("mt-unfair", "/tmp/not-nothing-here/x", &["--head"]);
    assert_eq!(got.code, 1);
    assert!(got
        .stdout
        .contains("MISSING (not a fair re-run): /tmp/not-nothing-here/x"));
    assert_eq!(meta(&out)["missing"][0], "/tmp/not-nothing-here/x");
    let bundle = karo_os::tempdir::TempDir::new("gate-mt-bundle");
    std::fs::create_dir_all(bundle.join("deep")).unwrap();
    std::fs::write(bundle.join("deep/MANIFEST.md"), "x").unwrap();
    let tr = transcript(
        &top,
        &format!(
            "{} and {}/deep/MANIFEST.md",
            bundle.display(),
            bundle.display()
        ),
    );
    let b2 = top.join("case2");
    let got = cli(
        &words(&[
            "prepare",
            &tr.display().to_string(),
            &b2.display().to_string(),
            "--head",
        ]),
        &t,
    );
    let _ = cli(
        &words(&[
            "prepare",
            &tr.display().to_string(),
            &b2.display().to_string(),
            "--head",
        ]),
        &t,
    );
    std::fs::remove_dir_all(&bundle).unwrap();
    assert_eq!(got.code, 1);
    assert!(got
        .stdout
        .contains("CHANGED SINCE the run (not a fair re-run)"));
    assert!(std::fs::read_to_string(b2.join("prompt.txt"))
        .unwrap()
        .contains(&b2.join("inputs").display().to_string()));
    assert!(b2
        .join("inputs")
        .join(bundle.file_name().unwrap())
        .join("deep/MANIFEST.md")
        .is_file());
}

#[test]
fn prepare_fails_cleanly_outside_a_repository() {
    let top = crate::checks::scratch("mt-norepo");
    let t = Trial {
        clone: top.join("no"),
        projects: top.join("p"),
        claude: "x".to_owned(),
        tools: top.join("tools"),
    };
    let tr = transcript(&top, "p");
    assert_eq!(
        cli(
            &words(&[
                "prepare",
                &tr.display().to_string(),
                &top.join("o").display().to_string()
            ]),
            &t
        )
        .code,
        2
    );
}
