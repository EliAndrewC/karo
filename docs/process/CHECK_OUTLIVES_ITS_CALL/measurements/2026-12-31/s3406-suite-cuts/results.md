# The cut calls of `make hooks-test` and `make doc-checks` (2026-12-31, S3406)

`python3 -I cuts.py 2026-12-28T00:00:00Z LIST=1`, at 01:24Z on 2027-01-01. It reads the builders' transcripts and the event log, and writes nothing.

| what | count |
|---|---|
| calls since 2026-12-28 | 103 |
| cut by a time limit | 3 |
| cut and their run lost | 3 |
| run ended under a call that followed it | 0 |

The three: `hooks-test SUITE=karo-gate` at 170 s, `hooks-test SUITE=karo-gate.6` at 110 s, `doc-checks` at 170 s, all on 2026-12-31. A call that runs
a hand-in too, and was cut in the hand-in, is not counted as a cut of these.

The trial of the change, at a load of 62.9 to 67.8 (2027-01-01, 01:25Z): `hooks-test SUITE=guard-log` was cut at 3 s and again at 75 s, both lines
naming one process group, and the third ask was given its green end, the suite having run 115.2 s. `doc-checks`, cut at 3 s, was asked again and
gave its end, a red of this task's own unfinished pages.

Bounds: a loop counts as one call. A run ended early because its code was edited logs no `run-start`, so its cut call counts as lost.
