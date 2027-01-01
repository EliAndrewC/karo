# The git starts of lane_flow's tests, before and after S3425 (2026-12-31)

**Question**: how many fewer git processes do the lane's steps start once `rust/guard/shared/os/src/known.rs` answers what git's own files say
and what was answered before?

**Method**: the `git_starts` that the gate's log writes for each whole run of lane_flow's tests (222), by `starts.py`. Each run is green.

| version | git starts |
|---|---|
| before: four runs in other trees at the same hour | 48,710 to 48,862 |
| refs and places read from the files, answers of whole ids kept | 38,011 |
| and refs put as ids, folders below a tree's top, `cat-file --batch` | 34,779 |

**Result**: 29% fewer. In the trace of the second version 2,932 `rev-parse` were left.

**Time**: no gain is shown. The load was 60 to 93 on 22 processors. The gate's log has 520 processor seconds for the run of 38,011 starts, 633 for that
of 34,779, and 478, 562 and 631 for the old code in the same hours. Two runs by hand, each cut at 165 s, old at a load of 84 and new at 61: both had used
about 550 processor seconds, and the old one had made 32,994 of its 48,459 starts, the new one 33,709 of its 34,779. S3450 times both at a quiet hour.

**Limits**: a git that a script, a `make` or a test's own `Command` starts is not in the count. A filing or a hand-in outside the tests was not counted.
