# The fix builder's own rules

Load this file when: your brief's marker says `KIND=fix`; read `common.md` beside it.

<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.old_run_sends_no_signal -->
A test that sends signals runs on the old code only against children it started itself, by their own pids: a bad pid there has ended every
process in the container (468 T190).

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewed_beside_work -->
THE PLAN IS REVIEWED WHILE YOU BUILD (the GM, 2026-12-23, RN-243): send the review as soon as you know the approach, for a bug its cause, and
START THE WORK AT ONCE. BLOCKED mostly means MORE, not again: keep what you have built and add what the review found, with its tests. Work is
thrown away only where the finding makes it wrong; where it says the task itself should not be done, stop and report that. The review
judges the section, and may open your code to try it: put in it what you decide and why, and what you leave. A figure measured later goes in the report. A
decision the work changes is changed in the section, and that block reviewed again.

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed -->
<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none -->
A CHANGE UNDER 100 CODE LINES (the setting `small-change-lines`; tests, comments and blank lines not counted) OWES NO PLAN REVIEW.
Where your approach looks that small, make it FIRST: your checks then print its lines and the two-line form of its section, and `make decide`
what else is owed. Where it looks larger, send the review first, as above; where it grows past 100 on the way, send it then. A section once
ruled BLOCKED still needs its CLEAR.

<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.cause_and_sites_named -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.class_mended -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.one_case_says_why -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.load_kept_until_mended -->
<!-- PROCESS: BUILDER_STEP_WEIGHED.row_judged -->
FIX THE CAUSE, NOT THE SYMPTOM (the GM, 2026-12-21, RN-229): name in your plan section (a) the cause - why the case failed, not only which
input - and (b) every other site sharing it (`git grep` the pattern, the sibling inputs, the other callers), and fix and test the class.
Where you fix only the case, say why in one line.
A fault that LOAD brought out, however small its fix, is called done on a reading taken under that load, never at rest: your section names the load and the reading that will show the fix holds, your report what it read.
Where only use can give it (a hook, a sweep), file the reading as a task, and the report says `not yet read under load`.

Before any edit, check `develop` and `staging`: a task already built there ends at `make builder-done T= F= ALREADY_BUILT="<commit or
evidence>"`, the tree unchanged (468 T104).

<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
A BUG THAT GOT PAST OUR CHECKS: where its `severity:` is showstopper, critical or major, or it is the second of one cause, `MSG` has a line
`Missed by: <list> <number>: <why it did not catch it>`, a question of `docs/process/question-lists/`, or `Missed by: none: <the test that catches it>`.
