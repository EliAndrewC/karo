# Messages that say a task goes first, held against the priority list (2027-01-01, S3688)

`make look-script SCRIPT=docs/process/BUILDER_SCHEDULING_POLICY/measurements/2027-01-01/s3688-named-first/named_first.py ARGS="<since> show"`, over the coordinating session's
transcript and `builder-pool.log`, which holds the list before each change since 2026-12-26T20:19Z.

| span (UTC) | messages read | say or were asked that a named task goes first | the list lacked it | claims naming no task | of those, the list gained no name in the turn | sentences of the GM's naming none |
|---|---|---|---|---|---|---|
| 2026-12-26T21:00 to 2027-01-01T19:00 | 1,089 | 33 | 6 | 8 | 6 | 17 |

**Caught, 17 of 17 past cases.**

- Twelve of 2026-12-22. The log holds no list of that day, but RN-239 records that it last changed at 10:12 AM Eastern and held none of the named work. Six say that 502 T44 is first in line
  (22:04, 22:53, 23:19, 23:33, 23:56, 00:09 UTC). Six name their work by words alone: the memory fix (17:27, 17:32, 17:44, 17:48) and the slow hooks (19:58, 20:34).
- Four of the table's six: S2117 and S2198, asked for by the GM; S2225 with three others, put on the list up to 9 minutes after the message; S2451, put on 2 minutes after.
- 2026-12-29T23:37:12, `I'm also moving both to the front of the line`: its `make prioritize` job had failed at 23:37:11 (`lane.jsonl`).

**Stopped, 3 of 37 sound messages**: 27 that name a listed task; the table's other two; one of 502 T64, which was marked `[blocking]`; and 7 by words alone. The three stopped are of the last
kind: 2026-12-29 00:28, 2026-12-30 06:50 and 2026-12-31 20:08. The table's other two pass: of S3179 (2026-12-31 03:19:48) a quiet job begun 11 seconds before was running `make prioritize` with its id, and
S3396 (2026-12-31 21:50:29) was still being filed, so `staging` did not hold it (inferred from the message, which says so). Two by words alone pass by a run under way: 2026-12-30 06:49 (its job ended
06:49:53) and 2026-12-31 19:49 (the list changed 19:49:11; that its job still ran is inferred from that, not read in a log).

**The GM's 17 sentences that name no task**: 12 are of the queue at large or ask about it, one wants a place later; the four that meant a task then (2026-12-28 01:34, 2026-12-29 04:03, 2026-12-31 19:49
and 21:50) were each listed in the turn or its filing.

**Read and left out of the patterns**: a first, wider form, any sentence with no id that says `goes first` or `at the front of the queue`, held 31 messages of the span, nearly all of them general (`Anything you
call out goes to the front of the queue`, `so the features go first`). The form kept asks for a thing of work in the singular or a verb of being there (`The memory fix goes first`).

**What it cannot say**: the lists of 2026-12-23 to 2026-12-26 are unknown. The script sees no job under way that was about to list a task, which the rule passes, so its count is at most too
high: S2225 and S2451 may be such.
