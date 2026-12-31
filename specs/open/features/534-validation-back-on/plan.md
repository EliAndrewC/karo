# Implementation Plan: validation is cleared of its reviews and its lint fault, run once for practice, and shown to the GM

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-30

**Price**: 4 to 7 points, told 2026-12-31T03:18:37Z
**Estimate**: 1 to 2 points of the week up to the stop, 4 to 7 for the whole (GUESS; how it was reached is at the end)

## Summary

Four tasks, then a stop. Three clear the ground: the lint fixer, the whole-batch review, the two other reviews. The fourth is the practice run. The GM is shown
what it found, and what comes after is planned from that talk. It is named below with what it waits for, and no more.

No map or generator is touched, so there is no single-artifact target and no performance bookend.

## Rules Check

- **Grounding bookends**: N/A, nothing asserted about the world changes.
- **The GM's setting**: N/A, no setting detail.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

### D1. An import is judged over every setup before any goes (T01; FR-005)

The fix passes stop taking out unused imports by themselves. The fixer gathers what each of the lint's passes says, for the library alone and for its tests, and
takes an import out only where every one that compiled the file names it. What is left is judged by the strict lint, as today. Turned down: putting an import
back after the build breaks, which is today's rollback; and never taking one out, which leaves work a script can do.

### D2. Which of clippy's other fixes are held back (T01; FR-006)

S3163 read the 391 changes of the fixer's patch of 2026-12-30 that were more than spacing, and that is the evidence for this list.

| fix | what it does | ruling |
|---|---|---|
| `cmp_owned`, `double_ended_iterator_last` | change what code does, each seen in a red test | held back already |
| `a > b \|\| a < b` to `a != b` (clippy's `double_comparisons`, the name a GUESS) | differs where a figure is NaN | held back |
| `must_use_candidate` | same behavior, but 76 added marks made 100 new findings (observed 2026-12-30, method: S3163's task text) | held back |
| `let_and_return` | can move when a value is dropped, a lock's among them (GUESS) | T01 tries it on a small case, and holds it back if so |
| `unnecessary_lazy_evaluations` | works a value out even where it is not used (GUESS) | the same |
| `redundant_closure`, `redundant_closure_for_method_calls` | can work out once what was worked out at each call (GUESS) | the same |
| borrows, other imports, `match` to `if`, raw strings, inlined format arguments | same behavior, as S3163 read them | applied |

A fix nobody has read is still applied, and a test it turns red adds it to the list, as today. S3163 and S3167 are done, and nothing of theirs is done again.

### D3. The practice run goes around the runner (T04; FR-011)

Validation stays off by the hold of 2026-12-22 (`make lane-hold`; the setting `validation` itself reads `on`), and the runner forms no batch while it is held. So the run calls the same steps by their commands, in a tree of its own at one
`develop` commit, and calls nothing that pushes. It says nothing of the runner's own code, and its record says so, for the GM to be told (FR-013). It has three legs:

1. As it stands: the cheap fixes, then every check, each step timed.
2. Again with nothing changed: whatever is not answered from kept results is a rebuild, a cache miss or a repeat to explain.
3. Again after a small edit to one crate: whatever runs beyond the parts that edit reaches is a check run whole where a part would do.

What it finds is recorded and not mended. A red ends no leg. Its fixes stay in that tree, and the talk decides on them.

## Tasks

**Mended.** caching-checklist: already covered, by question 3 of docs/process/question-lists/speed-ups.md, which asks of any slow step whether a
proper cache would make it fast (the GM's ask of 2026-12-30, landed the same day); every speed-up task is given it.

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 The lint fixer takes out no import a build setup needs, and holds back the fixes that change code | FR-005, FR-006, FR-007; S1108 | the files S1108 names keep their imports, a second run changes nothing, and the checks begin once | - |
| T02 The whole-batch review is taken out with its code and its setting | FR-008 | `make tier-review`, the `tier-cycle` agent and `review-tier` are gone, and a promotion still goes through | - |
| T03 Validation neither runs nor waits for `process-drift` or `message-check` | FR-009, FR-010 | `make hooks-test` is green over unreviewed wordings and red over one too long | - |
| T04 The practice run, timed, and its findings written up for the GM | FR-011, FR-012 | a results page: each step's time, what was wasted and why, biggest first | T01, T02, T03 |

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

## STOP: the GM is shown what the run found

The session shows it to the GM and talks over the rest with them (FR-013). No task below is filed before that, and validation stays off.

## After the stop, named and not planned

| step | requirements | what it waits for |
|---|---|---|
| What the run found is mended, biggest first, and the run repeated until clean | FR-018, FR-001 to FR-004 where the run shows them unmet, and FR-007 if the fixer proves not cheap | the talk with the GM |
| The new way of handling a failure, from 533's parts, with the checklist for the Sonnet builder | FR-014 to FR-017 | the talk; how 533 has done on real failures by then |
| One real batch, watched; what is left of the batch of 2026-12-22 is closed first | FR-019 | the two steps above, and the GM's word |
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
  With the first part, 4 to 7. The GM was told 4 to 8, and the practice run gives a better figure.
