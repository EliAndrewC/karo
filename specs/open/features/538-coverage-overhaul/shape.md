# 538-coverage-overhaul: Overhaul

**Phase**: rollout
**Trial**: T10
**The GM's go**: 2027-01-01, "do one trial at a time in sequence, where between trials, you fix up anything that seems to be wrong, and then after there's nothing left, you can proceed at that point with rolling out the whole remainder of the coverage tasks"
**Ready to roll out**: 2027-01-02, after trial 6: no big general fault is left that would also slow a validation's fix-up: the mends of trial 5 held, one builder did the piece, and the time over the estimate is mostly rebuilding the crates built on three low ones it edited, which any edit there costs; evidence: docs/process/COVERAGE_FLOOR_FULL/measurements/2027-01-01/538-trial-6/results.md

No piece goes to a builder but the one task that the `**Trial**:` line names. The GM's go, once they give it, is written on its line as
`<YYYY-MM-DD>, "<their words>"`. `make feature-shape F=538 GATE=1` ends each phase, and reads the table below where it ends the trials.

The go has a condition (`request.md`, 2027-01-01, 10:29 AM ET). No number of coverage runs and no multiple of the expected time ends the trials: what does is the session's written
judgment, after the last trial's steps are read beside what each should take, that no big general fault is left that would also slow a validation's fix-up. It goes on the line above as
`<YYYY-MM-DD>, after trial <n>: <the judgment>; evidence: <the trial's breakdown>`, and stays empty until then. The gate reads it once its task has landed.

In `plan.md` its own three tasks are named T01, T02 and T03: they were filed as T14, T15 and T16, and T01 to T13 are the pieces.

The gate seen on a real piece (SC-001), 2026-12-31 7:24 PM ET: `make builder-brief F=538 T=T13 KIND=fix`, its dated wait taken out before, answered "refused - T13 waits
on the trials of its overhaul: 538 is still in reference change, and only the piece on the `**Trial**:` line of its shape.md goes out before the rollout (538 T14), and
no escape passes it".

## The trials, the latest last

| trial | piece | lines | crates | model and effort | tokens | expected minutes | minutes | faults that count | causes |
|---|---|---|---|---|---|---|---|---|---|
| 1 | S3324 | 271 | 17 | Sonnet, the start and the hand-in on Opus | 27.6 M | 1.4 | 101 | 4 | S3400, S3408, S3409, S3410 |
| 2 | T01 | 216 | 6 | Sonnet | 12.9 M | 1.6 | 78 | 5 | F538.T22, S1066, F538.T23, F538.T24, S3486 |
| 3 | T02 | 211 | 4 | Sonnet, Opus at the finish | 15.9 M | 1.7 | 27 | 3 | F538.T26, F538.T27, F538.T28, F538.T29 |
| 4 | T08 | 210 | 5 | Sonnet, Opus at the finish | 16.3 M | 1.9 (2.6 at 0.6 GHz) | 67 | 4 | F538.T33, F538.T34, F538.T35, F538.T36 |
| 5 | T09 | 227 | 5 | Sonnet and Opus, two builders | not counted | 1.9 (2.6 at 0.6 GHz) | 71 | 2 | F538.T41, F538.T42 |
| 6 | T10 | 204 | 5 | the session's, one builder | 15.3 M | 1.8 (2.6 at 0.65 GHz) | 27 | 0 | none (T43 is a line of the piece) |

S3324's figures: `specs/open/standalone-tasks/measurements/2026-12-31/S3324-uncovered/results.md`, its tokens from the plan's price. Its expected minutes are those of a
piece of 206 lines in 3 crates, below, since none were worked out for its own 271 lines in 17.

T01's figures: split on 2026-12-31 from the builder's transcript and the gate's phase records; its tokens are all that the transcript counts, cache reads too. Its 58.8 minutes in 13
runs: 34.0 compiling (waits for further compiler places inside it), 0.6 waiting for a lock or a first place, 9.6 running tests, 14.6 of no known kind (F538.T23). Runs that could be
spared: 14.2 minutes (two ordinary test runs, 11.0, whose tests the coverage run after them ran again; 1.6 for a coverage run over a `tests/` file, which it does not count; 1.6 for
checks run again after the hand-in refused). The processor's median speed was 0.55 GHz, at a power cap of 17.5 W in 321 of 323 samples (S3486).

Trial 2 (9:56 to 11:14 PM ET) ran wholly without an ice pack under the laptop: they ran out at about 8 PM and a new one went in at about 11:30 PM (session Host, 2027-01-01). With one the
laptop holds 25 W under load, without one it falls to 17 W. A trial may run at any power cap; its speed and cap are written beside its times.

T08's figures: 16:53:58Z to 18:00:53Z on 2027-01-01, two builders (32 and 35 minutes); the first ended at its context cap (318 thousand). About 0.86 GHz at 20 W, beside 534 T25's
practice run and seven builders. From the gate's phase records and the two transcripts: compiling took 708 processor seconds under coverage, 622 in `rust-test` and 57 in
`builder-checks`, and the guard's build 337 s of clock, where the estimate had 45 s of all computing. At 1.28 GHz the 1,390 processor seconds would be about 930, so the
machine is at most a third of that and the crates built over are the rest. Waits for a compiler place or a lock: 4.7 minutes. Coverage runs: 9 (the gate's `cover-build` lines by run, 16:56Z to 17:44Z), where one was expected; 3 of them stopped at a compile error. By step, beside the table below: coverage builds
13 minutes of clock (10 s expected), `rust-test` builds about 16 (none expected), the guard's build 5.6 (none). The 13 `rust-test` calls were 6 builds, a cut call asked again.
Causes: `rust-test` and coverage build separate units (T33); the lowest crate was not run first, and an edit of `project` (85 crates on it) at 17:17 made nearly every unit be
built again (T34); the guard's suites built 12 crates from nothing (T35); the first coverage run of `measure` built 27 crates though the kept folder had built 113 the day
before (T36). The estimate took no crate beyond the piece's own five to be built: `measure` is built on `records` and needs 30 others under coverage. Not mended: the 3
compile errors cost 134 s of builds, less than a check of its own would. The size of a piece stays: the first builder's context was mostly code read for five crates, the second
was at work a minute and a half after the first ended, and smaller pieces would each pay the checks, the guard's build and the hand-in again.

T09, written before it starts (trial 5, 2027-01-01, 20:00Z): about 1.9 minutes for 227 lines in 5 crates. Start 5 s, reading 8, writing 58 (8,000 tokens), one coverage build 10 (GUESS), its
tests 26 (`land_hand_in` 25.5 in a run of many, the others beside it; `still-owed/times.tsv`), checks 6, hand-in 3. The three checks: of its crates `land_hand_in` has the most built on it,
10 (`lane_tier` 7, `lane_runner` 4, `split` and `process_review` 2; counted from the `Cargo.toml` files), and the run must build none but what those edits reach; one run; 0.6 GHz when
written, so the 42 s of computing double: about 2.6 minutes. Not in it: waits for a place. Chosen for having little built on it, where piece 8 had the most.

F538.T38 was weighed before this trial and does not hold it: it leaves new tests of a coverage piece untimed, and makes no builder wait, repeat or go wrong. It stays open.

T09's figures: about 20:01Z to 21:19Z on 2027-01-01, two builders in b2 (the first ended at its context cap); about 0.82 GHz at 19.8 W, other builders beside it. Its own path was 69.6 minutes (`make task-time F=538`): compiling 30.6, the model's turns 11.9, tests 10.2, waiting for a compiler place 8.0, the checks' own steps 4.9. 12 coverage runs and 17 coverage builds, where one was expected. The two big general causes: the first coverage build of a crate compiled dependencies that b2 held no unit of (`land_hand_in` 562 s for 24 crates, `lane_runner` 294 s; T41); `make builder-checks` then built the ordinary profile (173 and 193 s) and ran tests again, 10.7 minutes in 6 calls, 2 runs red for rule citations and missing `// SLOW:` reasons (T42). T33's mend held: a named test run after coverage built one unit. Not mended: the first builder's context cap, which T08 met too.

T10, written before it starts (trial 6, 2027-01-01, 22:40Z): about 1.8 minutes for 204 lines in 5 crates. Start 5 s, reading 8, writing 52 (7,200 tokens), one coverage build 10 (GUESS), its tests
27 (`lane_snapshot` alone, the others beside it; `still-owed/times.tsv`), checks 6, hand-in 3. At 0.65 GHz, as when written, the 43 s of computing double: about 2.6 minutes. The three
checks: crates built on those edited, from the `Cargo.toml` files: `lane_facts` 69, `lane` 63, `rustc_base` 23, `lane_base` 10, `lane_snapshot` 7, so the 10 s holds only where the lowest
goes first; one run. Not in it: waits for a place. Chosen for having much built on it, as a validation's fix-up may.

**What the estimate missed.** It took a piece of 3 crates and 5 to 8 s for the coverage build. Crate `os` was edited, 33 crates depend on it, and they were built anew in four runs of
the 13 (C1, T3 27 crates, C2, B2). Before the next trial's estimate, three checks of this kind: how many crates depend on the one edited, how many runs, and the processor's speed.

T02's figures: 14:27:25Z to 14:54:39Z on 2027-01-01, two builders (22.5 and 4.6 minutes); the first ended at its context cap. 19 coverage runs, 11.5 minutes in them, where one was expected, and
98 thousand tokens written where 7,400 were. The three faults, all to be put on the page by F538.T26: `make builder-checks` refused 22 tests that named no rule (two red runs);
the old list's line numbers were far out of date, so a first coverage run was needed; a closure never called left its line listed, and the first builder looked for it elsewhere.
How much of the extra runs and tokens each of these took was not split.

**After each trial** its breakdown by step (`make ttt` or the like) is read beside what each step should take, and its big general faults are mended before the next one starts, one trial at a time.
More than 3 coverage runs is a flag to look at, not a bar. Trial 4 starts once the tasks that bring the count down are in force, on one piece; the others of T03 to T13 stay held.

## What a piece should take

Worked out on 2026-12-31, before the next trial, by `step-estimate`: `measurements/2026-12-31/expected-times/reply.md`, where each sum stands whole. A piece of 206 lines, 3 crates.

| step | seconds | the sum |
|---|---|---|
| start | 5 | the folder brought up to date 1, the model's process 2, its first response 2 |
| reading | 8 | two rounds of calls 4, the text taken in 4 |
| writing | 52 | 7,200 tokens at 7.25 s per 1,000 |
| coverage build | 5 to 8 | 3 crates side by side |
| coverage tests | 1.1 | 450 tests 0.3, their counts merged 0.3, the lines listed 0.5 |
| checks | 6 | the lint beside the ordinary tests' build 5, the rest under 1 |
| hand-in | 3 | the message and the calls 2, the commit and the queue 0.5 |
| the piece | 80 to 83, 1.4 minutes | the sum, none of them side by side |

T01, written before it starts: about 1.6 minutes. Its crate `rust/guard/builders` takes 14.7 s alone under coverage (`still-owed/times.tsv`), where the table has 1.1 s for all tests.

T02, written before it starts: about 1.7 minutes for 211 lines in 4 crates. Start 5 s, reading 8, writing 53 (7,400 tokens), one coverage build 8, its tests 20.5 (`command_rules`
alone, `task_brief` 4.6 beside it; `still-owed/times.tsv`), checks 6, hand-in 3. The three checks: `command_rules` has 1 crate built on it, `task_brief` 20, `round_marks` 24,
`process_claims` 35, and the piece runs only its own four; one coverage run, a second where a line is left; 1.3 GHz at a cap of 25 W, 8 builders beside it. Not in it: waits for a place.

T08, written before it starts: about 1.9 minutes for 210 lines in 5 crates. Start 5 s, reading 8, writing 53, one coverage build 10 (GUESS: `records` first, the others on it), its tests 26
(`held_git`, 25.9 in a run of many, the others beside it; `still-owed/times.tsv`), checks 6, hand-in 3. The three checks: `records` has 79 of 89 crates built on it, the most of any piece, and
the run must build none but the piece's own five; one run; 1.28 GHz at 11:32 AM ET. At 0.6 GHz the 45 s of computing double: 2.6 minutes. Not in it: waits for a place.

### 538 Questions: Overhaul, design (docs/process/question-lists/overhaul.md)

How to answer: docs/process/question-lists/answering.md. Asked: 1, 2.

1. **Should it be done to all of them, and what will it cost?**
   - **Answer**: All 13 pieces (F538.T01 to T13): 2,686 lines in 56 crates, after which validation finds no line of the list untested. The cost is 4 to 6 points, a
     guess told to the GM on 2026-12-31 (23:34Z) and worked out again after each trial: about 2.5 up to the trials' end. The count is 20 tasks and about 3 mends between trials; the longest chain
     is S3400, T15, the trials with their mends, the judgment that ends the trials, the pieces one after another in the one kept folder, T16; no restart is planned (`plan.md`, "The design gate").
2. **What counts as a fault, and when do the trials stop?**
   - **Answer**: Procedure: a step, tool or instruction made the builder wait, repeat or go wrong. General: every piece would meet it. The piece's own: a line that is dead, wrong or hard to reach.
     The first two count, and time lost counts as a wrong result does. The trials may stop when the session judges in writing that the last one leaves no big general fault that would also slow a validation's fix-up, and every cause is closed; the GM has
     given the go on that condition (`request.md`, 2027-01-01).

### 538 Questions: Overhaul, reference change (docs/process/question-lists/overhaul.md)

How to answer: docs/process/question-lists/answering.md. Asked: 3, 4.

3. **Has the GM seen one finished example and said yes to it?**
   - **Answer**: Not asked here: a coverage run says whether a piece is right, so its form needs no yes (`plan.md`, on question 4; spec.md). The example is S3324,
     271 lines in 17 crates, and T15's run over every crate on 2026-12-31 is the check that ran after it.
4. **Have the tools been run over every remaining piece at once?**
   - **Answer**: Yes, on 2026-12-31 by T15: coverage over every crate, `measurements/2026-12-31/still-owed/results.md`. 2,924 lines are owed in 61 crates, each in a
     piece; five red tests or builds stood in its way, four of them mended there and one filed; three crates of pieces are slow, each with a task.

### 538 Questions: Overhaul, trials (docs/process/question-lists/overhaul.md)

How to answer: docs/process/question-lists/answering.md. Asked: 5, 6, 7, 8, 9.

5. **Did the trials run the way the rollout will?**
   - **Answer**: Trials 2 to 6 were whole pieces of the rollout (T01, T02, T08, T09, T10: 204 to 227 lines, 4 to 6 crates), each by a builder in a pool tree under `docs/process/filling-coverage.md`, T10 with much built on its crates; trial 1 was S3324. The rollout runs the remaining pieces the same way.
6. **Was each fault fixed at its cause, and was the fix working before the next trial?**
   - **Answer**: Yes: each cause in question 7's table is a closed task, and trial 5's mends (T41, T42) were in trial 6's tree and held (30 of 41 units from the shared cache; the first check compiled nothing); see `docs/process/COVERAGE_FLOOR_FULL/measurements/2027-01-01/538-trial-6/results.md`.
7. **Are the trials getting cheaper and their faults milder?**
   - **Answer**: Yes: 101, 78, 27, 67, 71 and 27 minutes, and faults 4, 5, 3, 4, 2 and 0; trial 6 (F538.T10) is still ten times its estimate, which left out the crates built on those edited (`docs/process/COVERAGE_FLOOR_FULL/measurements/2027-01-01/538-trial-6/results.md`).
8. **Has the stopping rule been met, and has the GM said go?**
   - **Answer**: Yes: the judgment is on the `**Ready to roll out**` line, and the GM's go of 2027-01-01 on the `**The GM's go**` line, given on that condition.
9. **What will stop the rollout, and how much would then be redone?**
   - **Answer**: A fault every piece meets, found in a rollout piece: its mend is filed and the pieces not yet begun are held; finished pieces stand, since a coverage run says whether each is right, so at most the pieces in flight are redone (F538.T03 to F538.T13).

### 538 Questions: Overhaul, rollout (docs/process/question-lists/overhaul.md)

How to answer: docs/process/question-lists/answering.md. Asked: 10.

10. **Is the old form gone everywhere?**
   - **Answer**: Yes: the closing run over the 61 listed crates found three of the 2,924 lines untested, mended in F538.T16, and after that none; 89 lines newer than the list are
     F538.T53's. The rollout's eight pieces took 25 minutes at the mean beside S3324's 101, none its expected time (`measurements/2027-01-01/closing-run/results.md`).
