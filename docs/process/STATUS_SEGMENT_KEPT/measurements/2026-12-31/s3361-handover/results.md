# How long a tree stands between two builders (2026-12-31, S3361)

`python3 -I handover.py <start>`, over the lane's log and the pool's log. The line keeps quiet for 300 s (`stopped::GRACE_S`).

| from | wait | n | median | p99 | longest | past 300 s |
|---|---|---|---|---|---|---|
| 2026-12-30 | a builder's stop to the runner's reading of it | 82 | 2 s | 2118 s | 2118 s | 3 (3.7 percent) |
| 2026-12-30 | a brief to its builder's start | 79 | 9 s | 42 s | 42 s | 0 |
| 2026-12-24 | a builder's stop to the runner's reading of it | 554 | 2 s | 7441 s | 11942 s | 129 (23.3 percent) |
| 2026-12-24 | a brief to its builder's start | 460 | 17 s | 1044 s | 8496 s | 5 (1.1 percent) |

Why the week's long waits are long was not looked into. The runner's lines carry the start of their sweep, so a wait can read a few seconds
short. The start is the first timed row of the builder's transcript, on its stop's line; a builder with no stop recorded is not counted.

S3353 in b2: stop 19:43:22Z, sweep 19:43:24Z, brief 19:43:30Z, the next builder's log 19:43:41Z.

Past cases, `python3 -I past.py 2026-12-29T00:00:00Z`: of 67 handovers in one hold the quiet covers 49 whole. The other 18 waited longer, and
once the quiet is over their trees are named as ended, not as dead. Of 684 run-list ends, 4 left
a held tree with no stop recorded (the rest had stopped, handed in or released it); the quiet leaves out none of the 4.
