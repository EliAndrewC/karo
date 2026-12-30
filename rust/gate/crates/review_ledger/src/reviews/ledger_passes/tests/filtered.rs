// A write filtered to the passes it names.

use super::*;

// A write by hand filtered to one cycle's passes - by the prompt's head (`--subject`, `make ledger-owed SUBJECT=`) or by agent ids
// (`--agent`, `AGENT=`) - writes those under its words and leaves the session's other owed passes owed, so a spec-cycle or tier-cycle
// agent can write its own rows beside the session's.
#[test]
fn a_filtered_write_takes_only_the_passes_it_names() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let prompt_head = format!(
        "MODE review: CLONE=/c BATCH=lane-9 BUNDLE=/b.md {}",
        "x ".repeat(60)
    );
    let logged: String = prompt_head
        .chars()
        .take(100)
        .collect::<String>()
        .trim()
        .to_owned();
    let log = [
        pass("spec-fidelity", "c1", &logged, &json!({})),
        pass("spec-fidelity", "c2", &logged, &json!({"wall": "6 s"})),
        pass(
            "quote-check",
            "o1",
            "Check /tmp/karo-check/q1/ please",
            &json!({}),
        ),
        pass(
            "spec-fidelity",
            "o2",
            "MODE review: CLONE=/c BATCH=lane-8",
            // its own cost cells, so that no row written for the cycle's passes can answer it
            &json!({"wall": "7 s"}),
        ),
    ];
    let (_d, env) = world("filtered", &log);
    // the cycle's whole prompt head, longer than the logged 100 characters, with a line after it
    let head = format!("{prompt_head}\nthe rest of the prompt");
    let got = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "the tier review of lane-9",
                    "--by-hand",
                    "--subject",
                    &head,
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(got.stdout, "ledger-owed: 2 row(s) written for every session; 2 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let text = ledger(&env);
    let ours = text.matches("the tier review of lane-9").count();
    assert_eq!(ours, 2, "{text}");
    // a head shorter than the logged subject is its prefix; the other cycle's pass (lane-8) is no prefix match
    let none = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "w",
                    "--by-hand",
                    "--subject",
                    "MODE review: CLONE=/c BATCH=lane-9",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(none.stdout, "ledger-owed: 0 row(s) written for every session; 2 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let by_id = cli(
        &args(
            &[
                &L[..],
                &["--write", "the session's", "--by-hand", "--agent", "o1 o2"],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(
        by_id.stdout,
        "ledger-owed: 2 row(s) written for every session\n"
    );
    let listed = cli(&args(&L), &env);
    assert_eq!(listed.stdout, "");
}

// A write whose place is a feature's specs directory goes by that feature's trace, but not where a filter names its passes: a pass the
// trace does not reach is written all the same (S1340).
#[test]
fn a_filtered_write_is_not_narrowed_by_the_feature_its_place_names() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let log = [pass("quote-check", "q1", "CLOSE-OUT 519 T86 X", &json!({}))];
    let (_d, env) = world("filtered-place", &log);
    let place = ["--write", "specs/open/features/449-x/", "--by-hand"];
    let head = ["--subject", "CLOSE-OUT 519 T86"];
    let got = cli(&args(&[&L[..], &place, &head].concat()), &env);
    assert_eq!(
        got.stdout,
        "ledger-owed: 1 row(s) written for every session\n"
    );
}

#[test]
fn a_filter_is_refused_without_a_write() {
    let (_d, env) = world("filter-alone", &[]);
    let got = cli(&args(&[&L[..], &["--subject", "x"]].concat()), &env);
    assert_eq!(got.code, 2);
    assert!(
        got.stderr
            .contains("--subject and --agent filter a --write"),
        "{}",
        got.stderr
    );
}

// An owed pass logged under the harness's frame line is read again from its unit's transcript, since no `SUBJECT=` would take the frame:
// the write by its close-out's head takes it, its row under the task's own line; one whose transcript is gone keeps the frame and stays
// owed.
#[test]
fn a_pass_logged_under_the_harness_frame_is_taken_by_its_task_head() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let framing = "[Workflow harness \u{2014} computed task] The task text below was computed at runtime by a workflow script.";
    let log = [
        pass("process-format", "f1", framing, &json!({})),
        pass("process-format", "gone", framing, &json!({"wall": "6 s"})),
    ];
    let (d, env) = world("framed", &log);
    let prompt = format!("{framing} The computed task text follows:\n  CLOSE-OUT 495 T46 X format1\n  Read the bundle.");
    put(
        &d.join("home/.claude/projects/p"),
        "s/subagents/workflows/wf_r/agent-f1.jsonl",
        &transcript(&json!(prompt), "PASS"),
    );
    let got = cli(
        &args(
            &[
                &L[..],
                &[
                    "--write",
                    "the close-out of 495 T46",
                    "--by-hand",
                    "--subject",
                    "CLOSE-OUT 495 T46 X",
                ],
            ]
            .concat(),
        ),
        &env,
    );
    assert_eq!(got.stdout, "ledger-owed: 1 row(s) written for every session; 1 pass(es) outside --subject/--agent stay owed for their own writes (464 T87)\n");
    let text = ledger(&env);
    let row = text.contains("| process-format | CLOSE-OUT 495 T46 X format1 |");
    assert!(row, "{text}");
    assert!(cli(&args(&L), &env).stdout.contains(framing));
}
