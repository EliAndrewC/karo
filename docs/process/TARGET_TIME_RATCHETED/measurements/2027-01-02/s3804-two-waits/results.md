# The wait to `develop`, without a problem and with one (S3804)

Taken on 2027-01-02 by the new code of `pace/promotion.rs` over the lane's own log and `staging`, before it landed. A change is "with a problem" where
a promotion that it waited through had a red check or a repair made for it, as `make promotion-report` tells it.

| hours (UTC) | mean of both, limit 15 until now | no problem, median (limit 5) | changes | a problem, median (limit 10) | changes |
|---|---|---|---|---|---|
| 2026-12-31, the day | 32.6 | 13.0 | 45 | 29.0 | 241 |
| 2027-01-01, the day | 24.4 | 10.8 | 210 | 25.8 | 402 |
| 2027-01-02, 02:00 to 06:00 | 2.0 | 1.4 | 68 | 4.0 | 2 |

Both days are past both limits, the last four hours past neither. The limits were not set from these.

The 40 looks kept last, from 2026-12-27T18:19Z on, read again in the same way, are in `looks.tsv`; 3 carried no change. Of the other 37 the old limit
misjudged 16: in 12 its mean stood within 15 while a kind was past its own limit, and in 4 it was past 15 while one of the two kinds was within its
own. In the 21 left, both readings agree. Past a limit by the old reading 18 looks, by the new 30 (no problem 17, a problem 28).

`waits.py` reads the lane's log apart from the code it judges. Over the three stretches' longest waits, which were given to it as rows:

```
WAITS-READ 52
WRONG-KIND 0
KINDS-NOT-ADDED-UP 0
CHANGES-TOLD-APART 968
```

Of the kept looks since 2027-01-02T00:00:00Z it reads none yet: no look of the old code tells the kinds apart.
