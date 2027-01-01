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

## What the reviews let through, counted on past faults: the lines and pages kept, one step put to a trial (2026-12-31, S3426, `too_lenient`)

- **Weighed**: a first attempt at this trouble: what a reviewer lets by, read until now from its pass rate and the marks alone. Ten
  past faults, four changes with none and two specs were put before today's pages, two runs each. **The cause**: the
  plan review is told to test what a section states, and most of the faults lay in something else that met the thing changed.
- **Taken**: no line and no page changed. `plan-review` caught 1 fault of 10, in 1 run of 2, and blocked 15 of those 20 runs for
  other things; `spec-fidelity` caught 0 of 2. One step of wording went to a trial, S3462, the next entry.
- **Rejected**: lowering the 0.9 of `LENIENT_PASS`: `plan-review` passes 0.330 of its runs and still let 9 of 10 known faults by, so no
  pass rate would show it.
- **Rejected**: a stricter reviewer: it blocks most of what it reads, and 40 of its 55 refusals name no harm.
- **Measurements**: `measurements/2026-12-31/s3426-past-faults/results.md`.
- **Taken**: of the notes that waited for this (S3630): Answers RN-206 with `too_lenient`. Answers RN-212 with `too_lenient`.
  Answers RN-244 with `too_lenient`.
- **Reopens**: a like replay on twenty faults or more that catches half of them.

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
- **Taken**: of the notes that waited for S3426 (S3630): Answers RN-100 with `step_judged_by_numbers`. Answers RN-184 with
  `step_judged_by_numbers`. Answers RN-244 with `step_judged_by_numbers`.
- **Reopens**: a step put OUT whose faults then did harm twice in 30 days (a GUESS).

## New words that are to find more faults are a step too, and the rule says which cases serve (2027-01-01, S3650, `step_judged_by_numbers`)

- **Weighed**: a further attempt after S3528, not enough because a case was left: it called a page's wording no step, where the GM's trial is of "different versions of these prompts and checklists"; and how
  a case is set up stood in the records of S3426, S3462 and S3466 alone. **The cause**: the rule was written to settle who decides on a trial's result, not how a trial is made.
- **Taken**: what is a step told by what its words are for, and four things asked of its cases and of what comes after. The copy cut at its commit, the sound cases and cases that the step was not written from were in
  use already (S3462). Answers RN-244 with `step_judged_by_numbers`.
- **Taken**: of RN-206, its two rests were answered already. The check whether the work is what he asked for was tried on the words of that day, 2 of 2 refused with the example, and past clear verdicts were read again (S3426). A
  change made for speed, or to the process, gives its figure before and after with a line, and `make process-looks` files a task past it
  (`DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at`; question 8 of `docs/process/question-lists/speed-ups.md`). Answers RN-206 with `too_lenient`.
- **Rejected**: a bar that stops the landing on that figure: a timing swings with the load, and the bar was the session's proposal, not the GM's words.
- **Rejected**: `make reviewer-step` refusing a sheet without such cases: two trials were made so far, and both had them.
- **Reopens**: a trial whose cases break one of the four, and whose word was acted on.
