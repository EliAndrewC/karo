# S3558: a pick that ranks in a moved task, and the tasks held off, with the pages that did not move not read again

Read 2027-01-01 at a load of 28 to 45. The probe ran the runner's own steps in an OPTIMIZED test build (level 2) over a copy of the live records, `staging` put at real tips in turn and a
line added to each log at each move, as a hand-in adds one. Before is `staging` at ad2bb1a46e8, which holds S3469's keeping of a revision's rulings; after is the same with this work.

## Counted: instructions, in millions, and calls to the C library (callgrind, six moves, each side in a copy of its own)

| move | pick, before | pick, after | the held tasks, before | after | reads, before | after | file statuses, before | after |
|---|---|---|---|---|---|---|---|---|
| 1, the first of the process | 8,470 | 7,894 | 959 | 466 | 33,915 | 34,315 | 50,791 | 57,528 |
| 2, a task ranked in | 757 | 460 | 202 | 175 | 7,484 | 1,847 | 5,796 | 6,205 |
| 3, nothing to rank in | 20 | 20 | 197 | 169 | 934 | 925 | 923 | 927 |
| 4, nothing to rank in | 24 | 21 | 260 | 169 | 957 | 954 | 974 | 926 |
| 5, a task ranked in | 942 | 646 | 203 | 170 | 8,038 | 2,310 | 5,850 | 6,272 |

- A pick that ranks a task in: 39% and 31% fewer instructions, and a quarter of the reads. Its file statuses rose by 7%: the coordinator's own rulings are kept by the sizes and times of their files.
- The held tasks: 13% to 35% fewer. The sixth move's counts were not written apart.

## Timed: three pairs in turn, sixteen moves, the first three left out

The processor's speed moved by 2.7 times between the runs, so the milliseconds alone tell nothing. Each step is set beside the open repairs of the same move, which this work leaves alone: its time divided by theirs, a run's median.

| step | before, the three runs | after, the three runs |
|---|---|---|
| a pick, the eight moves that ranked a task in | 9.7, 10.3, 9.3 | 8.2, 8.0, 7.8 |
| the held tasks, the same moves | 2.7, 2.6, 2.6 | 1.9, 2.2, 2.3 |
| for the reader: that pick in ms, its programs of git apart | 823, 820, 285 | 237, 624, 515 |

- No run after reaches one before, in either step: some 20% off the pick and 17% off the held tasks.
- THE ANSWERS ARE THE SAME byte for byte in all three pairs: the repairs, the holds, the work, all that is passed over with its reason, the owed and the offered repairs, after each of the sixteen moves.

## What the time was

One pick of an older move, instructions, the code of bf4f5d0279, before S3469: 1,039 million. The run list's boxes 13%, the rulings 20% (those of a revision are S3469's since), the holds' boxes 9.5%, the clone's crates 8.8%,
the light tasks' lines 7%; in the holds the pool's briefs and the lane's moves. The passes over the logs the filing folded in (`HandIns::new`, `ejected` of `repaired.rs`, `repairs_sent`) did not appear in it.

## NOT measured

- The live runner after the change: the `looks` trigger of S3558 reads its pass.
- The programs of git a pick starts, some 15 after a move (`GIT_TRACE2_EVENT`): S3579.
- Two earlier sets of pairs are left out: in one the sides overlapped, the other's old program may have been linked with the new code's crate, both being built in one folder.
