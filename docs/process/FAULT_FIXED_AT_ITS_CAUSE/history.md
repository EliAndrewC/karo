## The input that failed, or the class it belongs to (2026-12-21, RN-229)

- **Weighed**: each fault mended as it was met, or its cause and every site sharing it.
- **Rejected**: the case alone: over 14 conversion trials one refusal was mended eight times, an input at a time, and a comment-only change was
  compiled as code four times.
- **Taken**: `cause_and_sites_named`, `class_mended` and `one_case_says_why`, in the fix builder's rules and the plan template's Rules Check
  (commit 1c4fc83d40). The GM's words are in `specs/500-task-procedures-by-kind-4/request/02-2026-12-21-fix-causes-not-symptoms-the.md`.
  Answers RN-229 with `cause_and_sites_named`. Answers RN-229 with `class_mended`. Answers RN-229 with `one_case_says_why`.
- **Reopens**: a fault met again after a fix that named its cause.

## Asked in one place, or in the plan template too (2026-12-22, 502 T22)

- **Weighed**: the plan template's gate kept beside the fix builder's rule, or cut with the template's other second copies.
- **Taken**: the gate cut and the rule unchanged, since the task named the three gates to keep and every fix builder reads the rule in
  `scripts/container/builder/fix.md`. The list the GM signed off on 2026-12-22
  (`specs/495-task-procedures-by-kind-3/request.md`, "T43 round 4 - SIGNED OFF, with one rename") was written on 2026-12-19, and the gate
  on 2026-12-21, so the list had not weighed it (502 T22's plan section).
- **Reopens**: a fix planned by somebody who does not read that file and mends the case alone.

## Hand fixes asked too (2026-12-24, RN-260)

- **Weighed**: a hand fix, which has no plan section and so met none of the approach checklist's questions, left unasked, or asked by a list of
  its own.
- **Taken**: `cause_and_sites_named`, with how the cause is known, and `class_mended`, as questions 2 and 5 of
  `docs/process/hand-edit-checklist.md` (commit a22e84cfb5). Question 5 lets a site be filed as a task in the same turn; no source gives a
  reason for that exit, or says that it was weighed.
- **Reopens**: a site filed by a hand fix whose fault came back before its task was built.

## A limit raised to fit a slow command (2026-12-24, RN-257)

- **Weighed**: for a check that gave up 103 times in 13 hours at its 10 s and let the work go on: a limit of 60 s, or the reason it took 10.
- **Rejected**: the 60 s: the git merge the check waits for took 0.012 s, so nearly all of the time was the project's own code around it.
- **Rejected**: going on unanswered, which the GM refused too.
- **Taken**: `limit_not_raised`, as a question of the hand-edit checklist (commit a22e84cfb5). His words are in
  `specs/524-lane-builder-followups-15/request.md`, "2026-12-24: a limit is not raised to fit a command that is far too slow (RN-257)".
  Answers RN-235 with `limit_not_raised`. Answers RN-257 with `limit_not_raised`.
- **Reopens**: a limit raised in planned work that hid a fault.

## An ident of its own (2026-12-25, 528 T25)

- **Weighed**: which decision owns the rule: `DEFECTS_FIXED_WHERE_FOUND`, `PLAN_LINTED_BEFORE_REVIEW`, the hand-edit checklist's
  `HAND_EDIT_CHECKLIST_ANSWERED`, or an ident of its own.
- **Rejected**: `DEFECTS_FIXED_WHERE_FOUND`: it says when a defect is mended and by whom, and would stand whatever a fix must reach.
- **Rejected**: `PLAN_LINTED_BEFORE_REVIEW`: its `class_fix_shown` reads a plan's words for how a claimed class was found, and asks no fix
  to take the class.
- **Rejected**: `HAND_EDIT_CHECKLIST_ANSWERED`: planned fixes answer this rule too, and did three days before that list was written.
- **Taken**: this ident, `limit_not_raised` in it: a raised limit is a symptom mended in place of its cause.
- **Reopens**: a rule on how a fix is made that neither this card nor those hold.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-33-33Z/` - of 1,131 plan sections archived since the rule, 357 speak of a cause, 134 of those of its other sites too

## Load lowered so that a bug does not trigger (2026-12-25, 530 T10)

- **Weighed**: whether the rule against lowering a count after a kill, which `MEASURED_MAX_BUILDERS.count_recorded` holds for the builders,
  holds for every load; and which decision owns it then.
- **Rejected**: the builders' decision as the owner: compiler places, documentation places and paused work are outside it.
- **Rejected**: `SETTING_CHANGED_WITHOUT_TASK` as the owner: it says how a setting is moved, and paused work is no setting.
- **Rejected**: a refusal by `make tiers`: no tool can tell load that exposes a bug from load that only slows the work.
- **Taken**: `load_kept_until_mended`, here, since less load is a symptom mended in place of its cause.
  Answers RN-255 with `load_kept_until_mended`. The GM's words are in `F524/request.md`, "2026-12-24: load that exposes a bug is kept on
  until the bug is found (RN-255)".
- **Reopens**: a count lowered after a crash with no urgent work named.

## A raised limit asked about in planned work too (2026-12-25, 530 T10)

- **Weighed**: `limit_not_raised` asked of hand fixes alone, or of planned changes to a check as well.
- **Rejected**: a line in question 8 of the list for a check: that question is whether the limit was measured, and a limit can be measured well
  and still hide a fault.
- **Taken**: question 11 of `docs/process/question-lists/checks.md`.
- **Reopens**: a limit raised in planned work on something other than a check, which hid a fault.

## Asked of every planned task (2026-12-25, S1783)

- **Weighed**: question 11 of the list for checks alone, or every planned task asked whether it hides a fault. S1780 had been filed as a lane
  task to hold real findings back for 30 minutes, and no question of the lane's list was against it.
- **Taken**: question 3 of `docs/process/question-lists/aim.md`, for `limit_not_raised` and `load_kept_until_mended`; the plan review blocks
  an aim that hides a fault. What was turned down is in `QUESTIONS_ANSWERED_IN_PROPORTION`'s history.
- **Reopens**: a task the GM says hides a fault though that question was answered.

## A fix shown to hold under the load, not at rest (2026-12-27, 530 T20)

- **Weighed**: a further attempt after 530 T10, 527 T16, not enough because the rule was too loose: both kept the load on and did not say what
  shows that the mend holds. The case is in RN-255: a watchdog's fix, called done at 19 MB, did not hold.
- **Taken**: `load_kept_until_mended` asks for a reading taken under the load that brought the fault out, and question 3 of
  `docs/process/question-lists/aim.md` asks it of every planned task.
- **Rejected**: question 9 of the list for a check alone: it is asked of tests, and the watchdog is none.
- **Reopens**: a fix of a fault that load brought out, called done on a reading at rest, that did not hold.

## What becomes of load with no bug behind it is told elsewhere (2026-12-27, 530 T21)

- **Weighed**: a further attempt after 530 T10, not enough because a question was missing: it wrote, on two cards the same day, that load which only slows the
  work is lowered at once.
- **Taken**: `load_kept_until_mended` says whose rule such load is, and no longer what it asks. No behavior changes.
- **Rejected**: the words kept here and taken out of `SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly`: whoever lowers a limit reads that card.
- **Reopens**: load that only slowed the work kept on by someone who read this card alone.

## The load reading was not taken by every fix (2026-12-30, S2697)

- **Weighed**: a further attempt after 530 T20, read and not built: its figure `works` could not be read at look 2. **The cause**: the ask stands
  in question 3 of `aim.md`, which a small change is not put, and `fix.md`, which the card names, holds no word of it.
- **Taken**: the figure stands as a miss, at least 2 (S2305, S3051); the mend is S3178.
- **Rejected**: `fix.md` changed inside this reading: a change to the rule's enforcement is judged by its own figures.
- **Measurements**: `measurements/2026-12-30/S2697-called-done-under-load/results.md`.
- **Reopens**: S2305 or S3051 found to have had a reading under load that its report did not name.

## A fix of any size is asked for its reading under the load (2026-12-30, S3178, `load_kept_until_mended`)

- **Weighed**: a further attempt after 530 T20, not enough because a question was missing: it was put on `aim.md`, which a small change is
  not asked in full, and not on `fix.md`, which the card names. **The cause**: the ask stood on one page, and who mends a fault reads another.
- **Taken**: FIX THE CAUSE in `docs/instructions/builder/fix.md` asks it of a fix of any size, and so of a promotion fix, which holds to that
  part; question 9 of `docs/process/hand-edit-checklist.md` asks it of a hand fix, which had no word of it either. A reading that only use can
  give is filed as a task and the report says so, so that the fix lands and is not called done.
- **Rejected**: a builder held until the reading is taken: S3051's hooks and S2305's sweep can be read only once they are live.
- **Rejected**: a forced race counted as a reading under load (S2949): the rule's words stand, and no fault came of it.
- **Rejected**: a refusal by a tool: none can tell a fault that load brought out from another.
- **Reopens**: a fix of a fault that load brought out, called done with neither a reading nor a task for one, by a builder who read `fix.md`.

## Every guard suite's scratch repository has the tests' names (2026-12-31, S3316, `class_mended`)

- **Weighed**: a further attempt after repairs r795, r796, r797, r798 and r800, not enough because each mended the suites that were red before it.
  **The cause**: F532.T48 to T50 moved names out of the guards into the settings of the project a guard is started in, and a suite's made-up
  project had none; a suite runs only when its own sources change, so the next one waited to fail.
- **Taken**: the names laid in all ten suites still without them, found by a guard that wrote down each name it looked for in vain, not by which
  were red: none was. `layout_world` lays them for every suite that uses it, and `names_in_tests` takes several repositories.
- **Rejected**: only suites that are red: a case that wants a call let through is green for want of a name too.
- **Rejected**: a check that refuses a suite with no names: many ask for none, and five repairs in one night came of one move of names.
- **Measurements**: `measurements/2026-12-31/S3316-suites-without-names/results.md`.
- **Reopens**: a repair that has to give a suite its names.

## What a crash avoided would have cost is not asked (2027-01-01, S3622, `load_kept_until_mended`)

- **Weighed**: a further attempt after 530 T20 and 530 T26, not enough because left by plan: both left RN-255's look back at each lowered count undone. **The cause**: nothing listed the lowerings.
- **Taken**: they are listed, and `DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at` has them read again. Of the 11 since this rule came, none names a kill or a crash.
- **Rejected**: whoever lowers a count says what the failure avoided would have cost. The GM did not ask it, the exception already names its urgent work, and a cost that never came could only be guessed.
- **Measurements**: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2027-01-01/s3622-limits-lowered/results.md`.
- **Reopens**: a count lowered after a kill or a crash with neither a bug sought nor urgent work named.
