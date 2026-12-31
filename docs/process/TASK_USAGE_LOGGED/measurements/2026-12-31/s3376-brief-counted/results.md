# What a task's time gains by its brief and its builder's start (S3376), read 2026-12-31 at 22:30Z

**How long they take.** `brief-and-start.py`: each builder's transcript, the pool's `brief` line before its first word, and the logged run of
`make builder-brief` around that line. Seconds at the 10th percentile, the middle, the 90th and the most.

| builders of | n | brief's line to first word | the run of the brief | its end to first word |
|---|---|---|---|---|
| 2026-12-30 | 141 | 3.1, 5.1, 10.7, 30.7 | 2.4, 3.9, 9.3, 14.2 (81 logged) | 0.3, 0.5, 1.0, 2.3 |
| 2026-12-31 | 330 | 4.1, 9.3, 22.0, 45.6 | 3.1, 8.0, 20.1, 43.0 (327 logged) | 0.4, 1.1, 2.8, 7.2 |

From 2026-12-24 to 29 no run of a brief is logged but 4, so the page tells its two steps as one there.

**The same two hours by the old program and the new.** `make ttt SINCE=2026-12-31T20:00:00Z UNTIL=2026-12-31T22:00:00Z`, minutes of one builder's place:

| | old | new |
|---|---|---|
| in all | 720 | 720 |
| at work | 705 | 711 |
| a place empty | 15 | 9 |
| - between two tasks | 12 | 7 |
| the 11 tasks finished | 638 | 645 |

Those 645 are 325 counted in the account, 44 of builders of documents and 276 from before 20:00Z: nothing is left over. F537.T04 gained most, 73 s: it was briefed
twice, 45.6 s and 26.8 s by the first table's way. `pages.py` over the new page: 0.0% of its 6 told builders lack what came before their first word.
