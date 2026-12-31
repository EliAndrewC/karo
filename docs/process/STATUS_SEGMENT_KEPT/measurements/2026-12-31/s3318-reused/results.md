# What a making of the status line costs once the last answers are given again (S3318, 2026-12-31)

## Why: most makings find nothing moved

`moved.py`: of the spans of 15 s (a redraw's), those with a line of the lane's or the pool's log, or a move of `staging`, `develop` or
`origin/main`, that the queues are read from: 1,200 of 5,760 in 24 h (21 percent), 184 of 720 in the last 3 h (26 percent).

The landed build cb266d98d4 before the change, `valgrind --tool=callgrind`, one `lane segment`, nothing under way: 5.04 billion
instructions, of them `stage_queues` 1.79, the parse of the logs on threads 1.36, `active::count` 0.76 (`early::standing` 0.49), the queued
count 0.35, `recent::text` 0.22.

## Old against new, by turns

`count.sh`: each program on its own frozen copy of the state, the clock standing still, both unoptimized builds (the landed one of S3313
and this one). Middle of eight runs a side, load 18 to 38; processor seconds, and in brackets seconds in all.

| what moved before the making | old | new |
|---|---|---|
| nothing | 8.8 (7.7) | 3.2 (2.8) |
| a `priority` line in the pool's log | 13.7 (12.2) | 2.8 (2.5) |
| a `landed` line in the lane's log | 8.0 (6.9) | 10.0 (9.5) |

With nothing moved the slowest new run (4.0) is under the fastest old one (5.9). With a line the queues are read from, all is made again and
the new program is no faster: its middle is higher, the ranges overlap (old 6.5 to 10.5, new 7.3 to 11.7), and what it adds is the print
and three small files.

At a load of 36 to 71, before `early::standing` was kept as well, middle of six or seven: nothing moved 11.5 old and 5.6 new, a `priority`
line 18.1 and 5.1, a `landed` line 10.8 and 11.6.

A making with nothing moved, by `callgrind`, both unoptimized: 24.57 billion instructions old, 10.56 new, none in the parse of the
lane's log. The other two cases were not counted: the trials' time was used up. `kept_file::mark`, the
print's reading of both logs, is 1.7 percent; most of the rest is `promotion` and `validation` searching the log's last 4 MB (S3349).

## The line is the same

`same.sh`: on one frozen state, the line of the old program, of the new one with its kept answers, and of the new one with none were the
same in each of five states: at the start, again, `develop` moved to `staging`, moved back, and a hand-in more. The run was cut off before
its last two. The first comparison, of the two copies of `count.sh`, differed by one builder and one hand-in: the copies had been taken
moments apart, with a hand-in between them.

## On the machine itself

`making.sh`, five makings in a row at load 34: the landed optimized build 3.9 processor seconds, the middle. This tree's unoptimized
build beside it 13.2, with 3 of 5 giving the queues again: `queued-count` was being written by the running build in its old form in
between, so each side dropped the other's count. That ends once one build runs. The optimized new build is not timed: the `looks` trigger reads it.
