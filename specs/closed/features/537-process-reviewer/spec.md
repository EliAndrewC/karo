# Feature 537: the process reviewer looks back about once a day at where our time went

**Created**: 2026-12-31

**Status**: Draft

**Shape**: none (one periodic run, made once)

**Approved**: the GM, 2026-12-31, "If you agree with this, then let's go ahead and file the feature for it."

**Affects**: tooling

**Input**: `request.md`, its three sections of the GM's words

## Why

Most of our gains in speed came from the GM reading a report and asking why something was slow: "it's been me who has been driving the process". A first try at a
periodic review failed: "over 80% of what we did ended up being counterproductive and cost us more time and tokens than it saved". The four-hourly look that runs
today holds counts of tasks to fixed limits. It compares only one task's steps with what they should take, and those sums were written by people who knew the step.

## Scope

- **In**: the steps of tasks, of promotion and, where a validation or a practice run took place, of validation; make targets, hooks and checks of the karo project; the changes to our process that did not work out (Point 8); the run that reads them; what it files.
- **Out**: the reports themselves: `make ttt` (S3355, S3347), promotion's (S3354), validation's (F534.T09).
- **Out**: turning validation on. Nothing here starts it.
- **Out, for later**: running it for other projects. "But for now, let's just worry about the karo project." The design must not stand in the way (FR-016).

## Point 1: an expected time from first principles

The GM, 2026-12-31: "What I want to do is look at what a step or stage or task or make target or whatever it is what does it accomplish? And then kind of just think
through what an efficient way to accomplish that would be and how long we would expect that kind of efficient implementation to take for a project of this size."
And: "I don't want us to read through the code and then use that to make a determination".

- **FR-001**: One file holds an estimate for each step: what the step accomplishes, one of six sizes (under 0.1 s, some tenths, about 1 s, some seconds, tens of seconds,
  minutes) and the reason in a line.
- **FR-002**: Whoever estimates is shown what the step accomplishes and the project's size, and has no way to see its code, its present time or its rank among slow steps.
- **FR-003**: One first pass covers the steps that run often or long, taken from the logs by their total time. A step met later with no estimate is found by the program and gets one the same way.
- **FR-004**: The estimate has a checklist of its own under `docs/process/question-lists/`, which points to question 12 of `speed-ups.md` for the sum and does not repeat it.
- **FR-005**: An estimate is raised only for something the step was found to accomplish that the estimate left out, written beside it with the date; never because the step is
  slow. His words: "adjust the estimate based on what the step is actually accomplishing, not just what we thought it was".

## Point 2: a flag that does not flip

"if we implemented some naive thresholds, then that could cause something to constantly be changing buckets in a way that like alerts us when it shouldn't".

- **FR-006**: A step is flagged only for a wide gap from its estimate over several runs. 0.9 s and 1.1 s give the same answer, and a flag once raised does not come and go with small changes.
- **FR-007**: A clock time is judged with the machine's load taken out; where that cannot be done the step is not judged, and the page says so.

## Point 3: history beside it

"we can see where it went wrong, or we can see how often it is taking way longer, because sometimes things will be mostly fast and then on 10% of tasks, they take
100 times as long".

- **FR-008**: A step that got slower than its own past is named, with the day it began and what landed then.
- **FR-009**: A step that is mostly fast and in a small share of its runs far slower is named, with those runs and what they have in common.

## Point 4: the run

- **FR-010**: The lane's runner starts it after about a day's worth of finished tasks, counted from the project's own log. Nobody has to ask for it, and nothing waits for it.
- **FR-011**: A program makes the reports on tasks, promotion and validation and picks what stands out. Each report has a short checklist, which a low-effort Sonnet agent goes
  through. Where a report does not exist yet or nothing ran, its checklist is skipped and the page says so.
  The one for tasks asks also after "what percentage of our time we spend compiling, or how long our unit tests take to run", and a task's time against its lines of code; the one for promotion always after the slowest promotion.
- **FR-012**: A low-effort Opus agent is started only for what looks wrong. It may answer that nothing is owed: "the point is not that if a task is ever outside the norm, then...
  We definitely need to fix it".

## Point 5: it must not repeat the first try

- **FR-013**: A run files few tasks, taken in order of the time and tokens lost. Each names its figure as it stands, what it should become and the command that prints it.
- **FR-014**: Once such a task has landed its figure is read again. A change that did not help is taken out, unless it also mended a fault.

## Point 6: one look, not two

- **FR-015**: Where the four-hourly look (`TARGET_TIME_RATCHETED.finished_tasks_looked_at`, agent `pace-look`) asks the same thing, one of the two stops asking. No figure is judged by two agents.

## Point 7: small, and not tied to karo

- **FR-016**: Paths, counts, sizes and estimates come from the project's own settings and logs; no name of karo's stands in the program.
- **FR-017**: The run's own tokens are counted, told on its page and held to a limit. The plan states the estimate and the limit.

## Point 8: the changes that did not work out

The GM, 2026-12-31, 3:36 PM ET, on "the changes that we made that didn't work out over the last day or over the last couple of days": "How many of them were there? What percentage
were they? What might have prevented them? And do they have anything in common that we need to tweak? And then maybe that's a fourth thing that we run on a daily basis".

- **FR-018**: The run has a fourth report: of the changes to our process judged in the last day and in the last three days, how many fell short and what share, against the days before. Each is listed
  with its task, its rule, the figure that fell short and what became of it: mended, taken out, let go as small or still open. A change that made nothing better counts as one that made things worse does:
  "whether it made things worse or failed to make things better".
- **FR-019**: Its checklist asks what might have prevented them, what they have in common, and whether the right thing was measured. A finding goes the way of every other (FR-012, FR-013), under the same limit on tasks filed.
- **FR-020**: The report reads what the looks back at our changes have already recorded and judges no figure again. The tasks the run itself filed are in it like any other, their share said apart: "maybe that kind of covers the whole checking the reviewer itself thing".
- **FR-021**: The checklist for tasks asks whether a task compiled too often for the lines it changed: "if we change 50 lines of code and then we invoke the compiler like 11 times, then that's probably too many compiles".

## Success Criteria

- **SC-001** (FR-001 to FR-004): of the last seven days' total step time, 90 in 100 (GUESS) lies in steps with an estimate, and the estimator's saved prompts hold no time, rank or code.
- **SC-002** (FR-006, FR-007): the last seven days replayed day by day: no step's flag comes, goes and comes again; and of ten flags read by hand (GUESS), eight or more are truly far above what the work needs.
- **SC-003** (FR-008, FR-009): a made-up log with one step that got slower on a known day and one with a slow tenth: both are named, with the day and the runs.
- **SC-004** (FR-010 to FR-012, FR-017): two runs in a row start by themselves, end with an answer to every item, and start no agent once past the limit; a run with nothing wrong starts no Opus agent.
- **SC-005** (FR-005, FR-013, FR-014): after 30 days (GUESS), of the tasks the runs filed and landed, more than half lowered their figure; each that did not is taken out or has its reason; no
  estimate was raised without a thing accomplished beside it.
- **SC-006** (FR-015): no figure or step stands in both agents' pages.
- **SC-007** (FR-016): a test runs the program on a small made-up project with its own logs and settings.
- **SC-008** (FR-018 to FR-021): made-up records with a known number of changes that fell short, three of them alike and one a miss let go as `small`: the counts, the shares and what became of each are right, and what the three share is named.
  On our own records of the last three days, five listed changes checked by hand (GUESS) are listed rightly. A made-up task with 11 compiles for 50 changed lines is called `WRONG` by the checklist for tasks, and one with 3 is not.

## Choices

Ours, not the GM's words:

- A run is due by the count of tasks, with a shortest and a longest wait beside it: a burst would else start several in a day, and a day in which something broken stops the tasks would start none.
- The checklist for tasks also reads the figures of steps, hooks and make targets; these have no checklist of their own.
- A step far faster than its estimate is listed too, since he said "in a different bucket": it may no longer do its work. It is no loss of time and ranks last.
- Steps that grow with the change (a build, a test run, a whole task) are estimated for a stated amount: a crate, a hundred lines.
- What a run files is follow-up work under the week's soft cap. Past the cap its findings stand on its page only, and it files no task.
- When most of what the runs filed did not help, the runs stop filing and the GM is told.

- "The last couple of days" is read as three. The days before are the seven before those; the records begin on 2026-12-26, so at first there are fewer, and the page says how many.
- A change that fell short and is worth a task has one from its look back. The fourth report files only for what several have in common, for what would have prevented them, or for one that is open with no task,
  such as a setting's trial.
- The first real run does not wait for the fourth report. Until it stands, it is skipped as any other missing report is (FR-011).

## Review history

- 2026-12-31, round 1: FAITHFUL, 1 mended (validation's steps named in Scope).
- 2026-12-31, the fourth subject, round 1: CHANGES REQUIRED, 5 items (small misses count as short; which misses have a task; the cause reader told of changes; compiles tested in SC-008; figures of T09, T10 labeled), applied.
- 2026-12-31, the fourth subject, round 2: FAITHFUL.
