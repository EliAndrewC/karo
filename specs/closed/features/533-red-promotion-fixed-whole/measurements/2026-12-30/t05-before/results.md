# T05: a red promotion to its whole batch on develop, before the new path

Measured 2026-12-30. Command, from this feature's directory (1.2 to 2.4 s; reads only):

    python3 -I whole.py --until 2026-12-30T21:25:00Z
    python3 -I whole.py --until 2026-12-30T21:25:00Z --show check-5045 check-5040 check-4878

## What is counted

A red promotion is a `check-<n>` snapshot whose first run in the lane's log exited non-zero, since 2026-12-16. Its time runs from that run's
line to the first recorded tip of `develop` (lane events and, since 2026-12-29, the reflog) that holds every commit of the batch and, for each
change taken off, the commit its repair handed in (followed on where that repair was itself taken off). Elapsed minutes, not work time: whether
anything waited on each was not measured. Not counted: a change that only landed after the batch; validation.

## Figures

| red promotions | count | median min | 90th percentile min | not whole | median without moot-dated |
|---|---|---|---|---|---|
| all | 258 | 40.4 | 196.8 | 0 | 38.3 |
| nothing ejected | 144 | 33.5 | 147.9 | 0 | 33.5 |
| something ejected | 114 | 53.5 | 316.5 | 0 | 50.0 |
| first of its episode | 112 | 37.2 | 170.3 | 0 | 35.6 |
| first 20 since 2026-12-16 (`--first 20`) | 20 | 54.1 | 153.0 | 0 | not taken |

"First of its episode": no earlier red's batch was still short of `develop` when it began, so 146 of the 258 began while one was.
Ten minutes earlier (`--until 2026-12-30T21:15:00Z`) the same median and percentile, over 252 whole and 6 not: check-5043 and check-5045 to 5049,
all waiting on `fbc902c50d`, which `develop` held at 21:16.

25 reds are "moot-dated": a repair closed as already mended names no commit, so the first tip of `develop` after its closing is taken. An estimate.
`agreed.md`'s 254 reds were counted earlier and its time runs only to the next promotion of anything.

## Followed by hand (log, pool log, git), agreeing with the script

| check | first red (Z) | what held it | whole (Z) | min |
|---|---|---|---|---|
| check-5045 | 12-30 20:11:39 | its one change `fbc902c50d` (r781's repair) | 12-30 21:16:03 (reflog; check-5050 promoted 21:16:54) | 64.4 |
| check-5040 | 12-30 19:52:59 | r780 handed in `30eca948c9` | 12-30 19:58:49 (check-5042) | 5.8 |
| check-4878 | 12-29 16:42:45 | 67 changes and r771's `a20fc69531` | 12-29 17:22:23 (check-4881) | 39.6 |

## The new path

A check with a repair of `why` `promotion` in `repairs.jsonl` is reported as `new path`, with the same start and end; `--first 20` takes its first
20. None exists yet, so that branch has read no real line. A commit its builder takes out counts when the fix reaches `develop`, not the task that redoes it.

## Levers

None new: the lever on these figures is this feature itself, T01 to T04.

SC-002's target stays 30 minutes, a GUESS, already below the median.
