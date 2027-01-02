# Every number of waiting tasks on the line covered by named tasks (S3814)

Measured on 2027-01-02 with `make queued-unstartable` as it was and as changed.

| stretch | before | after |
|---|---|---|
| 2026-12-29T16:17:51Z to 2026-12-30T16:17:51Z | `NUMBER 59.8 WORK 190` | `NUMBER 59.8 WORK 190` |
| 2027-01-01T08:18:00Z to 2027-01-02T08:18:00Z | `NUMBER 0.0 WORK 548`, 986.0 minutes not known | the same |

Of the second stretch 946.7 minutes have no record: the log of the line began at 2027-01-02T00:04:41Z. It holds the other 493.3.

**The way through that the trier found**, by `altered.sh` here on a copy of the logs, the second stretch: each row given words with a second count.

| the words, `@` the number shown | before | after | not known after, minutes |
|---|---|---|---|
| `@ queued`, the hand-ins' `3 queued` beside it | 0.0 | 0.1 | 985.3 |
| `@ queued, 1 designated queued for a date` | 0.0 | 60.0, all 493.3 minutes bad | 946.7 |
| `promotion: 3 queued, 1 designated queued for a date` | 0.0 | 60.0, all 493.3 minutes bad | 946.7 |
| `@ queued, 1 more waits for a date` | 0.0 | 60.0, over the 1.1 minutes still known | 1438.9 |

The 0.1 is the log's first row, 0.8 minutes long, with 10 shown and no task named: a build from before the names made its count. Given words it
reads as a row of today, and without them it stays not known. It is the one row of the log whose tasks do not cover its number.

**What it takes**: `altered.sh`, five counts, took 120 seconds with the words read again at every moment and 123 with each row read once, in an
unoptimized build beside other work. So the reading of the words is no part of it that shows; where the 24 seconds a count go was not looked into.
