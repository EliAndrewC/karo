# The number of complaint #15 with the step renamed, and the most of one task (S3759)

Got on 2027-01-01 by `make format-repeats SINCE= UNTIL= [MOST=1]` of the mended counter, each stretch run once, every finished task counted and none sampled.

| stretch | logs | `NUMBER` | with `MOST=1` | `WORK` | runs | not known |
|---|---|---|---|---|---|---|
| 24 hours to 2026-12-30T18:39:07Z | as they are | 3.68 | 9, S2942 | 97 | 357 | 1 |
| the same | each `format` step called `format:tree`, its mark taken out | 3.68 | 9, S2942 | 97 | 357 | 1 |
| 2026-12-31T00:00:00Z to 2027-01-01T00:00:00Z | as they are | 0.31 | 9, S3337 | 156 | 205 | 6 |
| 2027-01-01T20:00:00Z to 2027-01-02T01:29Z | as they are | not run | 7, S3161 | 72 | 87 | 2 |

- **The old counter** gave 3.68 and 0.00 for the first two rows (the one who tried the number) and 0.31 for the third: the plain figure has not moved.
- **The parts**: the 97 tasks' own lines add up to 357 times, and 357 over 97 is 3.68. Of the 357 runs 340 came from `make builder-checks`, 17 from `make format`.
- **Most and mean part ways** on 2026-12-31, when the GM did not complain: a mean of 0.31 beside one task with 9.
- **Which most**: 9 is shown by the sentence `The most of one task` in the first two rows, and as the `NUMBER` in the last two, where `MOST=1` was asked.
- **The renamed copy** is made by `renamed.sh` beside this page.
- **Time**: 9.5 s for the last stretch.
