# Tasks with no rank started in the way of a feature ranked first (S3617, 2027-01-01)

**Figures.** measured 2027-01-01 15:20Z (`behind.py 2026-12-31T00:00:00Z` and `ends.py 2026-12-31T00:00:00Z`, over `builder-pool.log`,
`lane.jsonl` and the tasks' files; the features' forms and the GM's names are read as they stand now, though 535 to 538 were ranked first
only on 2027-01-01, so the replay says what the rule would have met, not what broke a rule of the time)

| reading | figure |
|---|---|
| tasks of features ranked first, started and handed in | 75 |
| of them, one or more unranked tasks that overlap were started once it could start or waited on begun work alone | 30 (40.0%) |
| unranked tasks that overlap a ranked one and started after it | 28 |
| lines of the lane's log that say a builder's place stood empty | 183, none for this rule, which did not stand |

**What it would have kept back**: 32 of the 373 unranked tasks started. Six of them were the last thing in the way of seven ranked ones, which took their trees
within 10 minutes (a GUESS) of their end. The other 26 were in the way of one that then waited on for something else.

**The most in one task's way**: 537 T06, ten standalone tasks one after another, 05:01Z to 13:03Z, before it started at 14:51Z. How much of that wait
each caused is not read: a ranked task may have waited for a place, or for another ranked one.

**Whether the ranked task starts first** (`ends.py`): 581 trees were held, a median 14 min each. Of 3,708 pairs at work at once, the one begun first ended
before the one started beside it in 49%. So a task kept back loses about one such stretch, and in half of the cases it would have been in
before the ranked one could start. Nothing at the pick tells which half.
