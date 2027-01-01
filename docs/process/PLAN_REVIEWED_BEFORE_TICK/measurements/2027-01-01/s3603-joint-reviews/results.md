# BLOCKED reviews of several tasks at once, and the tasks their faults name (2027-01-01, S3603)

`python3 -I joint.py [<a day since>]`, over the records in the git common directory's `karo-plan-reviews`. A joint review is a BLOCKED review of
blocks that two tasks or more open. A task is let go where every fault names one of the tasks read and none names it.

| since | joint BLOCKED reviews | tasks they read | tasks held | tasks let go | reviews with a fault that names none of them |
|---|---|---|---|---|---|
| the start | 104 | 772 | 398 | 374 | 35 |
| 2026-12-25 | 14 | 67 | 57 | 10 | 8 |
| 2027-01-01 | 2 | 21 | 20 | 1 | 1 |

The one let go on 2027-01-01 is F535.T29, by the review the task was filed for. Its T27 and T28 are named by a fault each, and stay held.
How many of the tasks were small changes is not counted.
