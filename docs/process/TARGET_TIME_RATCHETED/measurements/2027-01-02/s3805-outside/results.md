# The time outside the designated work, told as lost between two builders (S3805)

Taken on 2027-01-02 over the 53 tasks of the look of 2027-01-02T06:24Z, `make pace SINCE=2027-01-02T02:24:40Z UNTIL=2027-01-02T06:24:46Z`, once by
the code before the change and once by the tree's own build (`KARO_GATE_OWN_BUILD=1`). Minutes:

| what | lost before | lost after | held off before | held off after |
|---|---|---|---|---|
| a task, the mean | 190.2 | 46.1 | 484.5 | 628.7 |
| S2783 | 3403.3 | 560.9 | 838.9 | 3681.3 |
| S1640 | 3063.7 | 664.7 | 7390.6 | 9789.6 |
| S1642 | 3058.2 | 659.2 | 7393.2 | 9792.2 |
| 538 T31 | 509.1 | 509.1 | 0 | 0 |
| 536 T11 | 44.1 | 44.1 | 7.4 | 7.4 |

No other task's minutes moved. What is left is over the limit of 10 still, and by S3805's own account 442 minutes of each of the first three lay on a
hold set before settings were logged (S3764), and 338 of 538 T31's on a stop of the run; 171 more of its are S3751's.

`outside.py <since>` reads the kept looks, whose rows keep the figures of the code that made them. From 2027-01-02T06:00:00Z, before the landing:

```
OUTSIDE-AS-LOST 1
LAY-OUTSIDE 4
```

It counts a task as told lost only where fewer minutes are told as held off than lay outside, so it finds S2783 and not S1640 and S1642, which
were held off for other reasons too: a count of 0 proves less than the two runs above. A task in by a mark or a complaint it leaves out.
