# S3485: how many tasks a day make session-turns counted as closed

The question: does the count of tasks closed a day, by which the session's tokens are divided, hold each task once and no withdrawn one?

**Answer: it did not on any of the 13 days from 2026-12-19 to 2026-12-31; after the change it does on all 13.**

Measured 2027-01-01, read-only, over `builder-pool.log` in the git common directory and the table that `make session-turns` prints, by `count.py` beside this
file: `make look-script SCRIPT=<it> ARGS=2026-12-19`. A day is New York's. A task is counted on the day of its first `done` line, under its own feature; a repair
and a task with a `withdrawn` line alone are not. The changed program's figures are from `KARO_GATE_OWN_BUILD=1 make session-turns`, laid beside the same count.

| day | before | after, and by `count.py` |
|---|---|---|
| 2026-12-19 | 220 | 116 |
| 2026-12-20 | 336 | 156 |
| 2026-12-21 | 169 | 131 |
| 2026-12-22 | 212 | 108 |
| 2026-12-23 | 267 | 256 |
| 2026-12-24 | 305 | 298 |
| 2026-12-25 | 555 | 521 |
| 2026-12-26 | 439 | 397 |
| 2026-12-27 | 135 | 133 |
| 2026-12-28 | 407 | 394 |
| 2026-12-29 | 198 | 189 |
| 2026-12-30 | 180 | 173 |
| 2026-12-31 | 202 | 189 |

- To 2026-12-22 most of the excess is bundles, whose lines name a task of another feature (`490:T94` in a line of 496). The last such line is of that day.
- From 2026-12-23 it is the withdrawn tasks and a few with no `done` line in the pool's log.
- The task's own figures, 274 and 145 for 2026-12-20, are by UTC day and hold the withdrawn ones.
