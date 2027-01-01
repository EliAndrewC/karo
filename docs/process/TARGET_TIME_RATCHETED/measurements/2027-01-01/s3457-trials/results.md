# Runs of a builder's own trial in `make pace` (S3457, 2027-01-01)

Method: `make pace SINCE= UNTIL=` over the two looks that named the trials, by develop's build and by this task's; and `trials.py`, which finds by a
reading of its own the runs by name that were built for a file no commit of `staging` held.

| look | tasks | figure, a task | before | after |
|---|---|---|---|---|
| 2026-12-31T22:24Z to 2027-01-01T02:24Z | 49 | `builds-without-an-edit` | 3.0, past its limit in 536 T01 | 0.3, in none |
| the same | 49 | `red-runs` | 2.8, past its limit in 536 T01 | 1.8, in none |
| the same | 49 | `trial-runs`, `trial-min` | not told | 2.7 and 2.8: 536 T01, 132 runs, 136.5 min |
| 2027-01-01T02:24Z to 06:24Z | 50 | `red-runs` | 1.8, past its limit in S3439 | 1.6, in none |
| the same | 50 | `trial-runs`, `trial-min` | not told | 0.2 and 0.4: S3439, 8 runs, 19.4 min |

`trials.py 2027-01-01T02:00:00Z 2027-01-01T07:00:00Z` before: UNCOUNTED 139, of them 131 of 536 T01, 4 of S3439, 3 of S3376, 1 of S3377; TOLD 0.
S3439's eight trial runs are four built for `sweep/probe.rs` and four more of the same words. S3376's runs named more tests than the thrown file's, and
S3377's named a test and not its module: `make pace` leaves both among the work, so UNCOUNTED is not expected at 0.

The same reading of all runs by name from 2026-12-30 on found one more task with trials, S3496, and no run of work that the rule takes for a trial.
