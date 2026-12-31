# The cut calls of `make lint-fix` (2026-12-31, S3372)

`python3 -I cuts.py 2026-12-28T00:00:00Z LIST=1`, at 23:35Z on 2026-12-31. It reads the builders' transcripts and the event log, and writes nothing.

| what | count |
|---|---|
| calls since 2026-12-28 | 48 |
| cut by a time limit | 15 |
| cut and their run lost | 14 |
| run ended under a call that followed it | 0 |

Of the 14, 13 are S3326's and one is S3327's, each stopped by the harness 10 minutes after it was moved to the background. Eight of S3326's gave
several crates in one call and lost all that no crate's turn had said yet; its other five were loops of one crate a call, which lost the crate
under way. Five of the eight were sent together at 17:21Z: by the event log's `lock-wait` lines four of them stood 580 to 595 s in line for
the build lock.

The fifteenth is the trial of the change. Under a load of 47.9 two calls sent together, of `rust/guard/shared/text` and
`rust/guard/shared/tree_walk`, were cut at 5 s and asked again: both ended green, with two runs begun by the cut calls and none by the second
asks, and the tree as it was.

Where the minutes of the two tasks went, by the same event log: S3326's lint after its mends took 36 minutes (19:44Z to 20:20Z) and S3327's 38
(17:29Z to 18:07Z). S3326's eight cut calls span 16:19Z to 18:39Z, and the crate-a-call loops after them 18:40Z to 19:26Z.

Bounds: a call whose own output goes to a file hides what the keeper said, so the event log settles those. A loop counts as one call. A run
ended early because its code was edited logs no `run-start`, so its cut call counts as lost: read such a one by hand.
