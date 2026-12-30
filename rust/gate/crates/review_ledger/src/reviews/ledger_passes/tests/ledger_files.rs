// The ledger's files: what a commit carries, the month folder, a day's filter, no ledger, and a standalone hand-in.

use super::*;

// `git <args>` in `root`, its stdout.
fn git_out(root: &Path, args: &[&str]) -> String {
    let mut ask = std::process::Command::new("git");
    let o = karo_os::spawn::output(ask.args(args).current_dir(root)).unwrap();
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn a_commit_carries_only_its_own_rows() {
    // two spec cycles side by side in one clone; the other's row is written and left uncommitted first
    let log = [
        pass("spec-fidelity", "c1", "MODE 2: one cycle", &json!({})),
        pass(
            "spec-fidelity",
            "o1",
            "MODE 2: the other",
            &json!({"wall": "6 s"}),
        ),
    ];
    let (_d, env) = world("own-commit", &log);
    let repo = env.cwd.clone();
    gits(
        &repo,
        "git add .tooling/logs/review-ledger.md && git commit -qm base",
    );
    let other = cli(
        &args(
            &[
                &L[..],
                &["--write", "the other's", "--by-hand", "--agent", "o1"],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(other.stdout, "ledger-owed: 1 row(s) written for every session; 1 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let got = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "mine",
                    "--by-hand",
                    "--agent",
                    "c1",
                    "--commit",
                    "467 T42: my rows",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(got.code, 0, "{}", got.stderr);
    let said = got.stdout.contains("1 row(s) written") && got.stdout.contains("committed as ");
    assert!(said, "{}", got.stdout);
    let committed = git_out(&repo, &["show", "HEAD:.tooling/logs/review-ledger.md"]);
    let mine = committed.contains("| applied or filed as mine");
    assert!(mine, "{committed}");
    assert!(!committed.contains("the other's"), "{committed}");
    assert!(committed.starts_with(HEAD), "{committed}");
    assert_eq!(
        git_out(&repo, &["log", "-1", "--format=%s"]),
        "467 T42: my rows\n"
    );
    // the other cycle's row stays in the tree, after the committed text, unstaged
    let tree = ledger(&env);
    let kept = tree.starts_with(&committed) && tree[committed.len()..].contains("the other's");
    assert!(kept, "{tree}");
    assert_eq!(git_out(&repo, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(
        git_out(&repo, &["diff", "--name-only"]),
        ".tooling/logs/review-ledger.md\n"
    );
    // nothing owed: nothing committed
    let none = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "mine",
                    "--by-hand",
                    "--agent",
                    "c1",
                    "--commit",
                    "x: y",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    // (the other's pass is answered by its row in the tree, though uncommitted)
    assert_eq!(
        none.stdout,
        "ledger-owed: 0 row(s) written for every session\n"
    );
    assert_eq!(
        git_out(&repo, &["log", "-1", "--format=%s"]),
        "467 T42: my rows\n"
    );
    // a commit with no write is refused
    let alone = cli(&args(&[&L[..], &["--commit", "x: y"]].concat()), &env);
    assert!(
        alone.code == 2 && alone.stderr.contains("--commit commits a --write's rows"),
        "{}",
        alone.stderr
    );
}

// The default ledger is the folder of month files: a row written goes to its own month's file, opened with the table's head, and the
// folder is read back whole, so the pass is owed no more.
#[test]
fn the_default_ledger_is_the_folder_of_month_files() {
    let log = [pass(
        "quote-check",
        "a1",
        "Check /tmp/karo-check/q1/ please",
        &json!({}),
    )];
    let (_d, env) = world("folder", &log);
    std::fs::remove_file(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    let october = karo_records::ledger::folder::head("2026-10", 1);
    put(&env.cwd, ".tooling/logs/review-ledger/2026-10.md", &october);
    let got = cli(&args(&["--write", "the folder"]), &env);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let month = env.cwd.join(".tooling/logs/review-ledger/2026-11.md");
    let text = std::fs::read_to_string(&month).unwrap();
    let opened = text.starts_with(&karo_records::ledger::folder::head("2026-11", 1));
    assert!(opened, "{text}");
    assert!(text.contains("| applied or filed as the folder"), "{text}");
    let again = cli(&args(&["--refuse"]), &env);
    assert_eq!(again.code, 0, "{}{}", again.stdout, again.stderr);
}

#[test]
fn a_day_filters_the_passes_listed_refused_and_written() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let on = |date: &str, agent: &str, wall: &str| {
        pass(
            "glyph-check",
            agent,
            &format!("of {date}"),
            &json!({"date": date, "wall": wall}),
        )
    };
    let log = [
        on("2026-11-01", "b1", "5 s"),
        on("2026-11-02", "b2", "6 s"),
        on("2026-11-03", "b3", "7 s"),
    ];
    let (_d, env) = world("before", &log);
    let asked = |more: &[&str]| {
        let ledger = ["--ledger", ".tooling/logs/review-ledger.md"];
        cli(
            &args(&[&ledger[..], &["--before", "2026-11-03"], more].concat()),
            &env,
        )
    };
    let brief = asked(&["--brief"]).stdout;
    let head = "ledger-owed: 2 check pass(es)";
    assert_eq!(&brief[..head.len()], head);
    assert!(brief.contains("`make ledger-owed BEFORE=2026-11-03` lists them"));
    assert_eq!(asked(&["--refuse", "--filing"]).code, 1);
    let wrote = asked(&["--write", "a note", "--by-hand"]);
    assert_eq!(wrote.code, 0, "{}", wrote.stderr);
    assert_eq!(asked(&["--refuse", "--filing"]).code, 0);
    let rows = std::fs::read_to_string(env.cwd.join(".tooling/logs/review-ledger.md")).unwrap();
    let has = |day: &str| rows.contains(&format!("of {day}"));
    assert_eq!(
        ["2026-11-01", "2026-11-02", "2026-11-03"].map(has),
        [true, true, false]
    );
}

#[test]
fn a_filing_is_named_beside_its_refusal_alone() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
    let (_d, env) = world("filing-usage", &[]);
    let got = cli(&args(&["--filing"]), &env);
    assert_eq!(got.code, 2);
    assert!(got.stderr.contains("--filing says whose --refuse it is"));
}

// Catches the hand-ins of 2026-12-26, whose build was older than the ledger's move: they found no ledger at the old path and wrote
// every pass since October there as their own.
// Asserts CHECK_PASS_OWES_LEDGER_ROW.no_ledger_no_write.
#[test]
fn no_ledger_where_the_run_looks_is_said_and_nothing_is_written() {
    let log = [pass("quote-check", "a1", "Check it", &json!({}))];
    let (_d, env) = world("moved", &log);
    let old = "docs/records/review-ledger";
    let runs: [&[&str]; 4] = [
        &["--write", "x"],
        &["--write-plan-reviews"],
        &["--refuse"],
        &[],
    ];
    // no folder there, then a folder that holds no month file
    for _ in 0..2 {
        for run in runs {
            let got = cli(&args(&[&["--ledger", old], run].concat()), &env);
            assert_eq!(got.code, 1, "{run:?}");
            assert!(
                got.stderr.contains("no review ledger at "),
                "{}",
                got.stderr
            );
            assert!(karo_records::ledger::folder::files(&env.cwd.join(old)).is_empty());
        }
        std::fs::create_dir_all(env.cwd.join(old)).unwrap();
    }
    // nothing owed: nothing to say
    let none = ["--ledger", old, "--write", "x", "--before", "2026-01-01"];
    assert_eq!(cli(&args(&none), &env).code, 0);
}

// Catches a standalone hand-in writing every session's owed passes as its own, since its records' directory carries no feature number.
// Asserts CHECK_PASS_OWES_LEDGER_ROW.own_tasks_only.
#[test]
fn a_standalone_hand_in_writes_its_own_tasks_passes_alone() {
    let review =
        |t: &str| format!("MODE 4: PLAN REVIEW - feature standalone-tasks, task {t} (one)");
    let log = [
        pass("spec-fidelity", "o7", &review("S7"), &json!({})),
        pass(
            "message-check",
            "m7",
            "guard-messages of S7",
            &json!({"wall": "6 s"}),
        ),
        pass(
            "spec-fidelity",
            "o8",
            &review("S8"),
            &json!({"wall": "7 s"}),
        ),
        pass(
            "escalation-check",
            "a1",
            "Judge this draft",
            &json!({"wall": "8 s"}),
        ),
    ];
    let (d, env) = world("standalone", &log);
    for t in ["S7", "S8"] {
        let task = format!("---\nid: {t}\ntitle: one\n---\n");
        put(
            &env.cwd,
            &format!("specs/open/standalone-tasks/{t}.md"),
            &task,
        );
    }
    // S7's builder holds the pool tree its message-check was dispatched from
    let held = json!({"utc": "2026-11-01T10:00:00Z", "event": "take", "tree": "/pool/b1", "detail": "standalone S7"});
    put(&env.cwd, ".git/builder-pool.log", &format!("{held}\n"));
    let sub = d.join("home/.claude/projects/p/s/subagents");
    let line = |v: serde_json::Value| format!("{v}\n");
    let opens = |text: &str| {
        line(
            json!({"type": "user", "timestamp": "2026-11-01T11:00:00Z", "message": {"content": text}}),
        )
    };
    put(&sub, "agent-m7.jsonl", &opens("guard-messages"));
    put(
        &sub,
        "agent-m7.meta.json",
        &line(json!({"parentAgentId": "b7"})),
    );
    put(
        &sub,
        "agent-b7.jsonl",
        &opens("BUILDER-BRIEF TREE=/pool/b1"),
    );
    let hand_in = [
        &L[..],
        &["--write", "specs/open/standalone-tasks/ (its hand-in)"],
        &["--landing", "standalone-tasks", "--tasks", "S7"],
    ]
    .concat();
    let got = cli(&args(&hand_in), &env);
    assert_eq!(got.code, 0, "{}", got.stderr);
    let said = "ledger-owed: 2 row(s) written for standalone-tasks S7; 2 pass(es) not traced to it";
    assert!(got.stdout.contains(said), "{}", got.stdout);
    let rows = ledger(&env);
    let named = ["task S7", "guard-messages", "task S8", "Judge this"].map(|n| rows.contains(n));
    assert_eq!(named, [true, true, false, false], "{rows}");
}
