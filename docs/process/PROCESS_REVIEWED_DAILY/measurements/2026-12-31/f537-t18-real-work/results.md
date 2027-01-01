# Slow runs held to their step's estimate (537 T18, 2026-12-31)

**Decides**: that a run is called slow only where it is also past the size its step was estimated to take, for the amount it was of.

**Counted**: the same 14 days of logs read twice from nothing, on a scratch copy: by develop's kept build with staging's settings, and by this task's build with its settings. Slow runs are those of 2026-12-28 to 30 whose load could be taken out.

| | before | after |
|---|---|---|
| slow runs of all steps | 5,179 | 2,498 |
| `check-tier:build`, of 10,600 runs | 788 | 4 |
| `builder-checks:build`, of 5,325 runs | 674 | 13 |
| seconds lost by the slow runs of these two, over the three days | 29,392 | 897 |
| slow tails that stand | 180 | 170 |
| flags above, below, slower | 70, 7, 13 | 70, 7, 13, the same steps |
| `FLIPPED` of `make step-times DAYS=7` | 4 | 4 |
| slow runs that the kept lines name within their estimate, by `look.py` | 53 of 742 | 0 of 653 |

The figures before are the task's own: 674 and 788. The seconds fell for a second reason too: what a slow run lost is now counted from its estimate, where that is more than the usual time, and no more from the usual time.

**Are the runs that stay slow?** The ten slowest builds that the lines name were read in the logs. All six of `builder-checks:build` were of one crate and took 101 to 446 s by the clock; the five of them past 300 s used 14 to 49 s of processor time, so
most of each was a wait. Of the four of `check-tier:build` three were of one crate and compiled 15 to 85 units; one was of five crates and is held to 300 s, not 60.

**The three flags that F537.T05 found right still stand**: `check-tier:run` (136 slow runs, now 94), `check-tier:suite` (108, 108) and `rust:slot-wait`.

**Left**: `rust:tool-build` (189 of 207) and `make:builder-checks` (91 of 117) lose most among the builds still. The first has no count of changed crates in its line. The second's estimate is for one or two crates, an amount the settings cannot
divide by: filed as F537.T26.

**What this cannot say**: whether an estimate is right. A step whose estimate is too high now hides its slow runs up to that size.

**Again**: `make step-times TEXT=1` by each program in a scratch repository whose `.git/karo-events` is a link to the logs, its output to `<name>.txt` and `karo-lane/step-times.jsonl` to `<name>.jsonl`; then `compare.py <old> <new>` (`compared.txt`) and
`look.py 2026-12-27 <name>.jsonl`.
