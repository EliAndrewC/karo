# The other 35 guard suites ask the guard itself after their first cases (535 T24, 2027-01-01)

On 2027-01-01, on 22 cores that other work kept at a load of 38 to 53; no figure is a calm machine's. "Old" is each suite at fcb4cee4c5.

## Before and after

Each suite once a side by `make suite-lines`, in one part, traced, four suites at a time, the old side first and the new some minutes after. Processor seconds are of user
and system; what a detached build takes is not in them. The trace's own cost is in both sides. Waited seconds are the load's as much as the suite's.

| suite | old, processor | new | old, waited | new |
|---|---|---|---|---|
| agent-model-hooks | 14.7 | 5.0 | 26.6 | 7.8 |
| agent-prefix-hooks | 15.9 | 5.3 | 28.4 | 7.4 |
| agent-stall-hooks | 7.7 | 4.2 | 13.1 | 7.6 |
| batching-hooks | 57.4 | 13.5 | 36.8 | 9.4 |
| builder-brief-hooks | 26.0 | 10.1 | 40.9 | 12.4 |
| builder-confine-hooks | 30.6 | 8.5 | 47.8 | 10.5 |
| builder-memory-hooks | 6.2 | 3.3 | 10.4 | 4.7 |
| builder-pool-hooks | 21.1 | 5.7 | 31.8 | 6.7 |
| builder-stop-hooks | 2.5 | 3.7 | 4.5 | 5.1 |
| checks-hooks | 14.5 | 18.6 | 19.9 | 23.5 |
| clone-sync-hooks | 43.4 | 26.9 | 55.7 | 31.3 |
| conflict-marker-hooks | 16.7 | 10.5 | 19.5 | 12.1 |
| discard-hooks | 21.7 | 7.7 | 31.1 | 10.9 |
| event-log-hooks | 12.6 | 4.2 | 18.5 | 5.7 |
| feature-approval-hooks | 31.8 | 9.5 | 52.7 | 14.5 |
| foreground-hooks | 3.5 | 3.3 | 4.7 | 5.4 |
| gate-hooks | 19.5 | 3.1 | 30.2 | 4.4 |
| gate-write-hooks | 23.4 | 5.5 | 41.7 | 7.6 |
| gm-tree-hooks | 15.4 | 1.7 | 26.2 | 2.1 |
| idle-tests-hooks | 21.8 | 7.7 | 43.3 | 21.1 |
| last-run-hooks | 0.5 | 1.4 | 1.0 | 2.4 |
| ledger-hooks | 5.7 | 2.1 | 8.9 | 3.3 |
| listed-hooks | 2.0 | 2.0 | 2.7 | 3.0 |
| measure-hooks | 37.4 | 5.1 | 50.8 | 6.8 |
| no-branch-hooks | 35.1 | 2.2 | 44.8 | 2.5 |
| pool-idle-hooks | 34.5 | 2.3 | 43.6 | 2.9 |
| review-round-hooks | 31.8 | 10.1 | 42.5 | 14.3 |
| set-down-hooks | 11.2 | 5.8 | 18.4 | 12.5 |
| spec-commit-hooks | 13.0 | 3.6 | 17.4 | 5.2 |
| stall-watchdog-hooks | 7.2 | 6.1 | 9.0 | 10.6 |
| static-runs-hooks | 25.1 | 6.7 | 41.0 | 11.2 |
| ttt-page-hooks | 5.2 | 2.7 | 8.4 | 4.6 |
| wake-calls-hooks | 7.6 | 3.8 | 13.0 | 6.5 |
| wakeup-hooks | 15.4 | 3.9 | 24.8 | 5.7 |
| workflow-hooks | 26.9 | 7.0 | 39.6 | 15.7 |
| the 35 | 665 | 223 | 950 | 317 |

Some old times are too low, and some gains too small: in a builder's tree the launcher says which kept guard runs, a trace hides from it that a suite asks, and so 15 suites of the old side and 10 of the new
were red under the trace. `last-run-hooks` and `listed-hooks` ended or went wrong early on both sides. Each case red on the new side was red on the old. The ten were green by `make hooks-test SUITE=`,
untraced, after the change, and the other 25 were green under the trace, so each of the 35 was seen green with the change in it.
`checks-hooks` reads dearer, 14.5 to 18.6: its old run was red, its cases then not the same work.

In use: the middle times of these suites' green runs since 2026-12-31T05 add up to 588 s over 1,781 runs (`look.py 2026-12-31T05`). The same after the change is for the look to read.

## Which suites

`look.py` counts the suites that have a guard's link and do not call `guard_named`: 35 before, 0 after. The "40" of the task's title holds five more, left as they are:

- `house-style-hooks`, `repo-safety-hooks`, `shell-check-hooks` and `source-block-hooks` run a table of Rust cases by `guard-cases.sh`, and start the launcher once or never.
- `scratch-sweep-hooks` asks the launcher itself, twice, with a build limit, and drives `make`.

`tests/hooks/slow-suites.txt` is as it was: its times are least green times in use, which these runs are not.

What the 35 should take, by `make expected-suites`: 16 processor seconds, a sum over every case. They take 223 under the trace, 14 times above.
