# The process rules read together, 2026-12-31

<!-- PROCESS: DISAGREEING_DOCUMENTS_SETTLED.wrong_one_corrected -->
Kept as its reader wrote it. What became of each finding is in the plan section of S3374 (`specs/open/standalone-tasks/S3374.md`, or `closed/`); findings 5
and 11 and the code of 2 are S3373.

Read: the 203 decisions of the eight parts, whole, and `PROCESS_REVIEWED_DAILY`, which is in the tree and in none of the parts. Code and settings:
`/karo/.worktrees/coordinator` at f8f9c463005. The parts did not fit in one context: parts 1 to 4 had left it when 5 to 8 were read, so a pair with one
rule in each half was found from notes and searches, and a subtle one may be missed. Severity is the reader's judgment.

22 findings: 2 major, 15 minor, 5 theoretical, none critical. By kind: 8 contradictions, 1 ring, 7 said twice, 6 speaking of what is gone.

## Major

### 1. A red promotion puts a change out, or puts none out (contradiction)
- `CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion`: "A red a change caused takes that change back out of `staging`: mend it, hand it in again. No escape."
- `CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion`: "a red there takes the change that altered it back out"
- `BUILDER_STEP_WEIGHED.asked_at_promotion`: "finding is red there and ejects the change that added the step"
- against `RED_BATCH_SEARCH.red_promotion_given_whole`: "a red promotion is not searched, and no change is ejected for it."
- Case: every red promotion. Who follows the first three waits for an eject that never comes, or hands in again what one builder is mending.
- Code today: the fourth holds. `rust/gate/crates/lane_tier/src/snapshot/whole.rs`: "Nothing is searched, probed or ejected". Landed as 28a1174e3cd (F533.T04); the
  lane's log has no `eject` line after 2026-12-30T21:46:02Z.
- Mend: in the three rules, replace the eject by a pointer to `RED_BATCH_SEARCH.red_promotion_given_whole`.

### 2. Trials of a setting are guarded by a count that can now only be nought (speaks of what is gone)
- `SETTING_CHANGED_WITHOUT_TASK.judged_by_kind`: "What must not get worse stands beside it: the price of a finished task and the reds of a hundred handed in."
- against `RED_BATCH_SEARCH.red_promotion_given_whole`, as above.
- Case: any trial. One with its "before" ahead of 2026-12-30T21:46Z and its "after" behind it shows reds falling to nought whatever the setting did; one wholly after it
  compares nought with nought, so a setting that breaks more promotions passes.
- Code today: `rust/gate/crates/trials/src/measure/how_sure/pool.rs`, `weighed`, counts a hand-in red only by an `eject` line whose `why` is `red`. Seven sheets of
  `.settings/sheets/` define the figure as "put out of promotion for a red". Read in the code; no trial was run to show it.
- Mend: count red promotions (the `integrate` repairs whose `why` is `promotion`) for each hundred handed in, on the sheets too, and compare no trial across the change.

## Minor

### 3. Who judges a process rule (contradiction)
- `PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart`: "are judged by `rule-check`, on Sonnet, and never by the plan's reviewer, whose bundle says so and holds none of it."
- against its own `earlier_attempts_printed`: "A plan review's bundle holds the same for each rule its tasks name", its `block_asked`: "the plan's reviewer judges", and
  `REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria`: "Today a plan review's bundle alone does this, for one criterion"
- Case: any planned change of a process rule.
- Code today: `rule-check` judges; the test `the_plan_s_reviewer_is_handed_nothing_of_the_rule` holds it. The three latter texts are out of date.
- Mend: name `rule-check` and its bundle in those three.

### 4. Whether a builder runs a changed guard's suite (contradiction)
- `GUARD_MESSAGE_TERSE.review_owed`: "Promotion runs a changed guard's suite; a builder runs it only to repair a red one."
- against `HOOK_SUITES_RUN_BY_CHANGE.long_suite_refused`: "`make builder-checks` runs a suite where the change touches its `test-` file or shard"
- Case: any builder that changes a guard.
- Code today: `scripts/make/builder-checks.mk` line 165 on runs them. `docs/instructions/builder/common.md` line 61 ("no guard's suite") is out of date in the same way.
- Mend: "`make builder-checks` runs it by itself; nobody runs it by hand", in both.

### 5. A wait is demanded, then refused (ring, with a way out)
- `LIVE_RUN_NOT_ABANDONED.wait_named` and `unwatched_refused` ask for a background wait on a live run (`make verify-wait`, or `tail --pid`).
- against `COORDINATOR_KEPT_AWAKE.one_wake_kept`, which refuses a second background job within its window in a turn that the end of the session's own job opened.
- Case: a job's end opens a turn, the session starts a run in it, and must watch it.
- Code today: `rust/guard/session/src/guards/foreground_hooks/kept.rs` line 32 exempts `wait-for`, `lane-wait` and `watchdog` alone. The way out is the second try at ending the
  turn, which leaves the run unwatched, or `make desk ASK=`. Read in the code, not tried.
- Mend: add `verify-wait` and `tail --pid` to `WAITS`.

### 6. Tasks landed is never an aim, and is what a setting is judged by (contradiction)
- `NO_SINGLE_MEASURE_IS_THE_AIM.evidence_never_aim`: "Tasks closed or landed and lines of code are poor stand-ins"
- against `SETTING_CHANGED_WITHOUT_TASK.judged_by_kind`: "a value is judged on the tasks landed an hour, read by kind"
- Case: every trial of a setting. Neither rule names the other as its exception.
- Code today: `.settings/sheets/general.md` marks the tasks landed an hour "judged by".
- Mend: name the trials of settings, with their guarding figures, as the exception in `evidence_never_aim`.

### 7. A gated push asks for a `tasks.md` that an open feature may not have (contradiction)
- `PAID_CI_RUN_CONDITIONS.feature_complete`: "its directory holds a `tasks.md`" and "Write the `tasks.md`"
- against `TASK_IS_ITS_OWN_FILE.no_list_in_open`: "an open feature has no `tasks.md` and no `tasks-done.md`, and no command makes one."
- Case: a gated push that names an open feature.
- Code today: `rust/gate/crates/ci/src/ci/features.rs` asks for a task, each its own file; its refusal says "no directory with a task". The card and a comment there are out of date.
- Same family: `PLAN_READ_BY_SECTION.records_cut` and `cut_when`, `UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped` and `branch_merges_ruled_alike` still speak of
  these lists in open features.
- Mend: "holds a task" in place of "holds a `tasks.md`"; strike the lists from the four.

### 8. Whether the GM is told of a changed memory limit (contradiction)
- `COMPILER_PLACES_SHARED.limit_lowers_places`: "The session tells the GM and does nothing else."
- against `COORDINATOR_KEPT_AWAKE.woken_only_to_act`, by which a line marked `info`, as a change of the memory limit is, goes in no wake and no prompt.
- Case: each time the limit is lowered for a meeting.
- Code today: the second holds: `measure_sampler/src/measure/sampler/adjust/limit.rs` marks the line `info`, and `docs/process/container.md` line 91 says the session "tells the GM nothing".
- Mend: strike the sentence.

### 9. When the coordinating session may mend code by hand (said twice)
- `COORDINATOR_ONLY_ORCHESTRATES.code_writes` refuses it a write under `rust/` or `scripts/` but by `COORDINATOR_EDIT_OK`.
- `HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit` and `EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it` provide for such mends. Neither side names the other.
- Case: a tool's fault that stops the lane.
- Code today: the guard gives a permit on the escape; `docs/process/hand-edit-checklist.md` does not name it.
- Mend: name in `code_writes` the mends the escape is for, and the escape in the checklist.

### 10. How far a feature's work goes before it is landed (said twice)
- `FEATURE_RUN_UNATTENDED.run_to_landing`: "works through its tasks until the work is on `main`"
- against `DECISION_REMEASURED_AT_TRIGGER.landing_is_a_ticked_box`: "a task has landed when its box is ticked on `develop`", and `COORDINATOR_KEPT_AWAKE.nothing_waits_on_main`:
  "Only validation's own steps wait on `main`."
- Case: a feature whose last task is on `develop` and not yet on `main`: is the session done?
- Code today: waits on `main` are refused, so `develop` holds.
- Mend: "until its tasks are ticked on `develop`".

### 11. The recovery a stop prints is one another guard refuses (contradiction)
- `SYNC_IN_LOCK_BOUNDED.diverged_checkout_stops` gives `git -C /karo reset --hard origin/main` (staged: a detached checkout of `develop`) as the recovery.
- against `SESSION_WRITES_IN_OWN_TREE.named_refused`, by which a write that names the mirror is refused.
- Case: a commit made by mistake in the root checkout.
- Code today: `rust/guard/shared/tree_walk/src/tree/git.rs` counts `reset` and `checkout` as writes; `MAIN_TREE_OK` opens it, and neither the card nor `scripts/sync-with-main.sh` names
  that. The script prints the `origin/main` form alone, wrong for a root that stands at `develop`. Read in the code, not run.
- Mend: print the command with `MAIN_TREE_OK="<reason>"`, in the form the project's layout needs.

### 12. A stalled session's work is set against `main` (speaks of what is gone)
- `STALLED_SESSION_MARKED` calls a HEAD that `main` does not hold unlanded; against `WORK_COMPARED_WITH_DEVELOP.base_from_helper`, by which a tool names no branch itself.
- Case: a stalled session whose work is on `develop` and not yet on `main`.
- Code today: `rust/guard/run_state/src/guards/stall_watchdog_hooks/pass.rs` compares with `staging` where there are tiers. The card is out of date.
- Mend: name the helper's branch in the card.

### 13. A review of a batch, and two agents, that no longer exist (speaks of what is gone)
- `CHECKS_RERUN_ONLY_WHAT_CHANGED.test_fix_keeps_untouched`: "a review's finding of an edge case, a redo, scope or prose"; against `PLAN_REVIEWED_BEFORE_TICK.builder_tier`: "Promotion and
  validation ask no model to read a batch"
- `BUILDER_CONTEXT_CAP.stop_point_split` refuses a builder "a `claims-triage` or `impl-drift`" dispatch; `.claude/agents/` holds neither.
- Case: none arises; a reader looks for a review that is not there.
- Code today: harmless. `context_cap_hooks/split.rs` still names both agents. Whether the fix-up's class table still holds the review's classes was not checked.
- Mend: strike the review's classes from the rule, and the two agents from the rule and the guard, unless the other project still has them.

### 14. Whether a small speed-up's sum is judged (said twice)
- `TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another`: "every speed-up, a small change too, shows the sum of what its work should take, and somebody other than its author judges it."
- against the same rule: "a small one that changes no rule has no judge"; `PROCESS_CHANGE_NAMES_ITS_RULE.one_in_five_judged`: "A speed-up's sum is judged whatever is drawn."; its
  `small_change_judged_at_first_look`: "one that does neither is judged by nobody."
- Case: a small speed-up that changes no rule. Code: not checked.
- Mend: put the exception into the first sentence and into `one_in_five_judged`.

### 15. Who passes the builder count (said twice)
- `MEASURED_MAX_BUILDERS.refused_at_count` lists who passes it; `BUILDER_TREES_FROM_POOL.freed_work_held_again` adds one more: a freed tree goes back "past the builder count."
- Case: the count full, and a task asks again for a tree freed with its work in it. Code: not checked.
- Mend: add it to the list.

### 16. A defect is fixed where it is found, but not by two kinds of worker (contradiction)
- `DEFECTS_FIXED_WHERE_FOUND.fixed_here`: "Three exceptions"
- against `CLOSE_OUT_RUN_BY_SCRIPT.faults_filed_not_fixed`: "never fixed in the close-out", and `LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back`.
- Case: a close-out or a light builder that finds a fault in code. Code: not checked.
- Mend: name both as exceptions.

### 17. Make targets that are gone (speaks of what is gone)
- The static-runs decision's `bare_closing_refused`: "`make closing-checks` with no `T=` is refused. Instead: `make closing-checks T=<task> F=<feature>`."; `reached_runs_counted` and
  `foreground_closing_refused` name it too.
- `TASK_IS_ITS_OWN_FILE.no_list_in_open`: "`make spec-lint` names one"
- Case: whoever types either.
- Code today: `make` answers "No rule to make target" for both, and `scripts/gates/closing-checks.sh` is gone; `static_runs_hooks.rs` still guards the first. The second is
  `karo-gate check spec-lint`.
- Mend: take `closing-checks` out of the three rules and the guard; name the command that exists for the other.

## Theoretical

### 18. The older build slots (said twice)
- `COMPILER_PLACES_SHARED.slots_hold_nothing_back`: "never for one of the older build slots."; against its own `limit_lowers_places` and `GATE_TIME_ATTRIBUTED.compile_by_crate`, which
  still speak of a build slot waited on.
- Code today: `rust/gate/crates/rustc/src/rustc/slot.rs`: each build still holds a slot, and by default "a build waits for its token alone".
- Mend: say once that a slot is held and holds nothing back, and call the waits waits for a compiler place.

### 19. How long an escape's reason must be (said twice)
- `GUARD_ESCAPE_STATES_REASON.reason_floor` (two words and eight characters), `CONFLICT_MARKERS_NEVER_STAGED.file_declares` (two words), `FILE_LINE_CAP.reason_in_file` (40 characters).
- Case: a reason in a file held to the wrong floor. Code: not checked.
- Mend: say in `reason_floor` that a reason written in a file keeps its own floor.

### 20. A workflow call that names no agent type (said twice)
- `AGENT_MODEL_BY_WORK_KIND.scripts_held_alike` lets one read on `sonnet` or `haiku`; `AGENT_WAVE_THROUGH_WORKFLOW.untyped_call_refused` refuses it but for `GP_OK`.
- Code today: both are asked in `rust/guard/session/src/guards/workflow_hooks.rs`, so a call needs both.
- Mend: name `GP_OK` in the first.

### 21. Agents of the other project (speaks of what is gone)
- `GM_ESCALATIONS_FILTERED.review_filtered` names `settlement-review`, `building-review` and `size-audit`, none in `.claude/agents/` here.
- Case: none here. Mend: say they are the map project's.

### 22. Decisions cited that are not here (speaks of what is gone)
- `RESEARCH_CLAIMS_CHECKED`, `RESEARCH_WAITS_ON_SWITCH` and `REVIEW_OWED_ON_OCCASION` are cited by rules here and have no directory in `docs/process/`.
- Case: a reader who follows the citation. All three stand in `/diagram/docs/process/`, the map project's.
- Mend: write the project beside the ident.

## Looked at and dropped

- The price hold against lane repairs: a hold on a task holds no repair of it (`pool_hold.rs`).
- "Until <task>" clauses (S2631, S3358, F535.T08): the tasks are open, so the texts are current. `PROCESS_REVIEWED_DAILY` names its own overlap with the four-hourly look.
- `GM_REVIEW_AFTER_LANDING.rows_by_tool` against `overturn_moves_row`: the overturned row goes to `found.jsonl` (`gm_review.rs`), not to the file that takes no new row.
- `BUILDER_SCRATCH_NOT_COMMITTED`'s `/tmp` names against `any-session.md`: that page is not for builders.
- `GATE_RUNS_WHOLE_SUITE.whole_before_gate` against `CHECKS_RERUN_ONLY_WHAT_CHANGED.selected_by_change`: iterating and the end of the work, both said.
