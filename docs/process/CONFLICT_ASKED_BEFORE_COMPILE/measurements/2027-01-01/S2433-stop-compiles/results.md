# What a builder compiled after a hand-in stopped on documents alone, and why (S2433)

2027-01-01. **Answer**: of 93 such stops from 2026-12-26T23:01Z to 2027-01-01, 9 were followed by a compile with no edit of code, 33 compiles in
all. The hand-in had asked for none of them.

| what the builder did | stops |
|---|---|
| resolved the documents and ran `make builder-checks CRATE=` of itself before the hand-in | S1413, S2077, 529 T18, S2195, S2289, S1111, S2333, S2374 |
| brought the tree onto `staging` by `ONTO_STAGING=1`, whose reply names the crates to check | S1677 |

- The stop said what to resolve and the command to run again, and nothing of a check: no builder was told that none is owed.
- `ONTO_STAGING=1` after a stop dropped the greens the work had, so the hand-in that followed asked for each crate again. Six more stops went that
  way (S1368, S1499, S1536, S2279, S2535, S3106), their builders editing code there or finding their libraries built.

## How

`make look-script SCRIPT=<this folder>/stops.py ARGS=2026-12-26T23:01:39Z`. The stops are the pool's log's, a compile is a `build` step of `make builder-checks`
in the event log, and an edit is an `Edit`, a `Write` or a shell command that writes and names a file of code. A check whose libraries all stood has no such
step, so the look of 2026-12-28, which counted the commands alone, read 10 of 52 where this reads 8.
