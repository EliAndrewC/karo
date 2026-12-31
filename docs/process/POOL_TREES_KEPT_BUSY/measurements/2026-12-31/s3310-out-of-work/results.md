# How often the work ran out, and how often the rule would say so (2026-12-31, S3310)

Read by `outs.sh <since>` from the lane's log, 2026-12-31 about 15:30Z. It counts a stretch where the runner logged every builder's place empty
with no task that could start.

| since | every place empty | over 10 minutes, untold | the rule: all | the rule: part |
|---|---|---|---|---|
| 2026-12-24 | 23 | 10 | 23 | 7 |
| 2026-12-31T04:52Z, the designation | 7 | 5 | 7 | 2 |

The 13 others lasted 10 minutes or less (a GUESS as a bound). The rule's columns are a replay: they leave out that promotion must be empty too, so
they are the most it could have said. A part said after each filling of the places would have come 12 times from 04:52Z to 15:25Z, counted by a filter over the
same lines.
