# Feature report - 537-process-reviewer

Written by `make feature-report F=537` from 9920 events (2026-12-31T19:28 to 2027-01-01T15:49 UTC), 36 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 537's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 19 h 04 min | 54% |
| thinking | 10 h 01 min | 28% |
| tests | 3 h 08 min | 9% |
| waiting: the GM | 1 h 33 min | 4% |
| feature step | 33 min | 2% |
| waiting: a background run | 31 min | 1% |
| review | 22 min | 1% |
| waiting: spec-fidelity-verify | 3 min | 0% |
| waiting: spec-fidelity | 2 min | 0% |
| waiting: subagent | 2 min | 0% |
| waiting: spec-cycle | 2 min | 0% |
| edit | 2 min | 0% |
| docs | 1 min | 0% |
| waiting: round-arbiter | 1 min | 0% |
| dispatching: spec review | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 867 subagent tool call(s) (of 4758) are counted apart (0 by the subagent transcripts, 867 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 62 run(s), 3 h 34 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 1 part(s), 15831 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (15831 bytes, rows - to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 9 h 30 min |
| make builder-checks | 2 h 50 min |
| make wait-reply | 41 min |
| make lane | 38 min |
| make promotion-report | 31 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| plan-review | 37 | BLOCKED 21, CLEAR 14 |
| spec-fidelity | 7 | BLOCKED 2, findings 3 |
| round-arbiter | 4 | CLEAR 2, findings 2 |
| analysis-read | 2 | BLOCKED 2 |
| rule-check | 2 | BLOCKED 2 |
| spec-amend | 2 | FAITHFUL 2, findings 6 |
| general-purpose | 1 | findings 1 |
| spec-cycle | 1 | FAITHFUL 2, findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| plan-review | plan-534-validation-back-on-T09-69d073ba | 4 |
| plan-review | plan-537-process-reviewer-T01-842f3a34 | 3 |
| plan-review | plan-537-process-reviewer-T02-842f3a34 | 2 |
| plan-review | plan-537-process-reviewer-T03-69d073ba | 2 |
| plan-review | plan-537-process-reviewer-T06-842f3a34 | 2 |
| plan-review | plan-537-process-reviewer-T11-69d073ba | 2 |
| plan-review | plan-537-process-reviewer-T14-69d073ba | 2 |
| plan-review | plan-standalone-tasks-S3347-30c57af4 | 2 |
| plan-review | plan-standalone-tasks-S3353-6fd2f3dd | 2 |
| plan-review | plan-standalone-tasks-S3354-69d073ba | 2 |
| plan-review | plan-standalone-tasks-S3355-30c57af4 | 2 |
| plan-review | plan-standalone-tasks-S3368-a217cabf | 2 |
| plan-review | plan-standalone-tasks-S3377-6fd2f3dd | 2 |
| plan-review | plan-standalone-tasks-S3402-01129d6b | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 11 recorded in commits, 2 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 14140 changed lines: cascade ratio 0.00
- tasks ticked: 30 of 31
- regressions (471 T18, `make task-add REGRESSES=`): 3 of 30 (0.100, about 1 in 10.0) tagged of 30 tasks ticked; untagged `[bugfix]` lines naming a commit: 1; unclassified: 1 (all three counted: 5 of 30 (0.167, about 1 in 6.0))
- bugs filed by severity: showstopper 0, critical 0, major 1, minor 6, theoretical 0; with none said 0

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (14140 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| plan-review | 36 | 1 h 46 min | 22181k | 389.0k | 0.003 | 1.6k |
| spec-fidelity | 5 | 9 min | 1895k | 40.6k | 0.000 | 0.1k |
| spec-fidelity-verify | 2 | 4 min | 650k | 10.8k | 0.000 | 0.0k |
| rule-check | 2 | 2 min | 433k | 10.9k | 0.000 | 0.0k |

This report took 93.0 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
