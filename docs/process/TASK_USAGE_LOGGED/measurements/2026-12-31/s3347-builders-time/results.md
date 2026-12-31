# Where the builders' time went, 2026-12-31T09:00:00Z to 18:00:00Z (S3347)

Command: `make ttt SINCE=2026-12-31T09:00:00Z UNTIL=2026-12-31T18:00:00Z`, by the account at the head of its page (`report/ttt/places.rs`). In minutes of
one builder's place.

| | min |
|---|---|
| in all: the count in force, 6 but for 12 seconds at 5, times 540 minutes | 3240 |
| at work | 1601 |
| - on the tasks finished | 1240 |
| - on tasks not finished | 341 |
| - on tasks given up | 19 |
| a place empty | 1639 |
| - no task could start, the log not saying whether any was left | 1564 |
| - between two tasks, within 2 minutes | 34 |
| - longer, the runner having written nothing new | 19 |
| - a task overlapped one at work | 23 |
| in neither: repairs, which the runner starts beside the count | 172 |
| in neither: light builders | 9 |

**The totals found another way.** The page tells those tasks at 1254 min: 1240 above and 14 before 09:00Z. An hour
earlier it was 1155, 1141 and 14, with 100 on tasks handed in: a hand-in keeps its time as it reaches `develop`. The runner's own count of empty places, its
`run-places` lines added up over the same time, is 1585 min, 3% under: it counts a place as filled from the brief, this from the builder's first word.
The pool's log, by `ledger3.py` of the session, has builders at work for 1784 min; the transcripts 1773 (1601 and 172).

**Beside the session's sketch.** It had 1516 empty: it let a repair fill a place, where the runner starts one beside the count and still counts the place
empty (`outside` in the brief). It had 278 min "followed by a start within 2 minutes": every place empty at such a moment. Here only the place that is filled
counts, 34 min.

**By hour, empty of 360**: 09h 178, 10h 159, 11h 175, 12h 312, 13h 358, 14h 356, 15h 75, 16h 9, 17h 17.

**Left out**: nothing of the window. The 1564 min cannot be split: the line of that day does not say how many tasks waited. It does from S3347 on.

`runner-lines.py`: the runner's lines on empty places in an hour, 9.5 in that window's first ten hours.
