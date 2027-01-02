# Feature report - 538-coverage-overhaul

Written by `make feature-report F=538` from 86482 events (2026-12-31T23:16 to 2027-01-02T05:27 UTC), 68 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 538's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 151 h 14 min | 55% |
| thinking | 68 h 27 min | 25% |
| tests | 32 h 46 min | 12% |
| idle (over an hour) | 13 h 01 min | - |
| waiting: a background run | 6 h 45 min | 2% |
| waiting: the GM | 3 h 38 min | 1% |
| waiting: subagent | 2 h 29 min | 1% |
| waiting: round-arbiter | 2 h 07 min | 1% |
| review | 1 h 53 min | 1% |
| feature step | 1 h 32 min | 1% |
| waiting: spec-fidelity | 1 h 08 min | 0% |
| waiting: spec-cycle | 49 min | 0% |
| waiting: note-mark-check | 46 min | 0% |
| waiting: plan-review | 37 min | 0% |
| waiting: rule-check | 33 min | 0% |
| waiting: measure-reader | 24 min | 0% |
| waiting: analysis-read | 23 min | 0% |
| docs | 21 min | 0% |
| dispatching: spec review | 8 min | 0% |
| waiting: spec-amend | 7 min | 0% |
| edit | 4 min | 0% |
| writing the spec | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 4600 subagent tool call(s) (of 41616) are counted apart (0 by the subagent transcripts, 4600 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 386 run(s), 15 h 15 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 5 part(s), 92299 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19963 bytes, rows - to S3428)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19908 bytes, rows T02a to S3119)
- `report/02-the-critical-path-and-what-was-spent-3.md` (19980 bytes, rows T42 to S3403)
- `report/02-the-critical-path-and-what-was-spent-4.md` (19960 bytes, rows S3429 to S3538)
- `report/02-the-critical-path-and-what-was-spent-5.md` (14252 bytes, rows S2464 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 90 h 11 min |
| make builder-checks | 21 h 54 min |
| make wait-reply | 4 h 48 min |
| make promotion-fix | 2 h 25 min |
| make scratch-build | 2 h 23 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| plan-review | 233 | BLOCKED 135, CLEAR 81 |
| rule-check | 50 | BLOCKED 28, CLEAR 20 |
| note-mark-check | 41 | findings 36 |
| spec-fidelity | 27 | BLOCKED 7, CLEAR 9, findings 1 |
| round-arbiter | 24 | CLEAR 8, findings 15 |
| analysis-read | 17 | BLOCKED 14, CLEAR 3 |
| spec-amend | 7 | BLOCKED 1, FAITHFUL 6, findings 8 |
| spec-cycle | 7 | CLEAR 2, FAITHFUL 4 |
| measure-reader | 2 | findings 1 |
| web-fetch | 2 | - |
| builder-step-check | 1 | - |

## Rounds per checked thing (two or more)

In 1 part(s), 5217 bytes, cut at its rows (462 T555):

- `report/05-rounds-per-checked-thing-two-or-more-1.md` (5217 bytes, rows plan-review to spec-fidelity)

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 9 recorded in commits, 7 returned
- reversals (A -> B -> A): 4 - builder-checks.mk 00:44; builder-checks.mk 00:44; builder-checks.mk 00:44; builder-checks.mk 00:44
- check dispatches 0 over 20452 changed lines: cascade ratio 0.00
- tasks ticked: 52 of 53
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 52 (0.000) tagged of 52 tasks ticked; untagged `[bugfix]` lines naming a commit: 1; unclassified: 0 (all three counted: 1 of 52 (0.019, about 1 in 52.0))
- bugs filed by severity: showstopper 0, critical 0, major 2, minor 4, theoretical 1; with none said 0

## Tripwires (FR-010) - what fired, or would have

- 00:44 reversal:/karo/.worktrees/b3/scripts/make/builder-checks.mk
- 00:44 reversal:/karo/.worktrees/b3/scripts/make/builder-checks.mk
- 00:44 reversal:/karo/.worktrees/b3/scripts/make/builder-checks.mk
- 00:44 reversal:/karo/.worktrees/b3/scripts/make/builder-checks.mk

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T10 | 27 min | 20 min | 7 min | 7 | 4, 4, 2, 3, 2, 3, 3, 7 |
| T43 | 6 min | 5 min | 1 min | 2 | 4, 1, 1 |
| T03 | 53 min | 50 min | 3 min | 5 | 11, 1, 32, 4, 1, 3 |
| T04 | 26 min | 6 min | 20 min | 2 | 3, 3, 20 |
| T05 | 21 min | 0 min | 21 min | 1 | 0, 21 |
| T06 | 10 min | 0 min | 10 min | 0 | 10 |
| T07 | 28 min | 24 min | 3 min | 2 | 22, 3, 3 |
| T11 | 16 min | 0 min | 16 min | 0 | 16 |
| T12 | 6 min | 0 min | 6 min | 0 | 6 |
| T13 | 9 min | 0 min | 9 min | 0 | 9 |
| T31 | 2 min | 0 min | 2 min | 0 | 2 |
| T46 | 10 min | 0 min | 10 min | 0 | 10 |
| T16 | 1 h 13 min | 1 h 06 min | 8 min | 7 | 30, 1, 20, 2, 1, 9, 3, 8 |
| T47 | 7 min | 0 min | 7 min | 0 | 7 |
| T48 | 14 min | 13 min | 1 min | 1 | 13, 1 |
| T49 | 1 min | 0 min | 1 min | 0 | 1 |
| T50 | 5 min | 0 min | 5 min | 0 | 5 |
| T51 | 14 min | 13 min | 1 min | 1 | 13, 1 |
| T52 | 8 min | 2 min | 6 min | 2 | 1, 1, 6 |
| T45 | 3 min | 3 min | 1 min | 1 | 3, 1 |
| T53 | 24 min | 10 min | 14 min | 3 | 1, 7, 2, 14 |
| T54 | 7 min (open) | 0 min | 7 min | 0 | 7 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T10 | 23:03-23:07 | plan-review BLOCKED | 82 | 29 | 4 | 0 | plan-review x1 (2 min) |
| T10 | 23:07-23:12 | plan-review BLOCKED | 89 | 39 | 4 | 0 | plan-review x1 (3 min) |
| T10 | 23:12-23:13 | plan-review CLEAR | 25 | 14 | 2 | 0 | plan-review x1 (1 min) |
| T10 | 23:13-23:16 | plan-review CLEAR | 78 | 27 | 3 | 0 | analysis-read x1, plan-review x1 (9 min) |
| T10 | 23:16-23:17 | spec-fidelity BLOCKED | 28 | 16 | 2 | 0 | spec-fidelity x1 (1 min) |
| T10 | 23:17-23:20 | plan-review BLOCKED | 43 | 23 | 3 | 0 | plan-review x1 (1 min) |
| T10 | 23:20-23:23 | round-arbiter findings | 64 | 22 | 8 | 0 | round-arbiter x1 (1 min) |
| T10 | 23:23-23:30 | the tick or the last event | 169 | 56 | 10 | 0 | - |
| T43 | 23:30-23:35 | plan-review BLOCKED | 52 | 33 | 4 | 0 | plan-review x2 (4 min) |
| T43 | 23:35-23:35 | plan-review CLEAR | 15 | 5 | 1 | 0 | - |
| T43 | 23:35-23:36 | the tick or the last event | 7 | 5 | 1 | 0 | - |
| T03 | 00:11-00:23 | spec-fidelity | 243 | 60 | 11 | 0 | plan-review x1 (2 min) |
| T03 | 00:23-00:23 | plan-review BLOCKED | 41 | 4 | 1 | 0 | - |
| T03 | 00:23-00:55 | plan-review BLOCKED | 714 | 236 | 30 | 0 | plan-review x1 (3 min) |
| T03 | 00:55-00:59 | plan-review CLEAR | 92 | 27 | 4 | 0 | plan-review x3 (11 min) |
| T03 | 00:59-01:01 | plan-review BLOCKED | 4 | 8 | 1 | 0 | - |
| T03 | 01:01-01:04 | the tick or the last event | 29 | 16 | 3 | 0 | - |
| T04 | 01:05-01:08 | plan-review BLOCKED | 59 | 12 | 3 | 0 | plan-review x1 (1 min) |
| T04 | 01:08-01:10 | round-arbiter findings | 57 | 11 | 4 | 0 | round-arbiter x1 (0 min) |
| T04 | 01:10-01:31 | the tick or the last event | 336 | 85 | 2 | 20 | plan-review x1 (2 min) |
| T05 | 01:31-01:31 | plan-review BLOCKED | 0 | 0 | 0 | 0 | - |
| T05 | 01:31-01:52 | the tick or the last event | 390 | 115 | 0 | 21 | - |
| T06 | 01:52-02:02 | the tick or the last event | 132 | 36 | 3 | 10 | - |
| T07 | 02:02-02:24 | plan-review BLOCKED | 222 | 48 | 7 | 22 | plan-review x1 (1 min) |
| T07 | 02:24-02:27 | plan-review CLEAR | 40 | 8 | 0 | 3 | plan-review x1 (0 min) |
| T07 | 02:27-02:30 | the tick or the last event | 24 | 10 | 0 | 3 | - |
| T11 | 02:30-02:46 | the tick or the last event | 533 | 76 | 0 | 15 | - |
| T12 | 02:46-02:53 | the tick or the last event | 69 | 14 | 0 | 6 | - |
| T13 | 02:53-03:02 | the tick or the last event | 74 | 19 | 0 | 9 | - |
| T31 | 03:02-03:04 | the tick or the last event | 16 | 4 | 0 | 2 | - |
| T46 | 03:04-03:14 | the tick or the last event | 118 | 28 | 0 | 10 | - |
| T16 | 03:04-03:35 | plan-review BLOCKED | 339 | 89 | 0 | 30 | analysis-read x1, plan-review x2 (15 min) |
| T16 | 03:35-03:36 | plan-review BLOCKED | 11 | 3 | 0 | 1 | - |
| T16 | 03:36-03:56 | plan-review CLEAR | 245 | 73 | 0 | 20 | plan-review x2, rule-check x2 (5 min) |
| T16 | 03:56-03:57 | plan-review BLOCKED | 38 | 6 | 0 | 2 | plan-review x1 (2 min) |
| T16 | 03:57-03:58 | plan-review BLOCKED | 26 | 4 | 0 | 1 | - |
| T16 | 03:58-04:07 | plan-review BLOCKED | 112 | 33 | 0 | 9 | plan-review x1 (1 min) |
| T16 | 04:07-04:10 | round-arbiter CLEAR | 20 | 9 | 1 | 3 | round-arbiter x1 (1 min) |
| T16 | 04:10-04:17 | the tick or the last event | 215 | 45 | 0 | 8 | plan-review x1 (21 min) |
| T47 | 03:14-03:21 | the tick or the last event | 89 | 21 | 0 | 7 | - |
| T48 | 03:21-03:35 | plan-review BLOCKED | 132 | 40 | 0 | 13 | analysis-read x1, plan-review x2 (15 min) |
| T48 | 03:35-03:36 | the tick or the last event | 11 | 3 | 0 | 1 | - |
| T49 | 03:36-03:37 | the tick or the last event | 8 | 2 | 0 | 1 | - |
| T50 | 03:37-03:42 | the tick or the last event | 50 | 17 | 0 | 5 | - |
| T51 | 03:42-03:56 | plan-review CLEAR | 185 | 52 | 0 | 13 | plan-review x2, rule-check x2 (5 min) |
| T51 | 03:56-03:56 | the tick or the last event | 8 | 2 | 0 | 1 | - |
| T52 | 03:56-03:57 | plan-review BLOCKED | 30 | 4 | 0 | 1 | plan-review x1 (2 min) |
| T52 | 03:57-03:58 | plan-review BLOCKED | 26 | 4 | 0 | 1 | - |
| T52 | 03:58-04:04 | the tick or the last event | 64 | 23 | 0 | 6 | - |
| T45 | 04:04-04:07 | plan-review BLOCKED | 48 | 10 | 0 | 3 | plan-review x1 (1 min) |
| T45 | 04:07-04:08 | the tick or the last event | 8 | 3 | 0 | 1 | - |
| T53 | 04:56-04:57 | plan-review BLOCKED | 53 | 13 | 3 | 0 | - |
| T53 | 04:57-05:04 | round-arbiter CLEAR | 236 | 88 | 9 | 0 | plan-review x1, round-arbiter x1 (4 min) |
| T53 | 05:04-05:06 | plan-review BLOCKED | 16 | 21 | 2 | 0 | - |
| T53 | 05:06-05:20 | the tick or the last event | 273 | 140 | 14 | 0 | analysis-read x1, rule-check x2 (11 min) |
| T54 | 05:20-05:27 | the tick or the last event | 127 | 56 | 6 | 0 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T10 | 23:03 | started (`make task-start`) | |
| T10 | 23:07 | plan-review returned BLOCKED (2 min) | |
| T10 | 23:12 | plan-review returned BLOCKED (3 min) | |
| T10 | 23:13 | plan-review returned CLEAR (1 min) | |
| T10 | 23:16 | plan-review returned CLEAR (1 min) | |
| T10 | 23:17 | spec-fidelity returned BLOCKED (1 min) | |
| T10 | 23:20 | plan-review returned BLOCKED (1 min) | |
| T10 | 23:21 | analysis-read returned BLOCKED (7 min) | |
| T10 | 23:23 | round-arbiter returned findings (1 min) | |
| T10 | 23:30 | ticked | |
| T43 | 23:30 | started (`make task-start`) | |
| T43 | 23:35 | plan-review returned BLOCKED (1 min) | |
| T43 | 23:35 | plan-review returned CLEAR (3 min) | |
| T43 | 23:36 | ticked | |
| T03 | 00:11 | started (`make task-start`) | |
| T03 | 00:23 | plan-review returned BLOCKED (2 min) | |
| T03 | 00:55 | plan-review returned BLOCKED (3 min) | |
| T03 | 00:59 | plan-review returned CLEAR (1 min) | |
| T03 | 01:01 | plan-review returned BLOCKED (2 min) | |
| T03 | 01:04 | ticked | |
| T04 | 01:05 | started (`make task-start`) | |
| T04 | 01:08 | plan-review returned BLOCKED (1 min) | |
| T04 | 01:10 | round-arbiter returned findings (0 min) | |
| T04 | 01:31 | ticked | |
| T05 | 01:31 | started (`make task-start`) | |
| T05 | 01:31 | plan-review returned BLOCKED (2 min) | |
| T05 | 01:52 | ticked | |
| T06 | 01:52 | started (`make task-start`) | |
| T06 | 02:02 | ticked | |
| T07 | 02:02 | started (`make task-start`) | |
| T07 | 02:24 | plan-review returned BLOCKED (1 min) | |
| T07 | 02:27 | plan-review returned CLEAR (0 min) | |
| T07 | 02:30 | ticked | |
| T11 | 02:30 | started (`make task-start`) | |
| T11 | 02:46 | ticked | |
| T12 | 02:46 | started (`make task-start`) | |
| T12 | 02:53 | ticked | |
| T13 | 02:53 | started (`make task-start`) | |
| T13 | 03:02 | ticked | |
| T31 | 03:02 | started (`make task-start`) | |
| T31 | 03:04 | ticked | |
| T46 | 03:04 | started (`make task-start`) | |
| T46 | 03:14 | ticked | |
| T16 | 03:04 | started (`make task-start`) | |
| T16 | 03:35 | plan-review returned BLOCKED (1 min) | |
| T16 | 03:36 | plan-review returned BLOCKED (1 min) | |
| T16 | 03:45 | analysis-read returned BLOCKED (13 min) | |
| T16 | 03:56 | plan-review returned CLEAR (1 min) | |
| T16 | 03:56 | rule-check returned BLOCKED (1 min) | |
| T16 | 03:56 | rule-check returned CLEAR (1 min) | |
| T16 | 03:57 | plan-review returned BLOCKED (2 min) | |
| T16 | 03:58 | plan-review returned BLOCKED (2 min) | |
| T16 | 04:07 | plan-review returned BLOCKED (1 min) | |
| T16 | 04:10 | round-arbiter returned CLEAR (1 min) | |
| T16 | 04:17 | ticked | |
| T47 | 03:14 | started (`make task-start`) | |
| T47 | 03:21 | ticked | |
| T48 | 03:21 | started (`make task-start`) | |
| T48 | 03:35 | plan-review returned BLOCKED (1 min) | |
| T48 | 03:36 | ticked | |
| T49 | 03:36 | started (`make task-start`) | |
| T49 | 03:37 | ticked | |
| T50 | 03:37 | started (`make task-start`) | |
| T50 | 03:42 | ticked | |
| T51 | 03:42 | started (`make task-start`) | |
| T51 | 03:45 | analysis-read returned BLOCKED (13 min) | |
| T51 | 03:56 | plan-review returned CLEAR (1 min) | |
| T51 | 03:56 | ticked | |
| T52 | 03:56 | started (`make task-start`) | |
| T52 | 03:56 | rule-check returned BLOCKED (1 min) | |
| T52 | 03:56 | rule-check returned CLEAR (1 min) | |
| T52 | 03:57 | plan-review returned BLOCKED (2 min) | |
| T52 | 03:58 | plan-review returned BLOCKED (2 min) | |
| T52 | 04:04 | ticked | |
| T45 | 04:04 | started (`make task-start`) | |
| T45 | 04:07 | plan-review returned BLOCKED (1 min) | |
| T45 | 04:08 | ticked | |
| T53 | 04:56 | started (`make task-start`) | |
| T53 | 04:57 | plan-review returned BLOCKED (6 min) | |
| T53 | 05:04 | round-arbiter returned CLEAR (1 min) | |
| T53 | 05:06 | plan-review returned BLOCKED (3 min) | |
| T53 | 05:18 | rule-check returned CLEAR (1 min) | |
| T53 | 05:18 | rule-check returned CLEAR (1 min) | |
| T53 | 05:20 | ticked | |
| T54 | 05:20 | started (`make task-start`) | |
| T54 | 05:20 | analysis-read returned BLOCKED (10 min) | |

## What each check cost, per changed line (20452 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| plan-review | 216 | 9 h 14 min | 114146k | 2302.3k | 0.011 | 5.6k |
| rule-check | 48 | 51 min | 15154k | 281.9k | 0.002 | 0.7k |
| spec-fidelity | 18 | 20 min | 4434k | 100.2k | 0.001 | 0.2k |
| spec-fidelity-verify | 6 | 9 min | 1690k | 30.5k | 0.000 | 0.1k |

This report took 103.2 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
