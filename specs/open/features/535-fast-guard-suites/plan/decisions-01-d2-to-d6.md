<!-- Part 1 of feature 535-fast-guard-suites's plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

### D2. Over the bar, a suite is judged by a run alone, with the machine's load taken out (T07, T08; FR-009)

The run beside others comes first, and one within the bar ends there. A suite past it runs again alone, up to twice (GUESS), and its least time counts. A fixed piece of
work is timed just before and after; where it runs slower than on a calm machine, the bar rises by that ratio. 536 needs the same piece of work (its FR-008): whichever feature
lands first puts it in a shared crate, and the other calls it.

- Turned down: processor seconds. Load moves them little, but they do not see a sleep or a wait that runs out, two of FR-008's four usual causes.

### D3. One record of green times, written by `hookrun.sh` (S3299, S2050, T07; FR-010 to FR-012)

`<suite>.s` holds the last time alone, a killed run's too. S3299 adds beside it the green runs of the last eight days (GUESS), and always the last ten green runs (GUESS) however old, each with its time of
day, a wait for a compiler place left out. Only a suite with no green run kept has the 1200 seconds of today (FR-012). The bound reads the record, and so does `make pace` (S2050). T07 reads it for the times of the suites already past the bar. The event log stays the source for what is weighed once: FR-007, FR-013 and the
success criteria.

- Turned down: `hookrun.sh` reading the event log at each suite's start, a search of large files for one number.

### D4. The builder's run of a suite comes back, for three kinds of change (T07, T08; FR-008)

S2462 took that run out of builders on 2026-12-30: it had cost them 496 minutes over 354 runs on 2026-12-28 (measured 2026-12-30 (`make builder-steps-cost DAY=`, S2462's entry in `docs/process/GUARD_MESSAGE_TERSE/history.md`)). FR-008 changes that
decision, and T08 enters it in that history. What is different now:

- **When it is owed**: only where the change touches the suite's own files (its `test-` file or shard, and any file of cases that this suite alone sources, as `sync-with-main-cases.*.sh`), the
  guard's script or the guard's own Rust module. A helper that several suites share, a shared module or the harness owes nothing; promotion runs those suites, and S2050 sees them grow.
- **How**: `make builder-checks` runs it, on the guard built from the tree where its Rust changed and on the kept one where not, and writes its green and its time beside the
  crates' greens. The hand-in runs nothing and refuses where that green is missing (`CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in`).
- **Its row**: both commands are marked `out` in `builder-steps.json`, and a step that is out returns only with the GM's words, dated
  (`BUILDER_STEP_WEIGHED.taken_out_stays_out`). They are, for its `returned`: `the GM 2026-12-31: "..."`, with these words whole: "making it so that our mechanical checks kind of detect when these kinds of things get really long and stop
  that from happening". T07 puts the row back with S2462's figures,
  and T08 puts in what T07's days as a note have shown.
- **Since then**: the step's reader refused T07's run and S3368 took it out. The GM brought it back on 2026-12-31, and S3407 holds that work and their words. It judges each suite
  by D7, in place of the flat `suite-bar-s` that a revert brings back, and puts that in the rule `long_suite_split`. T08 weighs what the lone runs
  add to a builder's wait before it refuses anything.
- T07 only names a slow suite; T08 makes it a refusal, once the bar and the step are weighed. Where the step's reader refuses it, the task
  stops and the session asks the GM.
- Turned down: refusing at promotion, which the spec rules out.

### D5. One list holds every suite past the bar (T07, T08, T10 to T15; FR-010)

`tests/hooks/slow-suites.txt`: a line a suite, with its time and either `standing` or its reason answered against the four usual causes. A `standing` time only goes down;
the other is raised only with a new reason. A task that makes a suite fast takes its line out. It follows `git_starts_standing.txt`, which does this for tests that start git.
Whichever task first needs the list makes it; T07 added the `standing` lines it has, by the flat bar of that day.

T21 makes the lines again from the expected times: a suite past its bar gets a `standing` line at its least green time, and a suite on it that is within its bar loses its line unless the line holds a reason answered against the four usual causes: such a line stays. A suite within its bar is never named or refused for its line. S3407 adds no line.

### D6. How a suite is made fast, and what goes to Sonnet (T04 to T06, T09 to T15, S3276; FR-003 to FR-006)

1. The script times the suite line by line, and the largest cause goes first. What is asked of each case is what it must do to test what it tests (FR-007).
2. Each case is written into `cases.tsv` in the task's folder under `measurements/`: what it proves, and the Rust test that takes it over, or `stays`.
3. The case goes to Rust as values handed in, with no process started (`TESTS_DECIDE_ON_VALUES.no_process_started`). At least one real run stays in the shell.
4. A fault put into the guard on purpose turns a test red, for each group of cases moved.

The deciding, 1 and 2 with one case of each kind moved as the example, is on Opus. The moving of the other cases is a task of its own, marked mechanical, which the runner gives to
Sonnet (`QUESTIONS_ANSWERED_IN_PROPORTION.mechanical_task_marked`); one that meets a choice its map does not settle stops and says which.

