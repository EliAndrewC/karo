# Which logged steps go by the processor's speed (S3607, 2027-01-01)

`kinds.py` over every green `Phase` line of the event logs, 2026-12-28T08:00Z to 2027-01-01T14:30Z, beside 32,371 samples. A time is put right by the
wait for a processor alone. 115 of 627 steps had 20 runs or more both at a mean cap of 20 W or less (0.76 GHz at the middle) and at 24 W or more
(1.56 GHz), and a usual time of 0.05 s or more. Output: `kinds.txt`.

| processor seconds over the time put right | steps | runs | times as long at the low cap, median (quartiles) | power of the speed, median |
|---|---|---|---|---|
| none logged | 41 | 19,149 | 1.78 (1.34 to 2.11) | 0.77 |
| under 0.1 | 4 | 1,864 | 1.20 (0.82 to 1.56) | 0.76 |
| 0.3 to 0.5 | 2 | 152 | 1.40 (the two: 1.12 and 1.68) | -0.10 |
| 0.5 to 0.7 | 1 | 366 | 1.95 | 0.52 |
| 0.7 to 1 | 4 | 1,383 | 1.43 (1.10 to 1.69) | 0.55 |
| 1 and over | 63 | 42,642 | 1.76 (1.48 to 1.92) | 0.75 |

- **The steps are of two kinds**, 71 of 74 at under 0.1 or at 0.7 and more, so a line of 0.5 parts them. The three between are all `times-kept`, the keeping of
  a run's test times, at 0.40, 0.48 and 0.66: that step may be of one kind on one day and of the other on the next, which the look counts.
- **Git's steps go by the speed.** The cherry-pick of a hand-in took 1.58 times as long at the low cap, its staging 1.84, its commit 2.28, at 1.26 to
  1.98 processor seconds a second. `meets-staging` and `green-tree`, which ask git and log no processor time, took 1.77 to 1.92. All is work on
  local files; no logged step of enough runs is a push or a fetch, so nothing here tells of the network.
- **The four under 0.1** are `shared-build`, which waits for another tree's build. Their times at the two caps are 0.72 to 1.66 apart, and that build computes, so a part of the speed
  is in them at second hand. They are not put right for it.
- **Of unknown kind most compute**, by their times. They log nothing to show it by, so they are said to be unknown.
- **Limits**: one laptop, five days; the work of a build or a test differs from run to run; the power is above the 0.5 in `machine_load`, which S3520 chose on
  four short steps, so a part of the speed stays in the times of steps that compute too, and `LOW_TIMES` is there for it.
- `kinds.py <from>` is the look's own count. On these days: 68 steps that compute, 3 percent of them not by the speed.
