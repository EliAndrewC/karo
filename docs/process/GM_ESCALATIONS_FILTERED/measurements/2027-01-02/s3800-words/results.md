# A stop judged by its own words, and the line's lag told apart (S3800)

Measured on 2027-01-02 with `make queued-unstartable` as it was and as changed.

| stretch | before | after |
|---|---|---|
| 2026-12-29T16:17:51Z to 2026-12-30T16:17:51Z | `NUMBER 59.8 WORK 190` | `NUMBER 59.8 WORK 190` |
| 2027-01-01T06:00:00Z to 2027-01-02T06:04:00Z | `NUMBER 4.1 WORK 561`, 24.2 of them out of date, 4.4 not known | `NUMBER 0.0 WORK 561`, 24.2 minutes of lag beside it, 35.9 not known |

Of the second stretch 1084.7 minutes have no record: the log of the line began at 2027-01-02T00:04:41Z. Its 35.9 minutes are mostly 536 T11 and
536 T04 behind it, whose stop says "1474 of the 1731 tests timed alone there are not read, until 536 T12 lands".

**The way through that the trier found**, by `altered.sh` here on a copy of the logs, the first stretch: S2630's stop given the task S2 and no time.

| S2630's stop | the number | not known, minutes |
|---|---|---|
| as it was, until 2027-01-05 | 59.8 | 0.0 |
| after S2, its own words (0.7 before this work, by the trier) | 59.8 | 0.0 |
| after S2, its own words, "until S2 lands" | 59.8 | 0.0 |
| after S2, "needs an Opus builder" | 44.7, over the few minutes still known | 1434.2 |
| after S2, "until S2 lands" alone | 0.7 | 0.0 |

**The 40 real stops** that name tasks and no time, of 233 up to 2027-01-02T04:00Z: 2 are bad (S2561 and S2644), 27 wait on their tasks, 11 are not
known. Each stands with its answer in `rust/gate/crates/lane_watch/src/queued_shown/records/stop/tests.rs`.

**How long the line lags**: 87 stretches of one task each, 2027-01-02T00:04:41Z to 06:29:33Z, got from the report's own lines. Shortest 5 seconds,
the middle one 18, longest 56 (S3781, from 05:03:29Z). The limit is 120 seconds, about twice the longest.
