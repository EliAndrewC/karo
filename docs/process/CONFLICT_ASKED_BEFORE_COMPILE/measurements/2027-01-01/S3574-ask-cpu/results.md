# S3574: the processor work of one `meets-staging asks`

In `/karo/.worktrees/b7` on 2027-01-01, the tree dirty with this task's edits and one probe file, both builds `--profile tool` of the same
clean target by `make scratch-build`, counted by `counts.sh` (callgrind, one run a side, the git processes it starts not counted). Not
timed: the task's 10 minutes of trials were spent, at a load of 27 to 41 on 22 cores.

| | instructions | the answer |
|---|---|---|
| old (HEAD) | 4,316,366,967 | - |
| new | 3,145,765,319 | the same text |

1,171 million instructions gone, 27%. Where the old went, of the profile of the same code an hour before (3,921 million): the tick 76%;
within it the pool log's lines parsed from four places (`lane_log::parsed` 741 million), the plan's headings and `Built here:` lines
matched by pattern over megabytes, and the review record parsed and digested.

Three timed runs of the old optimized build, before the edits, at load 24 to 30: real 4.3, 3.8, 3.6 s; user 2.5, 2.8, 2.7 s; system 1.7,
1.6, 1.5 s. The 3.4 to 5.5 s of user time in the task was the build kept from `develop`, without S3567 and S3572.
