# S3522: how many desk helpers pass their 30 minutes, and what the time went on

The question: how often does an ask come back to the session because its helper reached its bound, and was the helper still at work?

**Answer: 4 of the 53 helpers that ended on 2027-01-01 by 06:45Z, all four still at work.** In the six days before, 1 of 742 passed the bound and 2 died with no report.

Measured 2027-01-01, read-only, over `karo-lane/watchdog.jsonl` by `count.py` beside this file (`make look-script SCRIPT=<it> ARGS=2027-01-01T00:00:00Z`, and
again from 2026-12-26); those past the bound are the ones whose log was begun over 1780 s before their end.

- BACK 4 of 53: 02:41Z, 03:02Z, 03:14Z and 03:45Z. LOST and HANDED are 0, as nothing was handed on then.
- `waits.py`, over the four helpers' transcripts: 23 of 30, 29 of 34, 25 of 32 and 25 of 31 minutes passed in calls that took over 45 s (calls side by side counted once):
  moves, filings and look-ups on a machine short of memory, and some waits the helpers set themselves.
- Their last words name finished points: "F532.T41 has moved out as S3451", "two F535 moves done, now filing the new tasks".
