# Implementation Plan: what made the first piece slow is mended, trials prove it, and a program holds the rest until the GM's go

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-31

**Price**: 4 to 6 points of the week, told 2026-12-31T23:34Z, an estimate (GUESS; the sum is at the end), about 2.5 of them up to the stop

## Summary

**What the goal can do without**: a mark or command for trials (a line in `shape.md` names the one that runs), an edit of `make task-move`, and a task for each trial, since a trial is one of the
pieces. **What a script does in one task**: one coverage run over all the crates still owed, before the next trial (T02). **An overhaul**: the method is reviewed here once, tried on real pieces one
at a time, and shown to the GM at the stop because they asked for that.

Up to seventeen tasks move in (one already with a builder stays where it is) and three are new. No map or generator is touched, so there is no single-artifact target and no performance bookend.

## Rules Check

- **Grounding bookends**: N/A, nothing asserted about the world changes.
- **The GM's setting**: N/A, no setting detail.
- **Placed right, never repaired**: N/A, nothing is placed on a map.

## Decisions

### D1 One reading of the feature's phase holds the pieces and ends the trials (T01; FR-001, FR-010, FR-011, FR-013)

`shape.md` is already the record of a feature's phase, and a task's `shape` field already names the phase it belongs to. Both are used; no new file, command or setting is made.

- **The hold.** A task whose field says `Overhaul, rollout` waits while its feature is in an earlier phase, unless `shape.md`'s line `**Trial**: <task>` names it. The line holds one task, so trials go one at a time.
  It is read where a `(waits: ...)` clause is: the ranking passes the task over, and `make builder-brief` refuses it before a tree is taken, whatever `SCHED_OK` says.
  This widens `BUILDER_SCHEDULING_POLICY.wait_never_passed`.
- **The gate.** `make feature-shape GATE=1` refuses to end the trials while the last line of the trials' table took more than twice its expected minutes (GUESS), has no expected minutes, or names a cause whose
  task is still open. It says which. This is for every overhaul.
- **The go.** Where `shape.md` has the line `**The GM's go**:`, the gate also refuses while it holds no quoted words and date. 538 has the line from the start. Other overhauls have it only where the GM asks, so
  `QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout` keeps its rule on when their yes is asked, and gains the gate's.
- **The bound**: a program cannot tell the GM's words from invented ones. It makes the session write them down, dated, where the GM and a reviewer can read them.
- **Turned down**: `make pool-hold ON=` with a new condition. `CLEAR=1` lifts such a hold, and so does a tree taken for the task, which is how pieces can go out by mistake.
- **Other readers of the phase**: `make task-add` (writes the field) and the closing check stay as they are.

### D2 The holds through the move (S3381 to S3393, T01; FR-001, FR-012)

**Figures.** measured 2026-12-31 (the task files counted, and `make pool-hold`)

The coordinating session moves the tasks. `make task-move` already carries a task's holds to its new id, under one lock, and refuses where the hold file does not read. So:

1. Before: `make pool-hold` lists all 13, each `on session` (seen so on 2026-12-31).
2. Each piece is moved with `make task-move T=<id> TO=538`.
3. After: `make pool-hold` lists 13 names under 538. One that is missing is held again by `ON=session` in the same turn, before anything else is moved.

`make task-move` writes no `shape` field, so T01 writes `shape: Overhaul, rollout` and that phase's question into the 13 files. The session lifts the `ON=session` holds of pieces only when T01 is in force, or for the one
piece that is the trial. The date in the descriptions is left: it ends on 2027-01-01 and holds nothing after.

### D3 How the expected times are worked out (FR-004, FR-005)

`step-estimate`'s page says that a program starts it and that it is never dispatched by hand. **One exception**: for this feature the coordinating session dispatches it, once, before the next trial.

- **Why not by the program** (`rust/gate/crates/process_review/src/run/estimates.rs`, looked at for this). It builds the right prompt, but only inside a run of the daily review, which is switched off
  (`.settings/process-review.json`), and only for steps found in our logs. "Reading" and "writing the tests" are no logged steps. It would need a second way in, for sentences given to it, a second place to write to and
  something to start the agent: new code, landed before the trial, for one use.
- **The bound**: the prompt has the program's own form and holds only what the program would give, with nothing the session adds:
  - the text of `docs/process/question-lists/expected-times.md`;
  - the project's counts: files, packages, commits;
  - the seven sentences below, as they stand.

It names no feature, no task and none of the GM's figures. Its rows go into `shape.md`, dated, each with its sum, and the piece's total under them; not into `.settings/step-estimates.json`, which the daily review reads
for logged steps. A step's minutes are the sum in the agent's reason, never the range of its size: "minutes" runs up to `600 s` (a GUESS of `expected-times.md`). An `UNCLEAR` is answered by saying more of what the step accomplishes, never a time.

**Figures.** measured 2026-12-31 (the piece's lines and crates from S3381's Details, the workspace's crates from S3324's `results.md`, but for the GUESSES named under the table)

The piece: 206 lines that no test runs, in 3 crates of a Rust workspace of about 88 crates.

| step | what it accomplishes |
|---|---|
| start | A language model that works as the builder has its task's text and the page on how such work is done, and a working folder with the newest code. |
| reading | The builder has seen the functions that hold the 206 lines, in some 15 files, and the tests that stand beside them. |
| writing | Unit tests on plain values stand for all 206 lines, some 40 tests of about 10 lines, and each says what the answer should be. |
| coverage build | The 3 changed crates and their tests are compiled with line counting, in a folder where everything else is compiled already. |
| coverage tests | The tests of the 3 crates have run, some 150 a crate, and the lines that none of them ran are listed. |
| checks | The change is known to be formatted, free of lint findings and compiling, and its crates' ordinary tests are green. |
| hand-in | The change is one commit, handed to the queue that lands it, and its task is ticked. |

The counts of files, tests and lines a test are GUESSES. The GM's five and ten minutes are set beside the sum once it is there.

### D4 A trial, and what is written after it (FR-006 to FR-009, FR-014)

**Figures.** measured 2026-12-31 (S3324's `results.md` and S3381's Details)

- **How it runs**: by the lane's own runner, in the folder S3408 keeps, on the model and effort that the runner gives a task that tests untested lines (Sonnet, at `sonnet-builder-effort`). The rollout runs the same way,
  one piece after another, since the folder is one.
- **Which piece**: next, one of about 206 lines with ordinary logic. S3324's lines were mostly shared test fixtures, which are cheaper. A later trial takes the kind not yet tried.
- **What is written**: the session adds the line to the table in `shape.md`, reads the steps from `make ttt`, and writes what the checklists missed or `nothing missed`. A checklist's own text is mended in the same turn.
- **Table**: trial, piece, lines, crates, model and effort, tokens, expected minutes, minutes, faults that count, causes (task ids). T01's gate reads the last line's minutes, expected minutes and causes. S3324 is its first line, with S3400, S3408, S3409 and S3410 as causes.
- **Faults**, for the design gate's question 2. *Procedure*: a step, tool or instruction made the builder wait, repeat or go wrong. *General*: every piece would meet it. *The piece's own*: a line that is dead, wrong or
  hard to reach. The first two count, and time lost to them counts as a wrong result does.
- **When the session may think the rollout ready**: the last trial shows no fault of the first two kinds, and D1's gate would refuse nothing but the missing go.

### D5 The page is where a builder of a red validation already looks (T02; FR-015 to FR-017)

`docs/process/filling-coverage.md` takes over the general part of the pieces' "How to run it", and the paragraph `COVERAGE GAPS` of `docs/instructions/builder/fixup.md`, which then points to it. The pieces name the page in
place of their own copy, so that a trial's mend is made once. F534's plan names it in the row on handling a failure. No common instruction for builders mentions it.

## The design gate, question 1

**Figures.** measured 2026-12-31 (S3324's `results.md`, `left.txt`)

- **Pieces and gain**: 13, 2,686 lines in 56 crates. Validation then finds no line of the list untested.
- **Cost**: the price at the end. It is worked out again after each trial.
- **The count**: 20 tasks and what the trials file. The reach of one piece is known, so the count is not doubled; the mends between trials are the unknown (GUESS: 3).
- **The longest chain**: S3409 or S3408, then T02, the trials with their mends, the stop, the pieces left, T03.
- **Restarts planned**: none.

## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| S3400 `lane_flow`'s tests are fast under coverage | FR-002 | its tests are no longer the bulk of a coverage run | - |
| S3408 One folder is kept ready for coverage builds | FR-002 | the second coverage task there compiles only what changed | - |
| S3409 One compile error no longer builds every crate by itself | FR-002 | the failing crate is named at once, the rest built together | - |
| S3410 The time report counts coverage builds and shows clock time | FR-002, FR-007 | S3324's totals agree with its log | - |
| T01 The phase holds the pieces, and the gate refuses after a bad trial | FR-001, FR-011 to FR-013 | a piece is refused by `make builder-brief`, also after 2027-01-01T15:00Z; the gate refuses S3324's line; `overhaul.md` questions 6 to 8 and the two rules say so | the 13 moved |
| T02 The page on filling coverage, and one coverage run over all the crates still owed | FR-015 to FR-017 | the page stands and is named by the pieces, `fixup.md` and F534; the list of lines is fresh, and any other crate as slow as `lane_flow` was is named | S3400, S3408, S3409 |
| Trials: one piece at a time | FR-004 to FR-009, FR-014 | a line in the table for each, and its steps beside the expected times | S3400, S3408 to S3410, T02, D3's times |
| **STOP** | FR-010 | the GM has seen the latest trial and said go | a trial that D4 calls ready; T01 in force |
| The pieces left of S3381 to S3393 | FR-001 | each crate's lines are tested | the go |
| T03 The last coverage run, and the minutes of every piece | SC-008 | none of the listed lines is untested; each piece's minutes beside 101 and the expected time | the pieces |

- **Side by side**: S3400, S3408, S3409, S3410 and T01. S3408 and T01 may both touch how tasks are handed out; where they do, T01 goes second.
- **Also side by side**: D3's estimate, which needs no code.
- T01 does not hold up the trials, since the `ON=session` holds stand until it is in force. It holds up the stop.
- T02's run answers question 4 of `overhaul.md`. S3324 answers question 3: a coverage run says that a piece is right.
- Each crate that T02's run names as slow gets a task, landed before any trial or rollout piece that holds that crate is handed out; the piece waits on it.
- T01 and T02 are for Opus; T03 is a plain measurement.

**Mended.** T02 slow crates: a line under the table gives each crate so named a task, landed before any piece that holds it. No decision changed.

## The price

All GUESSES but the figures marked read. Read on 2026-12-31: S3324 used 27.6 M tokens and S3322, a mend of slow tests, 15.5 M (`make task-time-turns-and-tokens SINCE=36h`). The rates are those of feature 535's plan: a
token weighs 0.145 by price on Opus and 0.072 on Sonnet, the session and the reviews bring the builders' sum to 1.44 times, and a point goes with 10.1 M, from 6.3 to 12.8.

| what | model | tokens, millions | by price, millions |
|---|---|---|---|
| S3400, S3408, S3409, S3410 | Opus | 4 of 12 = 48 | 7.0 |
| T01, T02 | Opus | 16 and 5 = 21 | 3.0 |
| 3 trials | Sonnet | 3 of 15 = 45 | 3.2 |
| 3 mends between trials | Opus | 3 of 10 = 30 | 4.4 |
| up to the stop | | 144 | 17.6 |
| the 10 pieces left | Sonnet | 10 of 15 = 150 | 10.8 |
| T03 | Sonnet | 3 | 0.2 |
| all | | 297 | 28.6 |

- **Up to the stop**: 17.6 x 1.44 = 25.3 M, about 2.5 points.
- **All**: 28.6 x 1.44 = 41.2 M, about 4 points, 3.2 to 6.5 over that range. Given as 4 to 6.
- A piece is put at 15 M (GUESS): S3324's 27.6 M for 271 lines, about 21 M for 206, less what the repeated builds and runs cost it. The next trial replaces this figure.
