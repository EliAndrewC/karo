# The suite case rates at a 25 W cap (S3610, 2027-01-01)

**Command**: `bash ../../2026-12-31/535-t21-expected/rates.sh /ext/builds/l7r-tools/target/tool`, three times, 14:57:49Z to 14:58:41Z; output in `rates.txt`.
**Cap and speed**: `make sampler-report SINCE=2027-01-01T14:57:00Z UNTIL=2027-01-01T14:59:30Z`: limit 25.0 W in all 10 samples, speed 1.40 GHz at the mean; load 35 on 22 cores.

Each rate is the least of 21 rounds, processor seconds; copy (0.0071) and git (the read, as 535 T21 did) are not rounded up: a git add or commit takes 0.0072.

| rate | before (17.5 W, load 92) | now | measured |
|---|---|---|---|
| shell | 0.01 | 0.003 | 0.0026 |
| git | 0.01 | 0.004 | 0.0035 read, 0.0072 add or commit |
| copy | 0.03 | 0.007 | 0.0071 |
| program | 0.03 | 0.01 | 0.0042 guard, 0.0100 gate |
| make | 0.05 | 0.015 | 0.0138 |

The launcher, a GUESS of 0.05 that is left, read 0.059. Measured against measured the fall is 2.6 to 4.4 times; the speed's share is about 2.5, and that the lower load gave the rest is a guess. The copy row also names a repository's making, which was not timed (about 0.035 s by `read-by-another.md`).

`bash tests/hooks/expected-suites.sh sums`, over its 96 suites: 108.46 s before, 59.87 s now. `table`: 62 of 96 past their bar before, 72 now.
