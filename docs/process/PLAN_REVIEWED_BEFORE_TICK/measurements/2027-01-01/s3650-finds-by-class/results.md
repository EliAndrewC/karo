# What the plan reviews refuse, by class, and which tasks bring later faults (S3650, 2027-01-01)

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds -->
<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
**Of 493 plan reviews recorded from 2026-12-29 to 2027-01-01, 178 (36 in 100) refused something and named its harm, and 133 (27 in 100) refused something and named none.**
The GM's bars are 5 in 100 for serious faults and 20 in 100 for edge cases. A harm named is the reviewer's own word and no proof of a serious fault, so this says the review
is well clear of its bars, and not by how much.

`python3 -I finds.py /karo/.git 2026-12-29 2027-01-01 24`, at the repository's root. The field `harm` is of 2026-12-28, so earlier days read as having none.

| type of task (10 runs or more) | runs | with a harm named | refused, none named |
|---|---|---|---|
| Lane | 101 | 35 | 31 |
| Measurement | 78 | 24 | 17 |
| Check | 42 | 17 | 7 |
| Task handling | 41 | 19 | 8 |
| Check, Speed-up | 32 | 11 | 9 |
| Hook | 31 | 15 | 3 |
| Lane, Speed-up | 26 | 6 | 14 |
| Lane, Move | 15 | 6 | 4 |
| Move, Lane | 10 | 5 | 2 |

From 2026-12-27, tasks of type Review alone: 21 runs, none with a harm, 14 refused for something else. None in 21 fits any true share up to 16 in 100, so the bar of 5 is not settled.

## The refusals with a harm, sorted

24 as the script prints them, newest day first, sorted from the reviewer's words by one reader, once; the code each forced was not read. 17 of them are of one feature, 535, and the other 7 of 537 and 538, all on
2027-01-01, so this tries the sorting out and is no share for all reviews.

| class | refusals |
|---|---|
| an edge case added inside the task | 10 |
| the way of doing it done over | 4 |
| something others build on changed | 1 |
| the scope alone: a rest with no task, an example or a line left out | 9 |

## Which tasks bring later faults

Closed tasks with a file of their own, whatever their day, and those named as the cause of a mended fault by `make bug-origins` (run until 2026-12-31, so the newest tasks look better than they are).

| how the task was reviewed | brought a later fault |
|---|---|
| plan review | 71 of 766 (9.3 in 100) |
| filing checklist alone | 5 of 158 (3.2 in 100) |
| small change, no review | 8 of 979 (0.8 in 100) |
| none of these told in its file | 0 of 79 |

Tasks with the checklist alone do not come back more often. That does not show that the review does harm or the checklist good: reviewed tasks are the larger ones and land code, and small changes are
mostly of the last week.

## The four notes

| note | what was left | its end |
|---|---|---|
| RN-048 | no standing count of forced changes by class | adopted: `PLAN_REVIEWED_BEFORE_TICK.review_kept_by_its_finds`, at the look every 30 days |
| RN-212 | no day on which the reviews' catches are counted again, by kind, nor the checklist's tasks that come back | adopted: the same count |
| RN-244 | the clone, the age of cases, cases kept back, a reworded prompt, the bugs watched afterwards | adopted: `REVIEWER_CALIBRATION.step_judged_by_numbers` |
| RN-206 | the standard tried on that day's words; a figure before and after each change for speed, with a bar | answered already: S3426; `DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at` and question 8 of `speed-ups.md`. A bar that stops a landing: declined |
