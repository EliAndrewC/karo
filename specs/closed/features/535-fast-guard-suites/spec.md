# Feature 535 - the guard suites are fast, stay fast, and run only when what they test has changed

**Approved**: the GM, 2026-12-31, "please open a feature to speed up the shell strips, starting with those six"

**Status**: Draft

**Created**: 2026-12-31

**Affects**: tooling

**Shape**: Target (three figures brought to where we want them: a suite's time, a hang's length, the suites a promotion runs)

**Input**: `request.md`, "The GM, 2026-12-31, about 10:35 AM ET (verbatim)"

## Why

The guards' shell suites are slow, nothing stops one from growing slower, and most run whether or not a change touched what they test. In the
24 hours to about 10:35 AM ET on 2026-12-31 (event log, the middle run of each suite) half of them took over 13 seconds and six over a minute, on a loaded machine; each of the night's 20 promotions that ran suites
ran about 57 of the 93 (`request.md`, "What the session had found"). Every change waits for that.

## Scope

In: the shell suites under `tests/hooks/`, a shard of a split suite counted as a suite; their runner; the pick of which suites run.

Out:

- Unit tests in Rust, the check that refuses a slow one and its checklist: feature 536.
- The lint rules and what they are for: feature 534. The rest of validation is 534's too; only what makes it run every suite is here.

## Point 1: the slow suites are made fast

The GM: "speed up the shell strips, starting with those six"; and of what makes them slow, "the things that are broken about them". A suite runs real
`make`, git and shell on purpose (`TESTS_DECIDE_ON_VALUES.shell_suite_real`), and that stays so for what is left in it.

- **FR-001**: The six come first: `sync-with-main` (148 s by its middle run), `karo-gate.5` (142), `karo-gate.6` (120), `parts.3` (87),
  `land-tooling` (79) and `karo-guard` (74). S3276, on two of them, comes into this feature.
- **FR-002**: Then the rest, by what each costs promotion: its usual time multiplied by how often promotion runs it, dearest first. The order is
  worked out again after the six, from the event log, by the seconds saved at promotion for each point of the week, since the feature stops at 10 points.
  What a suite can save is what it takes above its own expected time (FR-007).
- **FR-003**: Each suite is timed step by step before anything in it is changed, and its largest cause is taken out first. The work aims at what each
  case must do (FR-007), not at a number of seconds common to all.
- **FR-004**: What a suite decides is tested on values in Rust. At least one real run stays in the shell, to show that the guard is wired in and answers.
- **FR-005**: No check is lost. Each case taken out of a suite is mapped to the test that now holds what it proved.
- **FR-006**: The Rust tests that take over are fast by the standing rule for unit tests (`TESTS_DECIDE_ON_VALUES.slow_test_rewritten`), and the time a
  suite gives up does not come back as slow tests or as more shards.

## Point 2: a suite that gets long is caught and stopped

The GM: "making it so that our mechanical checks kind of detect when these kinds of things get really long and stop that from happening". Today the
bar of about 20 seconds is a guess that gates nothing (`HOOK_SUITES_RUN_BY_CHANGE.long_suite_split`), and a hung suite is ended only after 1200
seconds (`tests/hooks/hookrun.sh`).

- **FR-007**: No number of seconds is set for all suites. The GM: "That kind of target should come from a first-principles "what is being tested" estimate on a per-test
  basis." A suite's expected time is the sum over its test cases of the least that each has to read, start, compute or write to test what it tests. A case that tests a
  decision needs no start of the whole program where the decision can be asked in-process; one that tests the launcher, or real git, does. One-off set-up counts once. The sum is of waited time, so the work of cases that a suite runs side by side is divided by the parts it runs them in today. A suite is slow, past its bar, when its
  run alone, the machine's load taken out, takes over 3 times (GUESS) its own expected time and at least 1 s (GUESS) more. This is weighed on the event log's suite runs before the check is
  switched on: how many suites it names, and how often it would name one only because the machine was busy.
- **FR-018**: The expected time is made blind, by `docs/process/question-lists/expected-times.md`: whoever estimates is shown what the cases test, and neither the suite's present
  time nor how it is built. Cases are grouped by what they test, and the sum is made from one table of rates, each marked measured or GUESS. A rate that is itself slow only because of a fault we know is not used.
- **FR-019**: A new suite has its expected time before it is handed in. A new case adds what its kind takes, with no new estimate; only a kind the suite did not have is estimated anew.
  An expected time is raised only for something its cases were found to test that was left out, never because the suite is slow. A suite with no expected time yet is named as such and not refused.
- **FR-008**: A change that touches a suite, or the guard's own sources that it tests, is not handed in without the builder's own run of that
  suite, green and within its bar on the content handed in. A suite past its bar is red there, as a failing one is. The message names the
  suite, its time, its expected time, its bar and the usual causes: a sleep, a wait that runs out, a program started where a value would do, a larger number
  than the case needs. What this adds to a builder's time is measured and weighed under `BUILDER_STEP_WEIGHED` before it is switched on. A
  suite slowed by a change further off is FR-011's.
- **FR-009**: The check does not refuse for a busy machine. A suite past its bar beside others is judged by a run alone, or by a measure that load
  does not move; the plan says which.
- **FR-010**: A suite already past the bar when the check is switched on is held to its own time, which only goes down. The one other exception is
  a suite on a named list, with the reason it can be no faster, answered against FR-008's usual causes, and its time. It is held to that
  time, which is raised only with a new reason.
- **FR-011**: Growth that no one builder's run shows is seen too: a suite whose usual time has doubled in a week is named by `make pace` and filed
  as a task (S2050, which comes into this feature).
- **FR-012**: A hang is ended soon. A suite is stopped at a bound taken from its own last green times, so that one that usually takes seconds is
  ended within two minutes. Red and killed runs do not count toward the bound, and a wait for a compiler place is left out, as today. A
  suite never timed keeps the 1200 seconds. S3299 comes into this feature and holds the work.
- **FR-013**: The bound's factor is weighed on the event log first: no run that ended green in it would have been killed.

## Point 3: a suite runs only when what it tests has changed

The GM: "we should make sure that these kinds of tests only run when they have to, like when the things that they are testing have changed". That is a
rule already (`HOOK_SUITES_RUN_BY_CHANGE.affected_alone`), but any file a suite read when it last passed, and any it may depend on, counts as what it tests.

- **FR-014**: The cause is found before anything is narrowed. For the 20 promotions of that night, each suite that ran is listed with the changed
  file that made it run, and the files that wake the most suites are named, with why each suite reads them.
- **FR-015**: The reach is narrowed at those causes, the widest first. A suite is not run for a file it reads in passing, one whose change could not
  alter what the suite checks.
- **FR-016**: No suite is skipped when what it tests has changed. Where that is in doubt it runs, as now (`doubt_runs_it`). Nor does the narrowing hide the
  faults of S3317, suites that went red later for a change the pick had not covered.
- **FR-017**: Validation keeps a suite's pass as promotion does, and runs only those with no pass on the same content. In the practice run of 2026-12-31 all 93 ran each time, as
  the setup of `test-karo-gate.6.sh` marks the whole run as one on other code, so no pass is kept (F534.T04, `results.md`, "What was
  wasted", 4). That is mended, and no suite's own setup can make the mark for the run around it.

## Success Criteria

Times are the middle of a suite's green runs in the event log, over at least 10 runs or three days (GUESS), taken before and after. The
before-figures of SC-001 and SC-002 are of the window "Why" names. A before and an after are compared at a like load on the machine.

- **SC-001** (FR-001, FR-003): each of the six is at or under its bar, or on the named list with its reason.
- **SC-002** (FR-002): the same holds of every other suite, and the suites' total time in a promotion is given before and after. A suite whose task the ceiling of 10 points leaves undone stays on the list at its own time, and is named to the GM.
- **SC-003** (FR-004, FR-005, FR-006): for each suite changed, the map from old cases to new tests has no gap; a fault put into the guard on purpose
  turns a test red; the new unit tests each keep to `slow_test_rewritten`.
- **SC-004** (FR-007 to FR-010): a suite slowed past its bar on purpose is refused in a builder's run; a change that slows a suite past
  its bar, handed in with no run of that suite, is refused; and the week's count of suites judged is given. Over a week of ordinary work, no suite is refused
  that passes the bar when run alone.
- **SC-010** (FR-007, FR-018, FR-019): every suite has an expected time whose sum can be read, made by a reader who was given no time and no code; one added case raises it by that case's kind and nothing else.
- **SC-005** (FR-011): a week of kept times with one suite's doubled names that suite and no other.
- **SC-006** (FR-012, FR-013): a suite made to hang, with green times of about 11 seconds, is ended within two minutes. The event log's green runs,
  replayed against the new bound, lose none.
- **SC-007** (FR-014, FR-015): the same 20 promotions, picked again with the narrowed reach, run 20 suites or fewer on the average (GUESS, for 57; set
  again once FR-014 has shown what is needless). The promotions of the week after are counted the same way.
- **SC-008** (FR-016): in that replay every suite that was truly red for its change is still picked; and in the week after, no suite is found red
  on a change for which this narrowing skipped it; a miss the old pick would have made too is S3317's and is counted apart.
- **SC-009** (FR-017): validation run twice on the same content runs no suite the second time that passed in the first.

## Choices

- The bar was a flat 20 s, a guess that stood already, and then for an evening a flat 5 s, the session's own figure from a sum over an invented average suite. The GM proposed neither and agreed to neither: "TO BE CLEAR: I did not
  suggest a 5 second limit, I only suggested that 5 seconds was a lot more reasonable than 20 seconds" (2026-12-31). An earlier form of this page read their "Sounds good" as consent to it, wrongly.
- "Do our checklists not cover that?" (the GM, the same message). They do in the main, and were not applied. Question 12 of `speed-ups.md`, there since 2026-12-25, and since the evening of 2026-12-30 asked as soon as a time is called a goal, in a plan too, asks for such a sum.
  `expected-times.md`, there some hours before the 5 s was written, asks for the least work that does the job, estimated blind. FR-007 had a sum, but of one suite that does not exist, made by someone who had seen the times, and no
  review asked for more. Two gaps are real: `expected-times.md` speaks of steps of our tooling and never says that a suite is estimated case by case, which F535.T21 mends; and the six lines of feature 536's checklist ask why a slow test is slow, not what it should take.
- "Far above" is 3 times because `.settings/step-times.json` flags a step at 3 times its expected size. That figure and the 1 s are ours, not the GM's.
- The whole feature may cost 10 points of the week, counted from its start: "maybe we should set the limit to 10 or something just to be safe" (the GM, 2027-01-01), raising the 9 of 2026-12-31. Past that
  nothing of it is handed out before they have spoken. So the suites still to be done are ordered by the seconds saved at promotion for each point, and what 10 points do not reach is worth least.
- A slow suite is refused at the builder's stage: the run is owed at the hand-in, and promotion refuses nothing for a suite's time. The GM's "mechanically enforced at the builder level" is of unit tests, taken here for suites too.
- The named list with a reason follows his "if there isn't a tagged explanation for why it's so slow", also said of unit tests.
- "Within two minutes" for a hang is S3299's, not his. A suite that is itself slow may have a longer bound until Point 1 reaches it.
- S3300 (a named suite's shards run one after another) and S3316 (names in scratch repositories) stay standalone tasks: neither is one of the three goals.
- S3317 stays a standalone task.

## Review history

- 2026-12-31, round 1: CHANGES REQUIRED, 4 items (suite run owed at hand-in; listed suite held to time; S3317 stays apart; the figures' window put right), applied.
- 2026-12-31, round 2: FAITHFUL.
- 2026-12-31, plan 1, round 1: CHANGES REQUIRED, 4 items (last green runs always kept; a suite's case files owe its run; three tasks name the feature; who first makes the list), applied.
- 2026-12-31, plan 1, round 2: FAITHFUL. 1 item left (S2050's `waits-on: S3299` field): its file is outside this feature, so the session writes it.
- 2026-12-31, the new bar, round 1: CHANGES REQUIRED, 4 items (S3407 names the new bar; FR-002 orders by worth; T09 files new task A; T14 not the last group), applied.
- 2026-12-31, the new bar, round 2: FAITHFUL.
- 2026-12-31, each suite's own expected time, round 1: FAITHFUL, 8 mended (T20's figures labeled; T09's builder told; T10, T12, T14 name their suites' source; FR-007's side-by-side work; the margin in the bar's short form; T08 weighs the new bar; T21 takes lines out; question 12's date).
- 2026-12-31, each suite's own expected time, round 2: FAITHFUL, 1 mended (T16 is now S3458).
- 2026-12-31, a listed line with a reason, round 1: CHANGES REQUIRED, 6 items (T22 held to its own bar; T22 in the plan; T10 to T15's first grouping; T21 lands second; no suite named for its line; T20 says T09 did it), applied.
- 2026-12-31, a listed line with a reason, round 2: FAITHFUL. 2 items left (S3458 waits on F535.T22 too; S3407 names no suite within its bar for its line): their files are outside this feature, so the session writes them.
