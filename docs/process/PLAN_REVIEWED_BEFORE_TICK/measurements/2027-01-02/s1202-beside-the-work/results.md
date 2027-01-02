# A plan review sent before the work against one sent after its checks (S1202, 2027-01-02)

**Answer.** A review sent early finds as much and holds the builder up less, and it makes the rework no shorter. Since 2026-12-28, 37 of the 44 sent before any check were BLOCKED (84%) and 302 of the 368
sent after one (82%); 22 and 152 of them named a harm (50% and 41%). The early ones cost no wait at the median, against 75 s, and had 1.66 rounds against 1.48. What an early review loses is the faults
of the finished work: in 13 of 24 late refusals read, a harm could only be seen in code, a run or a record that the task had made by then.

| first reviews, all | reviews | BLOCKED | from a BLOCKED to the next round | rounds | waited |
|---|---|---|---|---|---|
| 2026-12-12 to 18 (489 T82; every round counted) | 631 | 13% | 422 s (53) | - | - |
| 2026-12-23 16:00Z, the GM's ruling, to 2026-12-28 19:42Z, the reviewer on Opus | 1,188 | 37% | 195 s (361) | 1.49 | 35 s |
| from there to 2027-01-02 12:00Z, the reviewer on Sonnet | 412 | 82% | 248 s (160) | 1.50 | 67 s |

Before and after by date says nothing of the order: most reviews were sent after a check in each stretch (983 of 1,188, then 368 of 412), and between them the reviewer, its page, the question lists and the bar for
small changes all changed. So the two orders are compared within one stretch:

| first reviews by what came before them | reviews | BLOCKED | a harm named | from a BLOCKED to the next round | rounds | edits after a BLOCKED | waited |
|---|---|---|---|---|---|---|---|
| Opus: before any check | 205 | 37% | not yet asked | 238 s (66) | 1.61 | 3 | 0 s |
| Opus: after a check | 983 | 37% | not yet asked | 183 s (295) | 1.46 | 1 | 43 s |
| Sonnet: before any check | 44 | 84% | 22 (50%) | 276 s (22) | 1.66 | 2 | 0 s |
| Sonnet: after a check | 368 | 82% | 152 of 367 (41%) | 248 s (138) | 1.48 | 1 | 75 s |

Times and edits are medians. An early review's time to the next round holds building that was still to do, so it is no measure of rework alone. `tables.txt` has every row, those sent before any edit apart (36 and 8).

- **The ruling's reopening** (second reviews of a changed section that cost more than the early verdicts save) is not met: an early review brings 0.18 of a round more, about 20 s at 106 s a review, and saves a wait of 75 s.
- **Work thrown away** was not counted. A builder made 1 to 3 edits after a BLOCKED, of 5 or 6 in the whole task, which fits the GM's account that a finding mostly adds.

## What a review of a plan not yet built loses

The ruling was made while a reviewer read the section and never the code. That is so no more: its page has it open the tree for what the answers name, and since 2026-12-31 try the two facts that would do
most harm. 24 of the late refusals with a harm were drawn and sorted by one reader from the reviewer's words, asking whether the fault could be seen before the work was done:

| where the harm could be seen | reviews | tasks |
|---|---|---|
| only in the finished work: its code, its run or its record | 10 | 532 T59, S3098, S3199, S2835, 538 T03, S2791, S3201, S2860, 535 T07, 538 T33 |
| one harm there, another in the plan | 3 | S1002, 534 T09, 538 T27 |
| in the plan, the code of before or the logs | 11 | S3532, S2973, S3518, S3110, S3353, S3270, S3411, 532 T64, S2984, 537 T27, S2914 |

No other model reads a task's finished work: the batch review at validation is off (489 T82). Examples: in S3098 minutes that nobody could judge were counted as good, in 538 T27 the printed command did not
lift the refusal it was printed for, and S2791's guard let through three commands that write a held file. An early review tells of a plan's fault sooner; it would have met none of these three.

## Method

    python3 -I beside.py 2026-12-18T00:00Z 2027-01-02T12:00Z <rows.json>     # about 5 minutes: 1,627 first reviews of fix builders
    python3 -I compare.py <rows.json> /karo/.git 24                          # the tables, then the 24 drawn refusals (seed 1202)

A review is "after a check" where the builder had run `builder-checks`, `rust-test`, `crate-checks`, `hooks-test` or `lint-fix` before it. The verdict is the one its record answered; it and the reviewer's
last message agree in 1,625 of 1,627, and in the other two that message names none. Harms are read from the review records.

## Limits

- Builders chose the order themselves, and the 44 early reviews may be of other tasks than the 368. 50% against 41% is within chance (22 of 44).
- 42 reviews had no verdict to be found and 12 transcripts went while it ran. Those of before 2026-12-23 are nearly all gone (27 reviews), so that row is 489 T82's own figure.
- An edit by a shell command is known by its form, so some are missed.
- The sorting of the 24 is one reader's, once; the code was not opened again.
