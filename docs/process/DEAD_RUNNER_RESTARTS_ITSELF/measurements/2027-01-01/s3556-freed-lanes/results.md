# The lanes a move of karo's build starts again (S3556, 2027-01-01)

Before the change, over the two served projects with a lane, `/diagram` and `/karo-sample`:

- `make look-script SCRIPT=docs/process/DEAD_RUNNER_RESTARTS_ITSELF/measurements/2027-01-01/s3556-freed-lanes/count.py`: `FAILED 0, USED 0; started 0, refusals 1`
- `make look-script SCRIPT=docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2027-01-01/s3545-run-again/count.py`: `LEFT 0, TWICE 0, NAMED 100; refusals 0, lanes 2, held by hand 0`

The one refusal is `/karo-sample`'s batch lane-1 of 2026-12-31T17:41:27Z, which ended on karo's own check `sync-with-main` with no change
of the project at fault. LEFT counts an open batch alone, so it does not see that form.

## The rule over the moves kept (the same day)

`make look-script SCRIPT=docs/process/DEAD_RUNNER_RESTARTS_ITSELF/measurements/2027-01-01/s3556-freed-lanes/replay.py`, which reads each move of `running.log` against each lane's log up to it: `MOVES 1270, ASKED 0, HELD 240`.
No lane yet stood still that the rule would have started. 240 moves met `/karo-sample`'s refused tip under its hold, where it starts nothing.
