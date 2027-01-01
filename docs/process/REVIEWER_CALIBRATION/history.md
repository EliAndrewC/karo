## A reviewer's calibration: one ident for every reviewer, or one a decision (2026-12-07, 479 T13)

- **Weighed**: a reviewer's calibration recorded with each reviewer's own decision, against one ident shared by every reviewer,
  from the GM's words of 2026-12-07 recorded in 479's request.md (RN-100; spec FR-028, SC-021, plan D22).
- **Taken**: one ident, `one_ident`, with the two measures FR-028 records as the session's, `too_harsh` and `too_lenient`,
  read by `make reviewer-calibration` from the review ledger's rows of feature 294 on, every `arbiter.jsonl` and the task lines'
  regression marks (commit abe94851a7); the lines `MIN_RUNS` 20, `HARSH_WORDING` 0.25, `LENIENT_PASS` 0.9 and
  `LENIENT_REGRESSIONS` 1, each a GUESS, as FR-028 asks of each until figures size it; `remeasured` every 100 landed tasks, a
  GUESS; `acts_on_nothing`, enforcement `none`; for the reasons why.md gives. Answers RN-100 with `too_harsh`.
  Answers RN-100 with `too_lenient`.
- **Rejected**: one ident a decision: FR-028 records calibration as one decision shared across reviewers, not one per
  decision, and gives no further reason.
- **Rejected**: the seeded-flaw test's record read here (479 D25): the GM had that test built with no use for it yet (479's request.md,
  amendment 3).
- **Reopens**: the audit's falsifier (`docs/process/audits/reviewer-calibration.md`): a reviewer read too harsh whose
  wording-only fixes, read by hand, changed what the work says, or a regression mark later tied to a reviewer read within -
  two such misreadings in the span of 100 landed tasks (2%, a GUESS).
- **Measurements**: `measurements.jsonl` line 1 (base `5dba8a8b5a`, after the next entry's correction): 22 reviewers, none too
  harsh or too lenient, four under 20 runs.

## A wording-only fix: a ledger finding marked fixed, or the task crate's wording check (2026-12-07, 479 T13)

- **Weighed**: a ledger `paperwork` finding whose `acted on` says fixed, against the `task` crate's wording check, the reader
  being the builder's to name (479 T13's plan section).
- **Taken**: the ledger reading, for the reason why.md's `too_harsh` gives.
- **Rejected**: the `task` crate's wording check: it judges a task's commits, not a finding's fix.
- **Reopens**: the first entry's falsifier: wording-only fixes, read by hand, that changed what the work says.

## The overturn: every capped round's accept, or none until a ruling says (2026-12-07, 479 T13)

- **Weighed**: counting every capped round's `accept` as the arbiter overturning its reviewer, against counting none, since
  no field of a ruling told an upheld reviewer from an overturned one.
- **Rejected**: every accept as an overturn: it read `modal-depiction` (47 of 48 capped rounds), `modal-research` (23 of 25)
  and `modal-form` (27 of 27) as too harsh, and of 8 of those accepts read in full, 7 upheld their reviewer and one,
  garden-pond's `modal-form`, overturned it in its prose alone (commit abe94851a7's message).
- **Taken**: the capped rounds counted by ruling, the overturn printed as what the records cannot give (`unread_said`), and
  the overturn line of 0.05 a share of every accept removed; the field filed as 479 T29.
- **Reopens**: none here; 479 T29 below gave the overturn a field.

## The overturn read from the ruling's own field (2026-12-07, 479 T29)

- **Weighed**: an accept that closes the unit either way, leaving FR-028's overturn measure unread, against the round
  arbiter's ruling naming whether its reviewer was upheld or overturned (479 T29's line).
- **Taken**: `reviewer` `upheld` or `overturned` on the ruling, read in `too_harsh` for the reason why.md gives;
  `HARSH_OVERTURNED` 0.25, a GUESS (commit 50bf57451c); the old rulings left unrewritten, 194 silent (`unread_said`).
- **Rejected**: rewriting the old rulings with a value: they are records, and no field of theirs says which.
- **Reopens**: an accept recorded since 479 T29 counted silent.

## The landings trigger: counted by day, or from the last measurement's base (2026-12-07, 479 T39, T40)

- **Weighed**: the trigger counting the tasks landed by each landing commit's day from its `since`, which, measured again on
  2026-12-07 (479 T39), had to move `since` to 2026-12-08 and left the landings later on 2026-12-07 in neither period, against
  counting from the last `measurements.jsonl` line's base commit, exact to the landing (479 T40's line).
- **Taken**: the base, in `remeasured`, for the reason why.md gives; `since` back to 2026-12-07.
- **Reopens**: a landing counted in neither measurement's period, or in both.
- **Measurements**: `measurements.jsonl` line 2 (base `99c23064bb`, record
  `measurements/2026-12-07/479-t39-reviewer-calibration/record.md`), owed at 159 landed tasks against the 100: no reading
  moved, 22 reviewers; the first overturn shares 0 of 18 rulings that say; `message-check`'s pass rate 0.840 to 0.388 from
  477 T96's 89 corrected ledger rows, the records moving, not the reader.

## One decision.md and a checklist, or a rule a behavior (2026-12-16, 485 T138, moved to 490 T01)

- **Weighed**: the old `decision.md`, its two measures and lines in prose, with a `self-assessment.md` checklist of six items,
  against a named rule for each behavior `calibration.rs` holds and a run of the command as its self-assessment.
- **Taken**: a named rule for each behavior: `one_ident`, `too_harsh`, `too_lenient`, `min_runs`, `unread_said`, `remeasured`
  and `acts_on_nothing`.
- **Rejected**: the `decision.md` and its `self-assessment.md` checklist: the GM's ruling of 2026-12-16 (485 T138, moved to
  490 T01) that five more idents be converted to the new format, by the conversion procedure.
- **Reopens**: a figure the command prints that no rule names, or a reviewer's reading acted on with no step declared here.
- **Measurements**:
  - `measurements/results/2026-12-16T11-22-06Z/` (`measurements.jsonl` line 3, base `86f4b60e33`): 23 reviewers, none too
    harsh or too lenient, five under 20 runs (`process-format` new at 18); 0 of 47 capped-round rulings that say read
    `overturned`; 194 accepts silent, 469 `ask` rulings unread, 0 regression marks; 0.26 s. The landings trigger had counted 22
    `(make land)` ticks since line 2's base while more than 200 tasks were ticked on their promotion, so it was never owed
    (why.md's `remeasured`; filed as 485 T160, moved to 490 T14).

## A CLEAR plan review: a pass, or a finding by its row's class (2026-12-18, 489 T88)

- **Weighed**: a run's rows read by their class alone, against a clean verdict read as no finding; and that for every CLEAR row, or
  for those filled in from the reviewer's reply (489 T88's plan section, which every figure here comes from).
- **Rejected**: the class alone: the ledger's writer did not know CLEAR as a clean verdict, so 2,207 CLEAR rows of `spec-fidelity`
  said `judgment`, and 821 of its 836 passes since 2026-12-08 read as a finding.
- **Rejected**: every CLEAR row: one written by hand with a class records a note the session acted on; there were 90.
- **Taken**: the filled-in rows alone, as why.md's `too_lenient` says; 166 of the 836 then read as a finding. The rows already
  written were left as they were; why is not recorded.
- **Reopens**: a filled-in CLEAR row whose review did find something.

## The landings trigger counted by hand until it counts promotions (2026-12-18, 490 T01's format run)

- **Weighed**: counting the `promoted onto develop` ticks by hand since the last `measurements.jsonl` line's base and running
  the command at 100 until 490 T14 lands, against waiting for 490 T14 or moving `since`.
- **Taken**: the hand count, in `remeasured` until the next entry dropped it: it made the measure owed at 100 while the tool
  counted `(make land)` subjects alone.
- **Rejected**: waiting for 490 T14: the measure goes unread until it lands; moving `since`: the trigger still counts only
  `(make land)` subjects, so no `since` makes it owed.
- **Reopens**: 490 T14 landing.

## The hand count dropped, the trigger counting by itself (2026-12-25, commit `6d571f479c`)

- **Weighed**: the hand count of the entry above, reopened since 490 T14 landed, against the count `make process-owed` now makes. The commit
  is 528 T65's, whose task line names another decision's card alone; no task line records this change.
- **Taken**: `remeasured` by that count, for the reason why.md gives, read on `develop`, as the tool reads it
  (`WORK_COMPARED_WITH_DEVELOP`), where the card said `origin/main`.
- **Rejected**: the hand count kept beside it: it reads one commit subject, and so misses each box ticked another way.
- **Reopens**: `make process-owed` names no landings owed though 100 tasks have landed since the last line's base.

## The trigger fallen due: the lines and readings kept (2026-12-25, S11)

- **Weighed**: the lines and the reader left as they are, against moving either on a run owed at 1,478 landed tasks to the 100.
- **Taken**: both left: every reviewer over 20 runs reads within, so nothing in the run sizes a line.
- **Rejected**: reading `spec-fidelity`'s pass rate, 0.038 to 0.659, as a reviewer gone lenient: line 3's own records read
  0.599 under today's reader, which counts a CLEAR plan review as no finding (489 T88), so the reader moved most of it.
- **Reopens**: S22 landing: the command reads no mark of a task rolled over into `archive/tasks-done/`, so `too_lenient` misses
  483 T26's, and the one mark it counts is a placeholder quoted in 490 T52's line.
- **Measurements**:
  - `measurements/results/2026-12-25T08-25-49Z/` (`measurements.jsonl` line 4, base `39d8ccdbe8`): 24 reviewers, none too harsh
    or too lenient, four under 20 runs (`process-format` now at 424, `process-drift` new at 206); 1 of 282 capped-round rulings
    that say read `overturned`, the first, `spec-fidelity`'s; 194 accepts silent, 663 `ask` rulings unread.

## The marks read: two files a feature, or every task's line (2026-12-26, S22)

- **Weighed**: `too_lenient` reading the marks of each feature's `tasks.md` and `tasks-done.md`, reopened by the entry
  above, against the shared reader of a whole task list; and a tag anywhere in a line, against one at its head.
- **Taken**: every task's line, a standalone one's too, and the tag at its head alone, for the reasons why.md gives. Both faults had
  one cause: the command kept its own idea of where a task's line stands and where its tag does.
- **Rejected**: leaving out a tag whose inside is `<ref>` alone: a title that quotes a real mark, as S22's own does, would still count.
- **Rejected**: moving a line on this run: every reviewer over 20 runs reads within, and the one mark, 483 T26's, is tied to no
  passing run.
- **Reopens**: a mark tied to a reviewer, the first that `too_lenient` could read.
- **Measurements**:
  - `measurements/results/2026-12-26T14-54-25Z/` (`measurements.jsonl` line 5, base `77a4fb406c`): 24 reviewers, none too harsh or
    too lenient, four under 20 runs; 1 mark, untied; 3 of 341 capped-round rulings that say read `overturned`, all
    `spec-fidelity`'s; 194 accepts silent, 695 `ask` rulings unread.

## The trigger fallen due again: the lines kept (2026-12-26, the coordinator's desk)

- **Weighed**: the lines left as they are, against moving one on a run owed at 103 landed tasks to the 100.
- **Taken**: all left: every reviewer over 20 runs reads within, as at the run before.
- **Rejected**: reading the second mark, S2016's, as a reviewer gone lenient: it is tied to no passing run, as 483 T26's is not.
- **Reopens**: a mark tied to a reviewer, the first that `too_lenient` could read.
- **Measurements**:
  - `measurements/results/2026-12-26T19-49-58Z/` (`measurements.jsonl` line 6, base `fabd0b5993`): 24 reviewers, none too harsh or
    too lenient, four under 20 runs; 2 marks, both untied; 3 of 349 capped-round rulings that say read `overturned`, all
    `spec-fidelity`'s; 194 accepts silent, 696 `ask` rulings unread.

## The trigger fallen due again: the first mark tied to a reviewer (2026-12-27, S2146)

- **Weighed**: the lines left as they are, against moving `LENIENT_PASS` on the first mark `too_lenient` could read, which the entry above
  named as what reopens it; owed at 280 landed tasks to the 100.
- **Taken**: all left: every reviewer over 20 runs reads within. The tied mark is S2174's, of 530 T23, whose change stopped every
  make target where the environment holds no `SHELL`. The `spec-fidelity` run it is tied to judged that small change's process rule alone,
  never the Makefile line at fault, so it shows no leniency; and `spec-fidelity` passes 0.658 of its runs, far under the 0.9.
- **Rejected**: reading `translation-check`'s pass rate, 0.985 to 0.495 on the same 912 runs, as a reviewer grown harsher: S2096
  (`060da4e51e`) put right 456 of its old ledger rows, which had called a reply with findings clean. The 0.985 was the wrong one, and
  above the 0.9: a mark tied to it then would have read it too lenient falsely.
- **Reopens**: a mark tied to a run that judged the very change at fault.
- **Measurements**:
  - `measurements/results/2026-12-28T03-48-57Z/` (`measurements.jsonl` line 7, base `6898a8d7c7`): 24 reviewers, none too harsh or
    too lenient, four under 20 runs; 6 marks, 5 untied; 3 of 363 capped-round rulings that say read `overturned`, all
    `spec-fidelity`'s; 194 accepts silent, 699 `ask` rulings unread.

## The trigger fallen due again: the lines kept (2026-12-28, the coordinator's desk)

- **Weighed**: the lines left as they are, against moving one on a run owed at 188 landed tasks to the 100.
- **Taken**: all left: every reviewer over 20 runs reads within, as at the run before.
- **Rejected**: reading the seventh mark, S2371's, of S2336's change (`4e0e4c7b70`), as a reviewer gone lenient: it is tied to no
  passing run. The one tied mark is still S2174's, which the entry above reads; S2240 holds the mend of its tie.
- **Reopens**: a mark tied to a run that judged the very change at fault.
- **Measurements**:
  - `measurements/results/2026-12-28T14-04-48Z/` (`measurements.jsonl` line 8, base `a63f79007d`): 24 reviewers, none too harsh or
    too lenient, four under 20 runs; 7 marks, 6 untied; 3 of 376 capped-round rulings that say read `overturned`, all
    `spec-fidelity`'s; 194 accepts silent, 702 `ask` rulings unread.

## The trigger fallen due again: the lines kept, the old rulings gone with the move (2026-12-31, S3009)

- **Weighed**: the lines left as they are, against moving one on a run owed at 547 landed tasks to the 100.
- **Taken**: all left: every reviewer over 20 runs reads within. Two marks are tied: S2174's to `spec-fidelity`, read above, and
  532 T83's to `plan-review`, which passes 0.339 of its runs, far under the 0.9.
- **Rejected**: reading the fall in capped rounds (`modal-depiction` 48 to 2, `source-reader` 133 to 1, accepts that say neither
  194 to 35) as reviewers changed: `d96f2db62bb` (F532.T40) took the map project's rulings out of this tree, so the overturn
  share now reads what stayed.
- **Reopens**: a mark tied to a run that judged the very change at fault.
- **Measurements**:
  - `measurements/results/2026-12-31T03-22-00Z/` (`measurements.jsonl`'s last line, base `8e9ef3ffda`): 26 reviewers, none too harsh or too
    lenient, four under 20 runs; 13 marks, 11 untied; 3 of 167 capped-round rulings that say read `overturned`, all
    `spec-fidelity`'s; 35 accepts silent, 407 `ask` rulings unread.

## A step that makes the plan review search for who else meets the change: tried, and put to the GM (2027-01-01, S3462, `too_lenient`)

- **Weighed**: a further attempt after S3426, not enough because left by plan (a step of a job cut into steps): it found what the plan review lets by and proposed one
  step of wording, untried. 25 changes were reviewed twice with the step and twice without it. **The cause**: the page has the reviewer test what a plan states, and a reader that the plan never names is in nothing it states.
- **Taken**: the page left as it is, the result put to the GM, since the step changes the reviewer's job (RN-244). It caught no more known faults, 2 of 20 each way; it named a
  reader left out in 20 reviews of 50 where the page alone did in 5, and five of those faults stand on `develop` (S3484, S3485, S3508, S3509, S3510).
- **Rejected**: taking it up here: a third more dollars a review, some 1.9 points of the week, and 44 plans of 50 blocked where 35 were, are the GM's to weigh.
- **Rejected**: calling it a gain in known faults: 3 runs of 40 to 2 is chance.
- **Measurements**: `measurements/2026-12-31/s3462-search-step/results.md`.
- **Reopens**: the GM's word on the step; if it is taken up, the MANIFEST that bars a plan with no code from reading the repository is mended with it.
- **Taken**: corrected 2027-01-01: the step is NOT taken up, and is not the GM's to weigh. The GM, 2027-01-01 about 1:40 AM ET: "W.r.t. the
  plan reviews step, do not we have existing threshold numbers which should be able to settle this? Do we need to update the
  instructions for this kind of thing to refer to those numbers as the determinant?" They settle it: question 5 of
  `docs/process/question-lists/reviews.md` says a review changed because a mistake got past it "must find it", and it caught 2 of 20
  with the step and 2 of 20 without; and a builders' step is refused under `FEW` (2) counted faults
  (`BUILDER_STEP_WEIGHED.worth_weighed`), where one of the five finds has been seen to do harm. S3528 writes this into the instructions.
- **Reopens**: in place of the line above, two or more finds of that kind seen to do harm in 30 days (a GUESS).

## A reviewer's step is taken or refused by numbers sealed before its runs (2027-01-01, S3528, `step_judged_by_numbers`)

- **Weighed**: a further attempt after S2587, not enough because a case was left: it settled by numbers whether a whole review stays
  (`PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds`), not whether a step of one does, and S3462's step was put to the GM. **The cause**: each threshold was written for the one thing it was
  measured on, and what stands beside it went to the GM.
- **Taken**: the rule, `make reviewer-step`, which seals the lines and gives the word, and the places that name it: questions 5, 8 and 10 of the list for reviews, question 1 of the
  list for measurements, and test 2 of `escalation-check`, which cuts such a question.
- **Rejected**: `PLAN_REVIEWED_BEFORE_TICK` and `BUILDER_STEP_WEIGHED` as its place: the one ends a whole review by its finds in real work, the other weighs what every builder runs; neither
  judges a reviewer by a trial, for which this decision is the one place (`one_ident`).
- **Rejected**: the rule in words alone: each trial would reckon its own word, and nothing would show that the lines came before the runs.
- **Rejected**: CANNOT TELL for a gain seen and not shown: a step has to show what it is for, since it is paid at every
  review. OUT can so turn away a step that is worth having, which the command says; a new trial on more cases is open to it.
- **Rejected**: new faults found counted as a gain in themselves: S3462's count of them only showed that the step was obeyed.
- **Reopens**: a step put OUT whose faults then did harm twice in 30 days (a GUESS).
