# Which logged steps say no processor seconds (S3638, 2027-01-01)

`unlogged.py 2026-12-31T20:00:00Z names` over the green `Phase` lines of every event log, before the change: 130 of 238 steps with 20 runs or more and a
usual time of 0.05 s or more said none, and no whole run of a command did.

| written by | steps |
|---|---|
| a command's whole run or its start (`walked.rs`) | 94 |
| a shell or a recipe (`measure event-log phase`) | 23 |
| the Rust checks, the hand-in and the carry | 13 |

**After**: a run of each writer in the task's tree, its line read, is told in the task's plan section; the days after the landing are the look's.
**Left out**: `slot-wait`, which computes nothing, a red suite or static step, whose kept log stands in the word's place, and two of the 130, `rust-recheck:cover-read` and the trial `t21-lint-trial:lint`, which run beside other threads: S3670.
