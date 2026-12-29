# What stands between a free place and its builder once S2641 landed (S2648, 2026-12-29)

**Figures.** measured 2026-12-29 (`split.py` beside this file and S2641's `places.py`, 2026-12-28T22:00Z to 2026-12-29T21:02Z, unless a line
says otherwise)

| part | median | 90% within |
|---|---|---|
| a pass's start to its first brief | 12 s | 24 s |
| a brief's start to its builder's launch | 9 s | 25 s |
| one brief's start to the next, in one pass | 11 s | 28 s |

`places.py` gives 62 s at the median for 211 places over the same hours; those hours hold places no task could fill, which it does not
tell apart. Of 126 trees filled again within 180 s, the median was 44.5 s: 10.5 s before the next pass began and 23 s from its start.

**The runner's thread, sampled.** The children and processor time of each of the runner's threads were read from `/proc` every 15 ms for 100 s
from 21:09Z. The thread that picks was at work without a pause (3.9 s of processor time in each 5 s), though the last pass logged had left
no place empty. In 80 s it asked git 282 times for `staging:specs` and 54 times for `staging`. The asks came in two runs of 11 s and 8 s ahead
of the ranking, which took about 7 s.

**Whose asks.** `policy::early::standing`, the tasks held off, reads each held task at `staging`. `handout::idle::stopped::stopped` asks it for
a stopped tree the session has answered, at each pick and again for what the walk is kept by, with no memo standing. So each held task's
read asked git afresh and made its text anew. Timed over the live repository in an unoptimized test build, two runs each, 17 tasks held off
and one tree stopped:

| | before | after |
|---|---|---|
| `standing` | 17.5 and 19.6 s, 447 and 464 git calls | 0.6 and 1.3 s, 5 and 9 |
| `stopped` | 19.8 and 22.6 s, 455 and 457 git calls | 4.2 and 6.0 s, 15 and 15 |

**The ranking and the brief.** `make builder-next` took 4.1 to 8.0 s by the clock; its 5.8 billion instructions (callgrind) are spread, the
largest part of the ranking alone being the parse of the logs, which the runner keeps in memory. One brief watched had 25 children in
3.8 s, none over 0.65 s. Neither has one large part to cut.

**Not measured**: the time after this change, which the runner takes up once promoted; and how many of a day's passes had an answered tree
standing, without which the two runs of asks do not happen.
