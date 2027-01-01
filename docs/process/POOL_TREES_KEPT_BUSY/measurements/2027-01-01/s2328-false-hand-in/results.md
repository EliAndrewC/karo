# S2328: builder ends read as handed in with no hand-in (2027-01-01)

Method: `make look-script SCRIPT=docs/process/POOL_TREES_KEPT_BUSY/measurements/2027-01-01/s2328-false-hand-in/ends.py ARGS=2026-12-31`,
over the live pool's log and the lane's log, on the runner before the change.

```
false: 2027-01-01T01:31:22Z standalone S3418
false: 2027-01-01T03:18:34Z standalone S3441
false: 2027-01-01T05:21:47Z standalone S3439
ends read 480
read as handed in with no hand-in 3
done and woke for nothing 0
```

Each counted end had another task's `done` in its tree after its own dispatch line: S3418 (S3423's, 14 s after), S3441 (S3425's,
70 s after), S3439 (S3447's, 5 s after). S3439's report read `stopped at the context cap` and stood 14 minutes until the desk briefed it.
The words: of the 11,033 STATE lines kept under /diagram and /karo, `nothing is handed in` and `no commit handed in` read as handed in
by the old rule.
