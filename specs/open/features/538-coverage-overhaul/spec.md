# Feature 538: the lines no test reaches are tested, by a way of working proven fast in trials first

**Created**: 2026-12-31

**Status**: Draft

**Affects**: tooling

**Shape**: Overhaul

**Approved**: the GM, 2026-12-31, "why don't you file this as an overflow feature and then begin working at, do whatever fixes you need to do before the next trial"

**Input**: `request.md`, the two sections headed "The GM, 2026-12-31", and "The GM, 2027-01-01, 10:29 AM ET (verbatim): the go, and what ends the trials", which governs where they differ,
and "The GM, 2027-01-01, about 10:30 AM ET (verbatim): one or two coverage runs, not twelve"

## Why

The first tenth of the untested lines, S3324, took 101 minutes for 271 lines, about 83 of them waiting on commands. The GM, 2026-12-31: "this seems like it should have been
a 10-minute task at most, and it was a 100-minute task". The session still let the other 13 pieces go. So the way of working is mended and proven first, and with it the
procedure that let them go.

Figures here are from `specs/open/standalone-tasks/measurements/2026-12-31/S3324-uncovered/results.md` and the Details of S3381, S3400, S3408 and S3409.

## Scope

- **In**: the 13 pieces, S3381 to S3393 (2,686 lines in 56 crates, as counted on 2026-12-31); what made S3324 slow; the trials; the overhaul's checklists where they fall short; a page on
  filling missing coverage.
- **Out**: turning validation on, which is F534's. Nothing here starts it.
- **Out**: any new step for builders who are not filling missing coverage.

## Point 1: the pieces wait in this feature

The GM: "we should kind of have these tasks be moved into a new overhaul feature", and "I don't want to start the 13 coverage builders yet, not until we figure out how to make
them faster."

- **FR-001**: The 13 pieces are tasks of this feature. None is handed to a builder before the trials have ended (FR-011), except one at a time as a trial.

## Point 2: the known causes are mended before the next trial

The GM: "do whatever fixes you need to do before the next trial that you think should get us down to a reasonable [...] amount of time for this use case", and on 6 PM's
question: "would it help to maintain a build environment for validation specifically and then use only that for this work?"

- **FR-002**: These four are landed, and in force where the trial will run, before the next trial starts:
  - S3400: the tests of one crate, `lane_flow`, take 74 to 254 s under coverage.
  - S3408: one working folder is kept ready for coverage builds. S3324's first one compiled 113 crates in 339 s (1,899 s of processor).
  - S3409: one compile error makes the coverage step build every crate by itself.
  - S3410: the time report leaves coverage builds out and shows added-up time as if it were clock time, so a trial could not be judged by it.
- **FR-003**: One of the four that a builder already has is finished where it is. The others become tasks of this feature.

## Point 3: what a piece should take, from first principles

The GM: "I feel like that's the kind of thing where we should be able to get it down to under a five-minute task. So I mean, I don't know if that's feasible or not because I
understand that coverage builds take longer, but from first principles, this is obviously bad."

- **FR-004**: Before the next trial, each step of a piece of about 200 lines has an expected time: start, reading, writing the tests, the coverage build, its tests, the checks, the
  hand-in. They are worked out by `docs/process/question-lists/expected-times.md`, by the agent `step-estimate`, which is shown neither the code, nor any present time,
  nor the GM's two figures.
- **FR-005**: The expected time of a piece is the sum of its steps, those that can go side by side counted once. The GM's five and ten minutes are set beside it as the figures to test. Where the sum is
  higher, the step that makes it so is named.

## Point 4: trials, one at a time

The GM: "And then do another trial, and then analyze how the trial went, see whether or not you think we are okay to proceed, or if more fixes are needed, and then you should make
those fixes and then do another trial afterwards, et cetera."

- **FR-006**: A trial is one of the 13 pieces, run as the rollout will run: the same model and effort, the same folder, the same steps. S3324 counts as the first trial.
- **FR-007**: After each trial, one table in the feature gets a line: the piece, its lines and crates, model and effort, minutes, tokens, the expected minutes, the faults that count, and the task
  that mends each cause. Beside it each step's time stands against its expected time, and what a step took beyond that has its cause named or is written `not accounted for`. A trial may run at any power cap; the processor's speed and the cap stand beside its times.
- **FR-008**: The next trial starts only when each cause the last one showed is mended and the mend is in force where the trial will run. The session decides by itself whether more fixes and another trial are owed.

## Point 5: what counts as a fault

The three kinds are those of question 2 of `docs/process/question-lists/overhaul.md`.

- **FR-009**: Before the next trial, the feature says in two or three sentences what each kind is here:
  - a fault in the procedure: a step, a tool or an instruction that made the builder wait, repeat or go wrong;
  - a general fault, which every piece would meet;
  - a fault in the piece itself, such as a line that is dead or wrong.

  The first two count against the trial, and time lost to them counts as a wrong result does. The third does not.

## Point 6: what ends the trials

The GM first asked to be shown the latest trial before the rollout (2026-12-31). On 2027-01-01 they gave the go, on a condition: "you do have my approval for this, do one trial at a time in
sequence, where between trials, you fix up anything that seems to be wrong, and then after there's nothing left, you can proceed at that point with rolling out the whole remainder of the
coverage tasks."

- **FR-010**: The trials end on the session's written judgment, on the `**Ready to roll out**:` line of `shape.md`. It says that the last trial's steps were read beside what each should take, and that no
  big general fault is left that would slow the rollout and also later fix-up tasks, and it names its evidence, that trial's breakdown. The rollout then starts with no further word from the GM. Until then
  the trials go on, even if they use up every piece.
- **FR-011**: A program holds the pieces, not the session's memory. Until `shape.md` holds the GM's go, in their words with the date (there since 2027-01-01), and the judgment of FR-010 on the last trial,
  `make feature-shape F=538 GATE=1` does not end the trials, and no piece is handed to a builder but the one named as the trial.
- **FR-012**: Until that program is in force, the holds that stand on the pieces today (`make pool-hold ... ON=session`, which no date ends) stay on them and go with them into this feature. The date in
  their descriptions, 2027-01-01T15:00Z, runs out by itself and is not what holds them.

## Point 7: the checklists are tested, and mended

The GM: "it seems like our procedures have not yielded good results because you were willing to move forward with the other 13 tasks", and "we can refine them as we go if it turns
out that we end up missing things and need to update those checklists". Today `overhaul.md` asks whether the trials get cheaper (question 7), and nothing refuses a rollout after a bad one.

- **FR-013**: For any overhaul, the gate that ends the trials is refused while the last trial has no expected time or no time taken, while a known cause is still open, or while the judgment of FR-010 is missing, names an
  older trial or names no evidence that exists. The refusal says which. No count of coverage runs and no multiple of the expected time ends the trials or keeps them going: the expected time is what a trial is
  read against. It is the same program as FR-011's and reads the table of FR-007; `overhaul.md` says so in its questions 6 to 8.
- **FR-014**: After each trial, what the checklists used in it (`overhaul.md`, `speed-ups.md`, `slow-run.md`, `expected-times.md`) failed to ask is written into the one that should have asked it, or the trial's record says that nothing was missed.

## Point 8: how missing coverage is filled, for later

The GM: "part of this, is kind of capturing what a good general procedure is like for doing these kinds of validations", since these "are things that we will want to do for the
validation fix-up builders when coverage is lacking in the future".

- **FR-015**: One page says how missing coverage is filled quickly. It is written before the next trial, the trial's builder works by it, and each trial's mends go into it.
- **FR-016**: What serves only this one-time work (the list of lines, the cut into pieces, the trials) stays in this feature and not on that page.
- **FR-017**: F534 names the page as what a builder is given who mends a validation that is red for missing coverage. No other builder is sent to it.
- **FR-018**: The builder's tools, brief and instructions, for a coverage piece and for the mend of a validation red for missing coverage alike, lead it to fill all the gaps in one go, so that one or two
  coverage runs are the ordinary case. The coverage runs of each such task are counted. This is in force before the next trial. The count is a flag to look at and ends no trial.

## Success Criteria

- **SC-001** (FR-001, FR-011, FR-012): before the trials have ended, asking for a builder on a piece that is not the trial is refused, by a test and once on a real piece. It is also refused after 2027-01-01T15:00Z.
- **SC-002** (FR-002, FR-003): the next trial's record shows no build of crates one by one after a compile error, no crate compiled that neither the piece's changes nor `staging`'s reach, `lane_flow`'s tests no longer the bulk of
  a coverage run, and a time report that counts the coverage builds.
- **SC-003** (FR-004, FR-005): the expected times stand in the feature, dated before the next trial, each step's with the sum it comes from, and the piece's total.
- **SC-004** (FR-006 to FR-009, FR-014): each trial has its line, its steps beside the expected times, its faults by kind, and what the checklists missed; no trial started before the causes of the last were mended.
- **SC-005** (FR-013): tests show the gate refused for a trial with no expected time, for an open cause, for no judgment, for one on an older trial and for one whose evidence is missing, and passed for a slow last trial
  with a good judgment.
- **SC-006** (FR-010): the judgment on the last trial, with its evidence, and the GM's go are recorded with dates no later than the first rollout piece's start, unless the trials used up every piece.
- **SC-007** (FR-015 to FR-017): the last trial's builder needed no instruction on filling coverage that the page lacks, and F534 names the page.
- **SC-008** (spec-wide): after the rollout, a coverage run finds none of the listed lines untested. The minutes of each piece stand beside S3324's 101 and the expected time.
- **SC-009** (FR-018): the next trial's record gives its number of coverage runs beside trial 3's 19, and the reason for each run past the second; a test on a made-up red shows that a validation's fix-up gets
  the same output.

## Choices

Ours, not the GM's words:

- More than twice the expected time, or more than 3 coverage runs (both GUESSES), is a flag to look at and no bar.
- That a trial may run at any power cap, with the speed and the cap beside its times, is ours: it lets a slow processor be told from a slow procedure.
- The GM's go is recorded in this feature because they asked to give it. FR-013 does not ask it of every overhaul: "the goal in the long run is for me to not need to look at that".
- No number of clean trials is set. A small fault of the first two kinds does not by itself keep the trials going once its cause is mended; a big general one does, until a later trial is judged free of any.
- Question 2 of `overhaul.md` wants the meaning of a fault agreed with the GM. It is not put to them before the next trial: they signed the three kinds with the list, left the trials to the session, and see in `shape.md` how the kinds were applied.
- S3324 stands as the reference change: a coverage run says whether a piece is right, so no yes to its form is asked.

## Review history

- 2026-12-31, round 1: FAITHFUL, 4 mended (the bar named, faults not put to the GM, what the estimator is shown, each step's sum and total).
- 2027-01-01, round 1 (the ruling of 10:29 AM ET): CHANGES REQUIRED, 5 items (one or two coverage runs; D6's bound; trials using every piece; shape.md's first answer; power cap a choice), applied.
- 2027-01-01, round 2: FAITHFUL.
