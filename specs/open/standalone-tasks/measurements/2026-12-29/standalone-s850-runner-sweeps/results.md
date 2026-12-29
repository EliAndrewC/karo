# S850: where the lane runner's processor time goes, before and after its two kept answers

Measured 2026-12-29, on 22 cores under a load of 20 to 40 throughout. All figures are processor time, not clock time.

## The live runner before the change

`utime` and `stime` of each thread in `/proc/<pid>/task/*/stat`, and `rchar` of its `io`, read twice 100 s apart:

| thread | processor seconds in 100 s |
|---|---|
| handouts (the picks) | 51.1 |
| ends | 30.3 |
| tells | 11.6 |
| repairs | 8.5 |
| disk | 0.3 |
| all | 101.8, with 221.8 MB read |

## The steps, by a probe

An unoptimized test build called the runner's own steps over a copy of the live repository's state (its `.git` logs and refs), two warm rounds each of
the old code and the new:

| step | before | after |
|---|---|---|
| a pass of the ends | 4.71, 4.34 s | 1.75, 1.75 s |
| a pass of the handouts | 50.3, 98.4 s | 26.6, 51.2 s |
| `stopped::pick` | 3.5, 4.3 s | 1.1, 1.2 s |
| the ground of the walk | 3.7, 4.8 s | 1.3, 1.6 s |
| the held repairs | 0.62, 0.63 s | 0.99 s after a log moved, 0.14 s with none moved |

The second round of the handouts ranks afresh on both sides.

## The shares, by stack samples of the probe

- Before: `designated::set_over` was 50% of the handouts, made some 8 times a pass; `repairs::open` 63% of the ends, 3 or 4 times a pass. The copies of
  kept rows that S850's title suspects were 6% of the handouts.
- After: `held_idle_in` is 24% of the handouts and `sweep::Asked::read` 14%; `lane_log::batches` is half of what the ends still take.

## Not measured

The live runner after the change; `short::said` on the kept set (9.7 and 10.9 s before it read that one); the tells' thread, taken apart by nothing here.
The probe was not kept in the tree.
