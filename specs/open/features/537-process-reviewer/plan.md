# Implementation Plan: expected times worked out blind, and a daily run that reads our times against them

**Price**: 3 to 5 points of the week, told 2026-12-31

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-31

## Summary

Its parts meet only in files whose form is fixed here, so that they can be built side by side: the estimates (T03), the program that sets the logged times beside
them (T02), and the run that starts the agents (T01) with their checklists (T04). T05 is the first real run. T06 folds in the four-hourly look, T07 adds validation when its report stands, and T08 looks back after a month. T11 adds the fourth subject, the changes that did not work out.

**What the goal can do without**: a report of its own (three stand or are being built), a page for the GM beyond the run's own, other projects. None is a task.
**What a script does in one task**: the first list of steps (T03). **An overhaul or not**: no.

No map or generator is touched, so there is no single-artifact target and no performance bookend.

## Rules Check

- **Grounding bookends**: N/A, nothing asserted about the world changes.
- **The GM's setting**: N/A, no setting detail.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

<!-- plan-archive: T01 to T02 moved to plan-done.md, 2026-12-31 (feature 375 FR-044) -->
### D3. Readers of the same times that stay (T02, T06; FR-015)

They are alarms or bars at another moment, not this look: `STOP_HOOKS_TIME_BUDGET.slow_hook_said` (a slow hook, at once), `BUILDER_STEP_WEIGHED.day_told` (a builders' step against the price it was
let in at), `COORDINATOR_KEPT_AWAKE.slow_climb_told` (a whole stage over a week) and the ratchets of `make done` and `make quick`. A flag for which an open task already stands is shown with its id and gets no second.

<!-- plan-archive: T01 to T05 moved to plan-done.md, 2026-12-31 (feature 375 FR-044) -->
### D5. The four-hourly look, figure by figure (T06; FR-015)

It asks what a task did needlessly, which is worth knowing within hours. How long things take goes to the daily run. `.settings/pace.json` gets a field that says which of the two judges a figure; `make pace` counts as before.

| | figures |
|---|---|
| stay with `pace-look` | `moved-s`, `compiled-before-s`, `optimized-s`, `same-text-again`, `builds-without-an-edit`, `tools-not-its-own`, `red-runs`, `turns-after-a-red`, `wait-s`, `turns`, `paper-turns`, `check-runs`, `hand-ins-refused`, `plan-review-min`, `between-builders-min`, `steps-refused-a-day-on`, `turns-an-hour`, `refusals-ten`, `rule-repeats`; closed speed tasks whose figure did not fall |
| go to the daily run, tasks' checklist | `work-min-to-10`, `-to-40`, `-to-150`, `-over-150`, `checks-other-min` |
| go to the daily run, promotion's checklist | `compile-min-a-change`, `wait-to-develop-min` |
| are taken out, `make step-times` asks it | `crate-times-usual`, `crates-tests-slower`, and the walk of the median task's steps (`steps_walked`) |

A task the daily run files says `FIGURE=none:"step-times <step>"`, so that `pace-look` does not judge its gain too. An open task that names a figure taken out is given that form.

### D6. The rules' home (T01 to T08)

A new ident, `PROCESS_REVIEWED_DAILY`: no standing one covers a run that reads all steps against blind estimates, and `TARGET_TIME_RATCHETED` holds pinned targets. T04 makes it, with a rule for each of D1, D2, D4 and D5's split. T01 to T03 are built
beside it and cite its rules by the time they hand in. T11 adds the rule for D8, `short_changes_asked`.

<!-- plan-archive: T01 to T05 moved to plan-done.md, 2026-12-31 (feature 375 FR-044) -->
### D8. The changes that did not work out (T11; FR-018 to FR-021)

- **The report**: `make changes-short`, a program in the crate T01 makes, called by D4 item 2 as the other reports are. It reads two records and runs none of their commands: `docs/process/*/measurements/looks.jsonl` as `staging` holds
  them, and `.tooling/logs/setting-trials.jsonl`. Both places stand in the run's settings file (FR-016).
- **Judged** is a change with a figure recorded `good`, `missed`, `damage` or `small` at a look in the window; it **fell short** where one is `missed`, `damage` or `small` (a true miss, let go as not worth a task of its own); how many were `small` is said beside the share. A change is counted once a window, however many figures or looks. A setting's trial is
  judged where its word is BETTER, WORSE or THE SAME, and fell short at the last two. Told apart and in no share: a miss no agent has checked yet (`checked` is false), what nobody could tell, and a figure marked `chance` or `other`, past its line but not by the change's doing.
- **What it prints**: the counts and shares for the last day, the last three days and the seven before those (GUESSES), the same for the tasks this run filed, and by which look it was. Then a numbered line a change: task and title, rule, figure with its line and value, and
  what became of it: **mended** (a later change is recorded as having mended it, or the task its look filed has landed), **taken out** (that task or the cause reader's `OUT` removed it), **let go** (`small`), or **open**, with the task's id, or that there is none.
  `NUMBER` is the share, and `SINCE=<time>` counts only changes landed after it.
- **The checklist**, `docs/process/question-lists/review-changes.md`, seven questions at the most (GUESS), four to begin with:
  1. Is the share higher than before by more than chance gives: twice its standard error (GUESS)?
  2. Do three or more (GUESS) have something in common: the rule, the kind of work, the program, the way they fell short, a number that was a guess?
  3. What might have prevented each: a trial on past cases, an earlier attempt that a search would have found, a question on a list the builder answers, or nothing? `WRONG` where one answer fits three or more.
  4. Was the change at fault, or its figure: the wrong thing counted, a line too strict, too few cases? `WRONG` where three or more are the figure's fault.
- **Its reader** is the `process-review` agent with this checklist. A numbered line here is `FINE` where a task holds the change or it was mended, taken out or let go, and `WRONG` where it is open with no task. Questions 2 to 4 count those let go with the others.
- **What is filed**: findings go to the one cause reader and count toward the three tasks of D4 item 5. The loss of such a finding is the tokens and minutes spent on the changes it names and on their mends, a day of the window. Its task names
  `make changes-short` as its command and lowers the share among changes landed since.
  T11 tells the cause reader how to look into such a finding: the changes' records and commits, not a step's time.
- **Not judged twice**: whether one filed task helped stays with D4 item 6. `unmeasured_asked_daily` asks of a change what nobody measured; this asks what several that fell short share.
- **The checklist for tasks**: it asks what share of the time went to compiling (T2) and how a task's time stands to its lines (T4), and nowhere how often a task compiled for them. T11 adds that as T7, from the compiles and lines
  that `make ttt` gives: `WRONG` where a told task compiled more than 5 times for up to 50 lines, and one more for each 50 beyond (GUESS). T11 sets the bar from how many compiles a change of that size needs; the last seven days only show how many tasks pass it, and it is never raised because many do. `builds-without-an-edit` stays with `pace-look`: it asks whether a build
  answered an edit, not how many edits were built one by one.
- **What it should take**: 1,746 records on 2026-12-31, a few MB: under a second (GUESS).
- Turned down: a new agent that judges each change anew. The look back has done that, with the figure in hand.

**Mended.** D8 T7's bar: it comes from how many compiles a change of that size needs, no longer from what tasks did in the last seven days; those only show how many pass it. T11's details say the same. Changed with it: D8's "Judged" now places a figure marked `chance` or `other`, told apart and in no share.

## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 The runner starts the run, and a program takes the answers | FR-003, FR-010 to FR-014, FR-016, FR-017 | a trial run on a made-up page: started, answered, three tasks filed at most, closed | - |
| T02 `make step-times`: each step's day, and what is flagged | FR-006 to FR-009, FR-016; SC-002, SC-003, SC-007 | the last seven days replayed, the flags listed with their loss | - |
| T03 The checklist, the blind estimator and the first estimates | FR-001 to FR-005; SC-001 | the estimates' file over 90 in 100 of the week's step time, with the saved prompts | - |
| T04 The checklists for tasks and promotion, the two agents, the ident | FR-005, FR-011, FR-012 | both agents tried on a page made by hand from a real day, one fault in it found | - |
| T05 The first real run, read whole | SC-002, SC-004 | the run on by itself; its page, answers and tokens; ten flags checked by hand | T01, T02, T03, T04 |
| T06 The four-hourly look folded in, promotion's report with it | FR-011, FR-015; SC-006 | one judge a figure; promotion's checklist answered from its own report | T05, S3354 |
| T07 Validation's checklist | FR-011 | a practice run's report answered, validation still off | T05, F534.T09 |
| T08 The look back after 30 days | FR-005, FR-014; SC-005 | the share of filed tasks that helped, what they cost and saved, told to the GM | T05; not before its date |
| T11 The changes that did not work out, a fourth report and checklist; compiles against lines asked of tasks | FR-018 to FR-021; SC-008 | the report on our own last three days, its checklist answered by the agent, five lines (GUESS) checked by hand | T01 |

- T01 to T04 start at once, side by side: no two write the same file. T02 tests on estimates of its own making in D1's form, T01 on a page of its own making.
- T04 lands first, being pages alone; T01 to T03 take its rule names from it.
- T05 waits for no report: `make ttt` stands, S3355 and S3347 only better it, and promotion's part is skipped until S3354.
- **Today**: T01 to T05. T06 follows S3354. T07 waits for F534.T09, T08 for 2027-01-30, thirty days (GUESS) after the first run.
- **T11** starts as soon as T01 has landed, since it builds in T01's crate. T05 does not wait for it: the first run goes without the fourth report if it is not in yet, and T11's own trial stands for its first reading.
- T09 and T10 are not of this plan: builders of T04 and T03 filed them for what they found.

## The price

The nine tasks fit in the 3 to 5 points told, T11 at some 0.3 of them (GUESSES): F534 had spent 2.1 points at 7 tasks done (`make work-price`, 2026-12-31), and T01 and T02 are larger than its usual task. The runs' own tokens and the tasks they file are outside this price: D7 says what they are held to.
