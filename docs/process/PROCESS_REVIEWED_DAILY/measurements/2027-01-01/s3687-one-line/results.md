# The one-line changes of a day beside the GM's minute (S3687, 2027-01-01)

`make pace SINCE=2026-12-31T18:37:02Z UNTIL=2027-01-01T18:37:02Z JUDGE=review-tasks`, by this task's own code (run from a throwaway test of the crate, a whole build of the gate having been stopped after 25 minutes): of the
21 finished tasks of 1 to 10 code lines, 5 had 1 or 2.

> Not under 1 minute at work: 5 of 5; minutes unknown: 0.
>
> Those, in minutes: main r816 28.5, standalone S3652 8.6, standalone S3168 8.2, 535 T29 6.8, main r827 5.6
>
> Where their minutes went, a task of that size: model-min 2.8, hook-suites-min 2.8, compile-min 2.3, make-other-min 0.7, files-min 0.7, no-step-min 0.7, slot-min 0.4, tests-min 0.4, checks-min 0.3, plan-review-min 0.3, unnamed-min 0.2,
> waits-min 0.1, own-scripts-min 0.0
>
> Beside those and not in the minutes at work, a repair's run of promotion's checks, a task of that size: promotion-checks-min 2.8

**Checked** against the table of the same hours in `../s3681-small-costs/results.md`, printed by that task's own build: the same five rows of 1 or 2 lines, with the same minutes. The parts add up to 11.7 minutes by rounded figures,
and the mean of the five is 11.5.

**What T12 says of this day**: `WRONG`, the shortest 5.6 minutes, the model's own turns and the guards' suites the largest parts at 2.8 each.

**The week before**: `specs/open/standalone-tasks/measurements/S3428-small-fix-times.md` has 23 tasks of 1 or 2 lines since 2026-12-24, none handed in within a minute, the shortest in 2.8.

**What the count takes in beside one-word fixes.** Two of the five were read. S3168 is a line added to a test, whose cause had to be found. S3652 changed the words of one help line, and its work was in documents.
A word changed in a document alone is not among them, since a document has no code lines.

**The note judged again.** `note-mark-check` ruled RN-245 `PARTIAL` on this work: his minute is held by T12, and left are a bar for disk written (S3707) and a one-line fix shown to be done within the minute (S1866).

`look.py` beside this prints what the trigger reads.
