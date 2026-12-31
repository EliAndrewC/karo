# S3377: what a freed place waited for, and a ranking kept for it

Read 2026-12-31 on 22 cores at a load of 45 to 61, so in processor seconds, never clock time. The probe ran the runner's own steps in an UNOPTIMIZED
test build, over a copy of the live logs and refs with three trees freed. It costs about 3 times the runner: a ranking took some 15 s there and 4.9 s in
`make builder-next`, the task's own figure.

## One pass, part by part

| part | processor seconds |
|---|---|
| a ranking made afresh | 7.2 to 21.6 |
| the open places counted | 4.3 to 9.9 |
| the look for waits that can never end | 0.6 to 6.4 |
| the stopped builders read | 1.1 to 4.1 |
| what the walk stands on | 0.1 to 0.3 |
| the refused tasks held back | 0.03 to 0.2 |

## From a place free to its pick, the same task (S3351) picked each time

| | processor seconds |
|---|---|
| ranking begun then | 10.8 and 23.9 |
| ranking kept | 1.9 and 3.2 |

Read before the next ranking had a thread of its own; the pick from a kept ranking is the same step in both. The 23.9 is doubtful: an earlier probe may still have been running over the same copy.

## What hand-ins did to the specs (`hand-ins.py`, the hand-ins of 2026-12-31 on `staging`)

| read at | hand-ins | closed their task alone | touched no spec | filed or edited another task |
|---|---|---|---|---|
| about 22:45Z | 251 | 125 | 24 | 102 |
| about 22:55Z | 248 | 121 | 24 | 103 |

The first two groups keep the ranking, the third ends it (S3403). The script reads the last 1,000 moves of `staging`, so its earliest cases drop out.

## Before: a place freed to its next task, within 5 minutes (`gaps.py <since>`)

| since | places | median s | within 10 s | briefs refused a hundred starts |
|---|---|---|---|---|
| 2026-12-30T22:00Z | 171 | 35.0 | 23 | 0.0 |
| 2026-12-31T14:30Z | 61 | 43.0 | 3 | 0.0 |

## Before: the four parts (`parts.py <since>`), median and 90th percentile, seconds

`parts.py` is the filer's `gap.py` with two things changed. It leaves no place out for having waited long: one a pass found no task for, by its `run-places` row, is
counted apart instead. And it pairs a freed place with the next tree taken anywhere, since the trees outnumber the builders. Light builders are left out.

| | since 2026-12-30T22:00Z | since 2026-12-31T14:30Z |
|---|---|---|
| places no task could start at | 68 | 4 |
| places a task could start at | 140 | 63 |
| hand-in to its end read | 8, 13 | 10, 14 |
| end read to the pass that filled the place | 2, 29 | 2, 55 |
| pass to tree taken | 7, 36 | 17, 50 |
| tree taken to process | 8, 21 | 14, 24 |
| **place free to tree taken** | 22, 77 | 37, 98 |

So of the 116 s the filer read at the 90th percentile between an end and its pass, places with no task to start account for part: without them it is 55 s over the same hours.

## NOT measured

The live runner after the change (the `looks` trigger of S3377 reads it); the parts of a pass ahead of the picks that write logs; and how
the 55 s split between a pass's own starts and its notices.
