# Feature report - 532-factory-own-project

Written by `make feature-report F=532` from 73163 events (2026-12-28T14:46 to 2026-12-31T19:13 UTC), 120 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 532's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 97 h 59 min | 49% |
| thinking | 63 h 24 min | 32% |
| idle (over an hour) | 51 h 09 min | - |
| tests | 12 h 32 min | 6% |
| waiting: round-arbiter | 4 h 48 min | 2% |
| waiting: a background run | 4 h 15 min | 2% |
| waiting: the GM | 3 h 47 min | 2% |
| feature step | 2 h 14 min | 1% |
| waiting: subagent | 2 h 13 min | 1% |
| review | 2 h 08 min | 1% |
| waiting: builder-step-check | 1 h 10 min | 1% |
| waiting: spec-fidelity | 53 min | 0% |
| waiting: builder | 51 min | 0% |
| waiting: escalation-check | 33 min | 0% |
| waiting: message-check | 23 min | 0% |
| waiting: spec-amend | 12 min | 0% |
| docs | 9 min | 0% |
| waiting: impl-drift | 8 min | 0% |
| dispatching: spec review | 5 min | 0% |
| waiting: measure-reader | 4 min | 0% |
| edit | 4 min | 0% |
| waiting: spec-fidelity-verify | 3 min | 0% |
| writing the spec | 3 min | 0% |
| waiting: spec-cycle | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| waiting: rule-check | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| gate | 0 min | 0% |

The session's own time above; its 6372 subagent tool call(s) (of 35059) are counted apart (0 by the subagent transcripts, 6372 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 434 run(s), 21 h 50 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 5 part(s), 88018 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19989 bytes, rows - to S131)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19993 bytes, rows S2121 to S2764)
- `report/02-the-critical-path-and-what-was-spent-3.md` (19992 bytes, rows T60 to S2717)
- `report/02-the-critical-path-and-what-was-spent-4.md` (19922 bytes, rows S2733 to S2735)
- `report/02-the-critical-path-and-what-was-spent-5.md` (9802 bytes, rows S2734 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 49 h 02 min |
| make builder-checks | 23 h 50 min |
| make guard-messages | 4 h 38 min |
| make wait-reply | 3 h 45 min |
| make split-count | 2 h 56 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| plan-review | 151 | BLOCKED 92, CLEAR 44 |
| spec-fidelity | 109 | BLOCKED 53, CLEAR 40, findings 2 |
| rule-check | 103 | BLOCKED 37, CLEAR 56 |
| builder | 17 | BLOCKED 1, CLEAR 6, findings 2 |
| round-arbiter | 16 | CLEAR 4, findings 13 |
| escalation-check | 14 | findings 12 |
| impl-drift | 11 | clean 4 |
| builder-step-check | 8 | BLOCKED 1, findings 1 |
| message-check | 8 | FAIL 4, PASS 4 |
| general-purpose | 5 | BLOCKED 2, CLEAR 1 |
| spec-amend | 5 | CLEAR 1, FAITHFUL 9, findings 12 |
| spec-cycle | 5 | BLOCKED 1, FAITHFUL 6, findings 2 |
| measure-reader | 2 | findings 1 |
| web-fetch | 2 | - |
| spec-fidelity-verify | 1 | FAITHFUL 1, findings 4 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | foreground-hooks | 4 |
| plan-review | plan-532-factory-own-project-T81-a00c02e1 | 4 |
| rule-check | plan-standalone-tasks-S2621-dae7ba86 | 4 |
| spec-fidelity | plan-standalone-tasks-S2465-46769ccb | 4 |
| spec-fidelity | plan-standalone-tasks-S2625-46769ccb | 4 |
| general-purpose | plan-standalone-tasks-S2605-d4eb6a93 | 3 |
| impl-drift | b-maps_moved | 3 |
| impl-drift | b-work_budget | 3 |
| impl-drift | b-work_budget_review | 3 |
| plan-review | plan-532-factory-own-project-T33-aee352d0 | 3 |
| plan-review | plan-532-factory-own-project-T38-aa471ecd | 3 |
| plan-review | plan-532-factory-own-project-T67-79867ddb | 3 |
| plan-review | plan-standalone-tasks-S2717-aa471ecd | 3 |
| plan-review | plan-standalone-tasks-S2780-a00c02e1 | 3 |
| plan-review | plan-standalone-tasks-S2801-a00c02e1 | 3 |
| plan-review | plan-standalone-tasks-S2865-46769ccb | 3 |
| rule-check | plan-532-factory-own-project-T11-be00be37 | 3 |
| rule-check | plan-standalone-tasks-S2625-eef4986d | 3 |
| spec-fidelity | plan-standalone-tasks-S2455-79867ddb | 3 |
| spec-fidelity | plan-standalone-tasks-S2460-a73ab23d | 3 |
| spec-fidelity | plan-standalone-tasks-S2555-fb28bb90 | 3 |
| spec-fidelity | plan-standalone-tasks-S2586-aa471ecd | 3 |
| spec-fidelity | plan-standalone-tasks-S2609-aa471ecd | 3 |
| spec-fidelity | plan-standalone-tasks-S2614-e5c77860 | 3 |
| spec-fidelity | plan-standalone-tasks-S2621-a00c02e1 | 3 |
| impl-drift | bundle | 2 |
| message-check | builder-confine-hooks | 2 |
| plan-review | plan-532-factory-own-project-T06-aee352d0 | 2 |
| plan-review | plan-532-factory-own-project-T07-46769ccb | 2 |
| plan-review | plan-532-factory-own-project-T10-a00c02e1 | 2 |
| plan-review | plan-532-factory-own-project-T11-aee352d0 | 2 |
| plan-review | plan-532-factory-own-project-T21-aee352d0 | 2 |
| plan-review | plan-532-factory-own-project-T23-fb28bb90 | 2 |
| plan-review | plan-532-factory-own-project-T24-79867ddb | 2 |
| plan-review | plan-532-factory-own-project-T25-a00c02e1 | 2 |
| plan-review | plan-532-factory-own-project-T31-69d073ba | 2 |
| plan-review | plan-532-factory-own-project-T39-aee352d0 | 2 |
| plan-review | plan-532-factory-own-project-T48-842f3a34 | 2 |
| plan-review | plan-532-factory-own-project-T53-6fd2f3dd | 2 |
| plan-review | plan-532-factory-own-project-T60-a73ab23d | 2 |
| plan-review | plan-532-factory-own-project-T64-79867ddb | 2 |
| plan-review | plan-532-factory-own-project-T71-aee352d0 | 2 |
| plan-review | plan-532-factory-own-project-T75-79867ddb | 2 |
| plan-review | plan-532-factory-own-project-T77-aee352d0 | 2 |
| plan-review | plan-532-factory-own-project-T77-fb28bb90 | 2 |
| plan-review | plan-532-factory-own-project-T79-fb28bb90 | 2 |
| plan-review | plan-532-factory-own-project-T91-46769ccb | 2 |
| plan-review | plan-532-factory-own-project-T97-aee352d0 | 2 |
| plan-review | plan-standalone-tasks-S2614-e5c77860 | 2 |
| plan-review | plan-standalone-tasks-S2632-a00c02e1 | 2 |
| plan-review | plan-standalone-tasks-S2662-aee352d0 | 2 |
| plan-review | plan-standalone-tasks-S2791-79867ddb | 2 |
| plan-review | plan-standalone-tasks-S2797-a00c02e1 | 2 |
| plan-review | plan-standalone-tasks-S2810-aee352d0 | 2 |
| plan-review | plan-standalone-tasks-S2812-a73ab23d | 2 |
| plan-review | plan-standalone-tasks-S2823-46769ccb | 2 |
| plan-review | plan-standalone-tasks-S2833-aee352d0 | 2 |
| plan-review | plan-standalone-tasks-S2835-aee352d0 | 2 |
| plan-review | plan-standalone-tasks-S2855-fb28bb90 | 2 |
| plan-review | plan-standalone-tasks-S2860-a4adae92 | 2 |
| plan-review | plan-standalone-tasks-S2893-a00c02e1 | 2 |
| plan-review | plan-standalone-tasks-S2897-46769ccb | 2 |
| rule-check | plan-532-factory-own-project-T06-be00be37 | 2 |
| rule-check | plan-532-factory-own-project-T07-eef4986d | 2 |
| rule-check | plan-532-factory-own-project-T10-dae7ba86 | 2 |
| rule-check | plan-532-factory-own-project-T25-dae7ba86 | 2 |
| rule-check | plan-532-factory-own-project-T60-fdc79e69 | 2 |
| rule-check | plan-standalone-tasks-S1384-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2430-fd79b246 | 2 |
| rule-check | plan-standalone-tasks-S2601-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2605-d4eb6a93 | 2 |
| rule-check | plan-standalone-tasks-S2605-fdc79e69 | 2 |
| rule-check | plan-standalone-tasks-S2609-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2617-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2625-8e11a6ab | 2 |
| rule-check | plan-standalone-tasks-S2626-be00be37 | 2 |
| rule-check | plan-standalone-tasks-S2632-dae7ba86 | 2 |
| rule-check | plan-standalone-tasks-S2633-be00be37 | 2 |
| rule-check | plan-standalone-tasks-S2635-1647167a | 2 |
| rule-check | plan-standalone-tasks-S2658-f430861c | 2 |
| rule-check | plan-standalone-tasks-S2717-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2860-2da6ceb0 | 2 |
| rule-check | plan-standalone-tasks-S2865-eef4986d | 2 |
| spec-fidelity | plan-532-factory-own-project-T01-46769ccb | 2 |
| spec-fidelity | plan-532-factory-own-project-T03-aee352d0 | 2 |
| spec-fidelity | plan-532-factory-own-project-T04-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2091-2b23584e | 2 |
| spec-fidelity | plan-standalone-tasks-S2274-4ab9c28f | 2 |
| spec-fidelity | plan-standalone-tasks-S2275-e5c77860 | 2 |
| spec-fidelity | plan-standalone-tasks-S2276-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2279-4ab9c28f | 2 |
| spec-fidelity | plan-standalone-tasks-S2425-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S2441-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2442-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2445-a4adae92 | 2 |
| spec-fidelity | plan-standalone-tasks-S2449-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2497-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2511-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S2518-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2532-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2592-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2601-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2605-a73ab23d | 2 |
| spec-fidelity | plan-standalone-tasks-S2616-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S2617-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2626-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2632-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2633-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2635-fb28bb90 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 70 recorded in commits, 53 returned
- reversals (A -> B -> A): 1 - S2609.md 19:37
- check dispatches 11 over 40312 changed lines: cascade ratio 0.00
- tasks ticked: 96 of 97
- regressions (471 T18, `make task-add REGRESSES=`): 1 of 96 (0.010, about 1 in 96.0) tagged of 96 tasks ticked; untagged `[bugfix]` lines naming a commit: 1; unclassified: 0 (all three counted: 2 of 96 (0.021, about 1 in 48.0))
- bugs filed by severity: showstopper 1, critical 0, major 0, minor 1, theoretical 1; with none said 0

## Tripwires (FR-010) - what fired, or would have

- 19:37 reversal:/diagram/.worktrees/b6/specs/open/standalone-tasks/S2609.md

## What each check cost, per changed line (40312 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 94 | 4 h 02 min | 70055k | 1181.2k | 0.002 | 1.7k |
| plan-review | 136 | 4 h 40 min | 62790k | 1412.8k | 0.003 | 1.6k |
| rule-check | 93 | 2 h 10 min | 38924k | 957.9k | 0.002 | 1.0k |
| spec-fidelity-verify | 11 | 18 min | 4854k | 100.9k | 0.000 | 0.1k |
| escalation-check | 14 | 9 min | 1260k | 37.2k | 0.000 | 0.0k |
| impl-drift | 4 | 1 min | 151k | 7.8k | 0.000 | 0.0k |
| message-check | 9 | 2 min | 127k | 12.7k | 0.000 | 0.0k |

This report took 460.3 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
