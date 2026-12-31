# The cut calls of `make rust-recheck` (2026-12-31, S3401)

`python3 -I cuts.py 2026-12-28T00:00:00Z`, at 22:55Z on 2026-12-31. It reads the builders' transcripts and the event log, and writes nothing.

| what | count |
|---|---|
| calls since 2026-12-28 | 31 |
| cut by a time limit | 5 |
| cut and their run lost | 4 |
| answered for another step | 0 |

The 4 are S3324's first builder's, begun at 21:07:36Z, 21:10:29Z, 21:14:53Z and 21:20:29Z, each `timeout 170 make rust-recheck STEP=cover`, some 11
minutes in all. The second is the first's own words over the same code; before the last the code was edited, so there a kept run would have answered
nobody. The fifth is S3401's trial of the change: `timeout 4 make rust-recheck STEP=test CRATE=rust/guard/shared/set_down` was cut, said that its check
goes on, and the same words then followed that run to its green.

Bounds: a run ended early because its code was edited logs no `run-start`, so its cut call counts as lost: read such a one by hand.
