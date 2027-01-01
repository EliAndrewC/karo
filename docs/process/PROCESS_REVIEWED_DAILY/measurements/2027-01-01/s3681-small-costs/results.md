# What each small change of a day cost, beside its minutes (S3681, 2027-01-01)

`make pace SINCE=2026-12-31T18:37:02Z UNTIL=2027-01-01T18:37:02Z JUDGE=review-tasks`, by this task's own build: the 21 finished tasks of 1 to 10 code lines among the 389 of those 24 hours, lines counted as for `work-min-to-10`.

| task | lines | minutes at work (the GM, of a one-word fix: under 1 at the very most) | turns | tokens, millions | builds that compiled | processor s, at least | most memory of its tree, GiB | disk written |
|---|---|---|---|---|---|---|---|---|
| 538 T18 | 9 | 33.5 | 32 | 3.8 | 4 | 65 | 0.91 | unknown |
| main r816 | 2 | 28.5 | 39 | 4.1 | unknown | unknown | 3.25 | unknown |
| 535 T27 | 9 | 20.4 | 97 | 9.5 | 2 | 78 | 0.36 | unknown |
| standalone S2572 | 8 | 19.0 | 15 | 1.4 | 1 | 245 | 0.83 | unknown |
| standalone S2790 | 3 | 14.1 | 25 | 2.5 | 4 | 335 | 0.54 | unknown |
| 535 T28 | 7 | 12.9 | 70 | 5.9 | 0 | 53 | 0.54 | unknown |
| standalone S3544 | 10 | 12.7 | 28 | 1.9 | 2 | 176 | 0.56 | unknown |
| standalone S3576 | 8 | 12.2 | 45 | 3.8 | 8 | 399 | 1.22 | unknown |
| 538 T25 | 9 | 11.7 | 21 | 1.9 | 4 | 67 | 1.56 | unknown |
| standalone S3418 | 3 | 11.3 | 20 | 1.5 | 0 | 24 | 0.30 | unknown |
| main r807 | 5 | 11.1 | 12 | 0.6 | unknown | unknown | 3.84 | unknown |
| standalone S3419 | 9 | 10.9 | 14 | 1.4 | 2 | 314 | 0.70 | unknown |
| standalone S3431 | 7 | 9.2 | 13 | 0.8 | 1 | 389 | 0.87 | unknown |
| standalone S3652 | 2 | 8.6 | 35 | 4.1 | 0 | 39 | 0.30 | unknown |
| standalone S3168 | 2 | 8.2 | 27 | 2.2 | 4 | 312 | 1.01 | unknown |
| 535 T29 | 2 | 6.8 | 46 | 2.4 | 0 | 30 | 0.16 | unknown |
| main r827 | 1 | 5.6 | 10 | 0.4 | unknown | unknown | 2.37 | unknown |
| standalone S3251 | 8 | 4.7 | 19 | 1.5 | 2 | 45 | 0.60 | unknown |
| standalone S3509 | 4 | 3.3 | 14 | 1.1 | 3 | 97 | 0.75 | unknown |
| standalone S3513 | 3 | 3.1 | 15 | 0.9 | 0 | 35 | 0.30 | unknown |
| standalone S3484 | 6 | 2.9 | 11 | 0.6 | 2 | 69 | 0.59 | unknown |
| the middle of those known | | 11.1 | 21 | 1.9 | 2 | 78 | 0.70 | unknown |

**Checked by hand** against `karo-events/usage/usage.jsonl`: S3544 27 + 1 turns and 1,803,172 + 95,257 tokens, S3418 19 + 1 and 1,442,852 + 102,377, S3484 10 + 1 and 539,032 + 73,952, the second of each being its row
`after` the hand-in. The processor seconds of S3544's steps, added by a script of its own from `standalone-tasks.jsonl`, come to some 175 with the hand-in counted by its last line; added step by step beside that line they would be
over 50 more, since that line holds them all.

**What is unknown.** Disk written, for every task: no log holds it (S3684). Builds and processor time of a repair (`main r<n>`): its steps are not logged in a builder's tree. Processor time is a least figure: the compiler cache's
server and steps that are not logged are in none of it. Memory is of the processes in the tree, so a builder that runs within the session's own process is left out (`pss.rs`).

**What the question says of this day.** T11 is `WRONG`: the middle is 1.9 million tokens against 1.5, and 535 T27 and 535 T28 took 97 and 70 turns against 60, 9.5 and 5.9 million tokens against 5. Those two stood under a BLOCKED
review of the whole plan and were reviewed again and again, by the answer to the look of 2027-01-01T14:24Z; S3603 mended that the same day.

**The day before**, 2026-12-30T18:37Z to 12-31T18:37Z, read after the bars were set: 26 such tasks, the middle 6.1 minutes, 19 turns, 1.7 million tokens, 1 build, 89 s and 0.69 GiB. T11 is `WRONG` there too: 1.7 against 1.5 million
tokens, and 534 T07 at 66 turns against 60. So the bar on tokens is past on both days read, and no other bar on a middle is.

**The time target.** `note-mark-check` ruled RN-245 `PARTIAL` on this work: disk writes (S3684), and that nothing holds a one-word fix to the GM's minute (S3687). The two headings of minutes and memory were made more exact after these runs.

`look.py` beside this prints what the trigger reads.
