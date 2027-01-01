# Whether a time is judged by the processor's speed too (S3520, with S2330's question, 2027-01-01)

`speed_days.py` runs the test that S2306 set on 2026-12-28 before it had read the runs: the speed to the power 0.5 is kept only where the whole 95 in
100 range of the scatter with it, over that by the wait alone, is under 1, and where hours held against the hour before come nearer too.
Output: `speed_days.txt`, of 30,239 samples and 8,096 green runs of four steps in 81 hours, 2026-12-28T08:00Z to 2027-01-01T07:30Z.

| (1 + wait / 12) / speed^p | p = 0 | 0.5 | 1 |
|---|---|---|---|
| scatter, 90th over 10th percentile | 8.03 | 6.63 | 6.52 |
| its range over p = 0 | - | 0.79 to 0.86 | 0.76 to 0.86 |
| hour against hour, 147 pairs, off at the median | 1.23 | 1.22 | 1.23 |
| the same at the 90th percentile | 2.10 | 1.83 | 1.97 |
| the same, the mean | 1.353 | 1.329 | 1.333 |
| false misses excused, of 24 | 15 | 19 | 18 |
| planted slowdowns of 2 excused, of 107 | 11 | 15 | 21 |
| planted slowdowns of 3 excused, of 133 | 8 | 8 | 10 |

- **Both halves of the test are met**, so 0.5 is kept. The second is met narrowly: the range of the hours' mean over the wait's is 0.963 to 1.002,
  and the test asked no range of it. The gain is in the far cases and not in the middle one.
- **It costs**: 4 more real doublings of 107 are excused, for 4 more false misses of 24.
- **Not the power 1**, which told S2505's compile best (`docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2027-01-01/s3493-fixed-compile/`): these four
  steps read files as well as reckon, and 1 lets off more real slowdowns. `make fixed-compile` keeps its own, being of that compile alone.
- **The 1.1 and the 1.25 stay**: with the speed, 1.25 for the first excuses 13 false misses for 19, and 1.5 for the second 29 doublings for 15.
- **Limits**: one laptop, four short steps, whose own code may have changed within the days; hour against hour feels that least. Most of the scatter stays.
- **1.28 GHz**, the speed at which a step's time is told, is the middle of the 30,390 samples up to 2027-01-01T07:40Z.
