<!-- Part 1 of feature 535-fast-guard-suites's plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

<!-- plan-archive: T07 to T08 moved to plan-done.md, 2027-01-01 (feature 375 FR-044) -->
### D3. One record of green times, written by `hookrun.sh` (S3299, S2050, T07; FR-010 to FR-012)

`<suite>.s` holds the last time alone, a killed run's too. S3299 adds beside it the green runs of the last eight days (GUESS), and always the last ten green runs (GUESS) however old, each with its time of
day, a wait for a compiler place left out. Only a suite with no green run kept has the 1200 seconds of today (FR-012). The bound reads the record, and so does `make pace` (S2050). T07 reads it for the times of the suites already past the bar. The event log stays the source for what is weighed once: FR-007, FR-013 and the
success criteria.

- Turned down: `hookrun.sh` reading the event log at each suite's start, a search of large files for one number.

<!-- plan-archive: T07 to T15 moved to plan-done.md, 2027-01-01 (feature 375 FR-044) -->
### D6. How a suite is made fast, and what goes to Sonnet (T04 to T06, T09 to T15, S3276; FR-003 to FR-006)

1. The script times the suite line by line, and the largest cause goes first. What is asked of each case is what it must do to test what it tests (FR-007).
2. Each case is written into `cases.tsv` in the task's folder under `measurements/`: what it proves, and the Rust test that takes it over, or `stays`.
3. The case goes to Rust as values handed in, with no process started (`TESTS_DECIDE_ON_VALUES.no_process_started`). At least one real run stays in the shell.
4. A fault put into the guard on purpose turns a test red, for each group of cases moved.

The deciding, 1 and 2 with one case of each kind moved as the example, is on Opus. The moving of the other cases is a task of its own, marked mechanical, which the runner gives to
Sonnet (`QUESTIONS_ANSWERED_IN_PROPORTION.mechanical_task_marked`); one that meets a choice its map does not settle stops and says which.

