## A daily look back that reads numbers, with a cheap reader first (2026-12-31, F537.T04, `checklist_read_cheaply`)

- **Weighed**: whether the look back that failed before should be tried again. `make rule-history` prints no earlier attempt at this rule. The first try, of which the GM says over 80 in 100 did harm
  (`specs/open/features/537-process-reviewer/request.md`), asked agents for improvements and had no measurements; the hourly step-back, stopped on 2026-10-21, was a second kind of look
  (`docs/process/audits/hourly-step-back.md`).
- **Weighed**: where it belongs, by `docs/process/placement-checklist.md`. `TARGET_TIME_RATCHETED` holds a target to a number pinned beforehand and its look counts what a task did needlessly;
  `BUILDER_STEP_WEIGHED` weighs a step before it is let in; `STOP_HOOKS_TIME_BUDGET` and `COORDINATOR_KEPT_AWAKE` are alarms at the moment; `DECISION_REMEASURED_AT_TRIGGER` looks at one change. Each
  answered no to both questions: none sets a step beside what it should take, and changing one weighs no other again.
- **Weighed**: how others do it was not looked up: the shape is the GM's.
- **Taken**: `expected_time_blind`, `wide_gap_flagged`, `run_after_a_days_tasks`, `checklist_read_cheaply` and `one_judge_a_figure`, which the plan's D1, D2, D4 and D5 settle. The programs behind the first
  three come with F537.T03, T02 and T01, the last with F537.T06.
- **Taken**: six questions on tasks and five on promotions. Validation's come with F537.T07.
- **Taken**: the cheap reader has no commands and is told to read no code, so that it cannot explain a slow step away. The stronger one has both.
- **Rejected**: a third word for a question that the report cannot answer: it stands as `FINE not told:` with what is missing. Calling it wrong would start the stronger agent on every such day.
- **Rejected**: questions on crates compiled for nothing, red checks and waits: the four-hourly look judges them.
- **Rejected**: an agent of the stronger kind for each finding: in the trial two findings had causes that one reading of the same log gave.
- **Reopens**: over half of the last ten tasks filed did not lower their figure; or F537.T05 finds that the cheap reader passed a line that was wrong.
- **Measurements**:
  - `2026-12-31T20-23-00Z`: the fault put into a page of real steps was called wrong by the cheap reader in 2 of 2 readings, and its 3 sound lines fine in both. The stronger one, given 8 findings, went to
    the log and said that the line's count was false: 0.6 s, not 6.4. It took 292 s and 1.4 million tokens, a cheap reader 11 to 15 s and 27,500 to 29,900.
