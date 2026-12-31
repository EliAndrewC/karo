I'm writing the list now: `owed` and `record` have no crate folder in this worktree, so their two lines come from the descriptions in `rust/gate/CLAUDE.md`.

`test:rust/gate/crates/land_carry` | It is known whether the one crate's unit tests pass, and so whether a builder's commit is carried onto a tree, main is taken into `staging` and a landed change is taken back out as they require.
`test:rust/gate/crates/land_filing` | It is known whether the one crate's unit tests pass, and so whether filings onto `staging` and `develop` behave as they require.
`test:rust/gate/crates/land_hand_in` | It is known whether the one crate's unit tests pass, and so whether a builder's finished work is handed in, or refused, as they require.
`test:rust/gate/crates/land_run` | It is known whether the one crate's unit tests pass, and so whether one task or several are landed, or refused with every reason said together, as they require.
`test:rust/gate/crates/lane` | It is known whether the one crate's unit tests pass, and so whether the landing lane's commands, status, holds and reports of open work behave as they require.
`test:rust/gate/crates/lane_batch` | It is known whether the one crate's unit tests pass, and so whether a batch of changes is formed, checked, blamed for a failure, halved, ejected from and landed as they require.
`test:rust/gate/crates/lane_dispatch` | It is known whether the one crate's unit tests pass, and so whether the lane starts, offers, settles and files its work as they require.
`test:rust/gate/crates/lane_flow` | It is known whether the one crate's flow test passes, and so whether the landing lane's real steps work together from its command line as it requires.
`test:rust/gate/crates/lane_runner` | It is known whether the one crate's unit tests pass, and so whether the landing lane's runner, the correctness tier's runner and their supervision behave as they require.
`test:rust/gate/crates/lane_snapshot` | It is known whether the one crate's unit tests pass, and so whether batches are formed and resumed, and `develop` is carried to main, as they require.
`test:rust/gate/crates/lane_tier` | It is known whether the one crate's unit tests pass, and so whether `develop` is moved to a checked snapshot of `staging`, mended and switched between the branch settings as they require.
`test:rust/gate/crates/lane_watch` | It is known whether the one crate's unit tests pass, and so whether the coordinating session is woken and watched, and the GM's complaints are counted against, as they require.
`test:rust/gate/crates/measure` | It is known whether the one crate's unit tests pass, and so whether the measurement reports, and the check that the tree was held still, say what they require.
`test:rust/gate/crates/measure_lane` | It is known whether the one crate's unit tests pass, and so whether the reports on what the lane, the builders and their builds did over a stretch of work say what they require.
`test:rust/gate/crates/measure_time` | It is known whether the one crate's unit tests pass, and so whether the reports on what tasks' time and spending went to say what they require.
`test:rust/gate/crates/measure_usage` | It is known whether the one crate's unit tests pass, and so whether what each finished task cost in tokens and share of the week's allowance is logged and reported as they require.
`test:rust/gate/crates/measure_where` | It is known whether the one crate's unit tests pass, and so whether the reports on where a feature's time went, with its phases and regressions, say what they require.
`test:rust/gate/crates/owed` | It is known whether the one crate's unit tests pass, and so whether the record checks that a change owes are worked out as they require.
`test:rust/gate/crates/pace` | It is known whether the one crate's unit tests pass, and so whether finished tasks are looked over, reported and answered as they require.
`test:rust/gate/crates/plan` | It is known whether the one crate's unit tests pass, and so whether a plan's sections, obligations, verdicts, review bundle and approach gate are judged as they require.
`test:rust/gate/crates/plan_procedure` | It is known whether the one crate's unit tests pass, and so whether a procedure task is closed, taken, sorted and applied as they require.
`test:rust/gate/crates/process_checks` | It is known whether the one crate's unit tests pass, and so whether process identifiers, reviewer coverage and decisions' self-assessments and quizzes are checked as they require.
`test:rust/gate/crates/record` | It is known whether the one crate's unit tests pass, and so whether the research record's commands are carried out as they require.
`test:rust/gate/crates/review_ledger` | It is known whether the one crate's unit tests pass, and so whether the review ledger records and tells of each check and reviewer as they require.
`test:rust/gate/crates/reviews` | It is known whether the one crate's unit tests pass, and so whether the reasons a feature may not close, the GM-review queue and the guarding of commits behave as they require.
`test:rust/gate/crates/rustc` | It is known whether the one crate's unit tests pass, and so whether the checks of the Rust crates pass and fail code as they require.
`test:rust/gate/crates/split` | It is known whether the one crate's unit tests pass, and so whether the factory's tooling is told apart from the map project, counted and renamed as they require.
`test:rust/gate/crates/task_add` | It is known whether the one crate's unit tests pass, and so whether tasks are filed, moved, tagged and withdrawn as they require.
`test:rust/gate/crates/task_brief` | It is known whether the one crate's unit tests pass, and so whether a builder's brief, queue, run list and hand-in are produced as they require.
`test:rust/gate/crates/task_tick` | It is known whether the one crate's unit tests pass, and so whether tasks are started and ticked, and wording-only changes recognized, as they require.
`test:rust/gate/crates/task_tree` | It is known whether the one crate's unit tests pass, and so whether the builders' trees are taken, kept, released and listed as they require.
`test:rust/gate/crates/trials` | It is known whether the one crate's unit tests pass, and so whether the costs of review checks and subagents, the work budgets and the trials of settings are measured and judged as they require.
