# Bugs filed against bugs finished, by severity (S3220, 2026-12-31)

**Figures.** measured 2026-12-31 (`count.sh 2026-12-31T05:10:00Z` beside this file, over the task files added on `staging`, open and closed)

| 24 hours that end | critical or major filed | critical or major finished | critical alone, filed | critical alone, finished |
|---|---|---|---|---|
| 2026-12-31T05:10Z | 17 | 14 | 0 | 1 |
| 2026-12-30T05:10Z | 20 | 10 | 4 | 1 |
| 2026-12-29T05:10Z | 5 | 1 | 0 | 0 |
| all three | 42 | 25 | 4 | 2 |

Minor and theoretical ones filed in the same time: 64. Showstoppers, which joined before this: 4.

**What it settles.** More critical and major bugs are filed than finished, each day, so the critical ones alone join by themselves (S3220's own
rule for that case). The setting `designated-bugs` at `major` takes the major ones too.

**What it cannot say.** A severity has been said only since 2026-12-28, so a bug filed before it and finished since is in neither count, and the first
day is short of both. A bug filed late in the span had little time to be finished.

`joined.py <since>` counts, on a standing designation, what the looks at S3220 read.
