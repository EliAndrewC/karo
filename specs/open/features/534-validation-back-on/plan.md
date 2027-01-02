# Implementation Plan: validation is cleared of its reviews and its lint fault, run once for practice, and shown to the GM

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-30

**Price**: 4 to 7 points, told 2026-12-31T03:18:37Z
**Estimate**: 1 to 2 points of the week up to the stop, 4 to 7 for the whole (GUESS; how it was reached is at the end)
**Estimate, 2027-01-02**: about 9 points through the speed-ups, over the price told: about 6 spent, about 3 to come (GUESS; the sums are at the end). The real
batch and the removal come on top.

## Summary

Four tasks, then a stop. Three clear the ground: the lint fixer, the whole-batch review, the two other reviews. The fourth is the practice run. The GM is shown
what it found, and what comes after is planned from that talk. It is named below with what it waits for, and no more.

On 2027-01-02 the GM asked for the speed-ups before that talk: T26 to T35 and S3547, below. Every check can pass without T30, T31 and T32, but the times of
`measurements/2027-01-02/expected-times.md` are not expected without them. No part is a script's work in one task. It is no overhaul: each task mends its own cause.

No map or generator is touched, so there is no single-artifact target and no performance bookend.

## Rules Check

- **Grounding bookends**: N/A, nothing asserted about the world changes.
- **The GM's setting**: N/A, no setting detail.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

<!-- plan-archive: T01 to T04 moved to plan-done.md, 2026-12-31 (feature 375 FR-044) -->
## Tasks

**Mended.** caching-checklist: already covered, by question 3 of docs/process/question-lists/speed-ups.md, which asks of any slow step whether a
proper cache would make it fast (the GM's ask of 2026-12-30, landed the same day); every speed-up task is given it.

**Mended.** Validation report: named in the list below the table, as T09, which built it and is closed.

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 The lint fixer takes out no import a build setup needs, and holds back the fixes that change code | FR-005, FR-006, FR-007; S1108 | the files S1108 names keep their imports, a second run changes nothing, and the checks begin once | - |
| T02 The whole-batch review is taken out with its code and its setting | FR-008 | `make tier-review`, the `tier-cycle` agent and `review-tier` are gone, and a promotion still goes through | - |
| T03 Validation neither runs nor waits for `process-drift` or `message-check` | FR-009, FR-010 | `make hooks-test` is green over unreviewed wordings and red over one too long | - |
| T04 The practice run, timed, and its findings written up for the GM | FR-011, FR-012 | a results page: each step's time, what was wasted and why, biggest first | T01, T02, T03 |

- The validation report the GM asked for on 2026-12-31, to read beside a test validation, is T09, built and closed (`tasks/closed/F534.T09.md`):
  `make validation-report RUN=<name>` tells one batch or one practice run, each step with its time.
- T01, T02 and T03 can be built side by side. Each is one builder's work.
- T02 meets the code of 533's promotion (`lane_tier/src/snapshot/review.rs`, `promotion_fix/review.rs`). Only the review goes from it.
- T02 and T03 each change the text of the process rules they touch, in the same task: `GUARD_MESSAGE_TERSE.review_owed`,
  `RED_BATCH_SEARCH.red_promotion_given_whole`, `PLAN_REVIEWED_BEFORE_TICK.builder_tier`, `BUILDER_PRE_REVIEW` (its trial and next check-in end with the
  setting), and those their search finds.
- T02: the setting's built-in default is `develop-to-main`, so each reader is set to act as at `builder`, never as at the default.
- T03 keeps the list of places S3160 draws from in a file before it writes them off, or waits until S3160 has drawn. Where it keeps
  the file, T03 writes the file's path into step 1 of S3160, in place of the command. It takes the ask for `message-check`
  out of `docs/instructions/builder/fixup.md`, `docs/instructions/builder/common.md`, `rust/gate/crates/lane_base/src/attribute.rs`,
  `rust/gate/crates/lane_batch/src/run/fixup/step.rs`, `docs/process/reviews/part-1.md`, `rust/guard/guide/04-writing-a-guard.md`, and the fix lines
  printed by `rust/guard/src/suite_tools/messages.rs`, and any other its search finds. The close-out's own ask for `process-drift` stays.
- T04 starts from the times already kept (`agreed.md`, "What was done by hand"): the lint fixer took 51 minutes, one crate after another
  (observed 2026-12-30, method: the hand run). It asks why, and gives the fixer's time over the crates a batch changed, which settles whether it is cheap (FR-007).
  It reads `make static`'s last output (`karo-handoffs/static-2026-12-30.txt`) and does not take the list of leftovers again.

### The speed-ups, 2027-01-02

Each task's file holds its source, the code it may edit and the time it is tested against.

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T26 Every file past 1,000 lines is split, seven on 2027-01-02; released from its hold | FR-018 | the file-size check is green over the whole tree | - |
| T27 The lint fixer runs after lint, on red crates only, three or more at once | FR-018, FR-007 | the fixer adds about 1.5 min to a first batch (GUESS; was 129) | - |
| T28 Every edit, then one tool build, then the checks | FR-018, FR-001 to FR-004 | no suite or push gate waits on a build another step started | - |
| T29 The crates lint finds red are mended | FR-018 | lint is green over every crate, but for files that are T26's, T27's or the coverage tasks' | - |
| T33 The other red checks are cleared: spellings, tree scan, long message, oversized task files | FR-018 | those checks are green | - |
| S3547 The test that fails now and then | FR-018 | its cause is found and mended | - |
| T30 Coverage's build: why one changed crate costs 4 min, and the first batch 34 | FR-018 | about 5 min on a first batch (GUESS) | T26, T27 |
| T31 Only the suites that use what changed run again, and the slowest are sped up | FR-018, FR-003 | about 1 min on an ordinary batch (GUESS; was 10) | T28 |
| T32 A red is kept after one run on unchanged code, and the quick check's 105 s are found | FR-018, FR-003 | a second try with nothing changed takes under 30 s (GUESS) | T30, T28 |
| T34 The third practice run | FR-018, FR-011, FR-012 | its page, beside the expected times | T26, T27, T28, T29, T33, S3547 |
| T35 The morning run, at 7 AM ET on 2027-01-02, with whatever has landed | FR-018, FR-011, FR-012 | its page, readable by 8 AM ET | the hour alone |

- T27 and T28 run side by side: T28 edits nothing of the fixer, and T27 nothing of the tools' build, `preflight` or the suite runner.
- T29 edits none of the files T26 splits. A lint fault in one is named in its report.
- T05 stays held for the talk with the GM.

## STOP: lifted for the speed-ups, standing for the switch

The GM lifted the stop for the speed-ups on 2027-01-02, about 1:10 AM ET: "overnight, work on those four speed ups, and then probably just do other speed ups as
well". They look at the state of validation in the morning, "before I say whether or not it should be turned back on".

- **Validation stays off.** They allowed one case ahead of that: "if you actually are able to get it down to what your first principles estimates say it should be,
  then under that circumstance, I would be okay with it being turned back on".
- The session's reading of that case: one whole practice run, all three legs, in which every check ran to its end and was green (none refused, skipped or
  answered by a kept red; a check answered by its kept green on unchanged code, or a suite not run because it uses nothing that changed, counts as green), has met
  the times of `measurements/2027-01-02/expected-times.md` as they stand, not scaled for a slow machine: 13 min for a first batch, 4 min for an ordinary one, 30 s
  with nothing changed (GUESS, that page's sums). Reds that come only from where the run was made, such as the push gates' want of a green `make done`, are named
  one by one and do not count. T34's and T35's pages are read the same way.
- Only the coordinating session turns it on, and only in that case. No builder or helper runs `lane-release` or `lane-hold`, or moves `main`.
- What it turns on is FR-019's one real batch, watched, after what is left of the batch of 2026-12-22 is closed. The new way of handling a failure is not built by
  then, so if that batch fails the session holds validation again and tells the GM.
- Short of that, it is the GM's judgment what more is required.
- Until the GM's morning look, a further speed-up of validation, or a red check that keeps it from passing, may be filed and built as these are. Anything else (the
  new way of handling a failure, the removal of the old search) is talked over with them first (FR-013), and no task for it is filed before that.

## After the stop, named and not planned

| step | requirements | what it waits for |
|---|---|---|
| What the run found is mended, biggest first, and the run repeated until clean | FR-018, FR-001 to FR-004 where the run shows them unmet, and FR-007 if the fixer proves not cheap | nothing for the speed-ups above; the talk with the GM for the rest |
| The new way of handling a failure, from 533's parts, with the checklist for the Sonnet builder; a builder who mends missing coverage is given `docs/process/filling-coverage.md` (538 FR-017) | FR-014 to FR-017 | the talk; how 533 has done on real failures by then |
| One real batch, watched; what is left of the batch of 2026-12-22 is closed first | FR-019 | the two steps above and the GM's word, or the one case the STOP section allows |
| The old search and the old fix-up's leftovers removed, the documents updated, the tasks the spec calls moot closed | FR-020 | that batch on `main` |

## How the estimate was reached

All from the usage log, read 2026-12-30 (`make task-time-turns-and-tokens SINCE=24h`); the sums on it are GUESSES.

- 533, fourteen tasks, the nearest thing done: its builders used 82.6 M tokens. Builders' tokens weighed 0.143 of their count that day (66.6 of 466.5 M), so
  11.8 M by price. With the session and the subagents, 1.64 times that (109.3 of 66.6 M): about 19 M.
- A point of the week went with some 10.3 M in the middle of the days before (S2823), and with 5.3 to 13.1 M over nine days
  (`docs/process/GM_ESCALATIONS_FILTERED/history/07.md`). So 533 cost about 2 points.
- T01 to T04 are put at 9, 15, 8 and 10 M tokens, by 533's tasks of like size: 42 M, so about 10 M by price. That is 1 point, and up to 2 where a point goes
  with fewer tokens.
- After the stop: the failure handling at 1 to 2 points, as 533; the mends at 1 to 2, their number unknown; the real batch, the removal and the documents at 1.
  With the first part, 4 to 7. The GM was first told 4 to 8 (`agreed.md`), then the price above; the practice run gives a better figure.

On 2027-01-02, after the second practice run:

- Spent on 534: about 6 points (GUESS). Its 22 builds through T25 used about 256 M tokens; weighed at 0.143 and taken 1.64 times for the session and the
  subagents, that is about 60 M, at 10.3 M a point.
- The speed-ups: about 3 more, by the same sums (GUESS). So about 9 for the whole to here, over the 4 to 7 told, before the real batch and the removal.
