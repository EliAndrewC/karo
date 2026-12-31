// The category table: which kind of work each make target's minutes are booked to.

// Each make target, and each `karo-gate.sh rust <cmd>`, which `karo_base::make::invoked` reads as `rust-<cmd>`, with the bucket that
// its minutes go to. The writer sets a Bash call's `cat` by this table, and the readers book a line by its `make` field through
// [`bucket_of`], so moving a target to another row books past logs anew as well. A target in no row is `other`, and `make
// task-time` lists those by name. Compiling has no row: it is part of a test run, told by that run's `Phase` lines and booked by
// the readers.
pub const BUCKETS: [(&str, &[&str]); 7] = [
    // TESTS: what checks a change while it is being worked on - the test and static checks, the crates' tests, and the gate's own
    // forms of them for one crate. Each `rust-` command is named and none is taken by that prefix, since `rust-hamlet` is a
    // counting run. `test-file` is no longer a target and stands for past logs.
    (
        "tests",
        &[
            "quick",
            "test-file",
            "static",
            "format",
            "rust-test",
            "hooks-test",
            "counters-inert",
            "test-times",
            "rust-cover",
            "rust-lint",
            "rust-format",
            "rust-test-counters",
            "rust-dead",
            "rust-uncovered",
            "rust-test-times",
            "preflight",
            "rust-tooling",
            "page-check",
            "parts-sweep",
            // a failure reproduced under load, whose loops are test runs
            "under-load",
        ],
    ),
    // GATE: the whole gate and what holds a push or a landing on it - `done` and its paired and idle forms, the wait on it, the
    // cohorts, a gated push's conditions and the push's work-budget review. `push-checks` is a command of the gate's own and no
    // make target.
    (
        "gate",
        &[
            "done",
            "verify",
            "verify-wait",
            "idle-tests",
            "push-checks",
            "gated-check",
        ],
    ),
    // LAND: a landing and its stop.
    ("land", &["land", "land-batch", "land-tooling", "land-stop"]),
    // REVIEW: a plan's review, a check's bundle and what is owed one, a check's verdict and its arbiter, and the filter of what
    // goes to the GM: the time that reviews cost the session around their agents.
    (
        "review",
        &[
            "plan-delta",
            "plan-verdict",
            "decide",
            "check-bundle",
            "claims-bundle",
            "arbiter-bundle",
            "modal-bundle",
            "claims-owed",
            "claims-triage",
            "claims-triaged",
            "claims-checked",
            "claims-report",
            "claims-report-only",
            "claims-known",
            "claims-carry",
            "claims-coverage",
            "impl-check",
            "modal-triage",
            "modal-triaged",
            "modal-prepass",
            "review-verdict",
            "review-accept",
            // the settlement-review's paired gate's state (green, running or red): a query about a review, no gate run of its own
            "review-paired-gate",
            "review-census",
            "review-cost",
            "ledger-owed",
            "check-closed",
            "accept",
            "arbiter-ask",
            "arbiter-ruled",
            "arbiter-nit",
            "arbiter-fix-done",
            "arbiter-fix-declined",
            "gm-escalated",
            "step-back",
        ],
    ),
    // DOCS: what builds a page that someone reads.
    (
        "docs",
        &[
            "docs",
            "make-docs",
            "feature-report",
            "where-time",
            "task-time",
        ],
    ),
    // FEATURE STEP: the bookkeeping of a feature and its tasks.
    (
        "feature step",
        &[
            "tick",
            "claim",
            "task-start",
            "task-add",
            "set-down",
            "plan-archive",
            "use-feature",
            "open-features",
            // the earlier name of `open-features`, for past logs
            "speckit-todo",
            // the trial form's targets, dropped by 502 T20, for past logs
            "trial",
            "trial-review",
        ],
    ),
    // OTHER: every target not above, and a Bash call with none - `bucket_of`'s fallback, never a row.
    ("other", &[]),
];

// The rows that are the project's own targets: `minutes-<bucket>` of its names, for each bucket of [`BUCKETS`] that has one. A target that
// draws one thing to see the change just made is a test there; the sweep after it, which the landing's gate reads, is under gate.
static PROJECT: karo_project::Kept<Vec<(&str, Vec<&str>)>> = karo_project::Kept::new(|| {
    let names = karo_project::here();
    let key = |bucket: &str| format!("minutes-{}", bucket.replace(' ', "-"));
    let rows = BUCKETS.iter();
    rows.map(|(bucket, _)| (*bucket, names.list_or_own(&key(bucket))))
        .collect()
});

// The bucket that a make target's minutes go to: its row of [`BUCKETS`] or of the project's own, else `other`, so that no minutes are dropped.
#[must_use]
pub fn bucket_of(target: &str) -> &'static str {
    let own = BUCKETS.iter().find(|(_, all)| all.contains(&target));
    let project = || PROJECT.iter().find(|(_, all)| all.contains(&target));
    own.map(|(bucket, _)| *bucket)
        .or_else(|| project().map(|(bucket, _)| *bucket))
        .unwrap_or("other")
}
