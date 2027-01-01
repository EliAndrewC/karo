# The steps of 2026-12-31 that no row named, and what a run of `make lint-fix` costs and saves (S3422)

Load this file when: you weigh the row of `make lint-fix`, or ask where a step's time in the day's table went.

**Answer.** One builder ran the coverage step, S3328, which was no coverage task. Of the ten steps, nine belong to steps that have a row; `make lint-fix`
took 477.3 minutes over 31 runs and gets its own.

| step of the log | lines | minutes | where it stands | its row |
|---|---|---|---|---|
| `builder-checks:cover-build`, `cover-run` | 1 and 1 | 7.0, 0.1 | S3328, by `BUILDER_COVER=1` | `rust cover`, which is out; the setting is gone |
| `builder-checks:kept-read` | 2 | 0.0 | the same run, before its tests | `rust test --reaching` |
| `builder-checks:make-start` | 811 | 0.5 | between `run-start` and the first step | `last-run.sh before make` |
| `builder-done:found:make` | 408 | 6.4 | before `found`, outside it | `found` |
| `builder-done:ready:kept` | 408 | 5.5 | between `found` and `ready`, outside both | `ready` |
| `builder-done:format` | 180 | 2.4 | inside `tick:format` or `end:format` | none: its seconds are that part's |
| `builder-done:end:format`, `end:stage` | 3 and 3 | 0.0 | a hand-in that stopped there | `part format`, `part stage` |
| `make lint-fix` | 31 runs | 477.3 | three tasks: 534 T01, S3326, S3327 | its own |

- **What lint-fix saves.** 16 of its joined lints ended by naming findings still left (`lint-joined`, code 101). Found at validation instead, one costs another
  round: leg 2 of the practice run took 41 min 54 s, 41.9 minutes, lint the longest step (`make validation-report RUN=2026-12-31`).
- **What it takes.** The middle of the 21 joined lints of the day: 274 processor seconds, over 8 crates at the middle.
- **Limits.** One day, on which two tasks mended the lint of every crate: one run on 2026-12-30, none on 2026-12-29. 41.9 is an upper bound, since one round could
  find several crates' findings at once.

Again: `make builder-steps-cost DAY=2026-12-31`; `lint-runs.sh` here, run in `karo-events` of the git common directory.
