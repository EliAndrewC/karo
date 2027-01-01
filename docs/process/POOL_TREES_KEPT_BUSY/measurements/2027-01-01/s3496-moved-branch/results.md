# S3496: the first pick after `staging` moved, by the code before and after

Read 2027-01-01 at a load of 22 to 57, so in processor seconds of one process (`/proc/self/stat`, children counted once ended), never clock time. The probe ran the
runner's own steps, as S3439's did, in an OPTIMIZED test build (level 2) over a copy of the live records, with `staging` put at four real tips in turn. The old code
ran twice, the new five times; one run differs from the next by up to 0.5 in the whole pick.

Three of the four moves closed or filed a task; one moved no task. Each cell is the median over the runs and those three moves, the range beside it.

| step after a move that touched a task | before (2 runs) | after (5 runs) |
|---|---|---|
| the open repairs | 0.37 (0.25 to 0.45) | 0.17 (0.11 to 0.26) |
| the tasks held off | 0.31 (0.26 to 0.44) | 0.13 (0.09 to 0.21) |
| the ranking in | 0.85 (0.58 to 1.19) | 0.55 (0.45 to 0.97) |
| all three, added move by move | 1.41 (1.24 to 2.07) | 0.88 (0.65 to 1.44) |

- WHAT THE PARSING TOOK: `staging` holds 2,803 standalone task files, and the old code parsed each again at a move. The new code with that alone put back (2 runs) takes 1.35 (0.86 to 1.40) for
  all three, against 0.88: about 0.45, the largest part of the 0.53 saved. The other edits were not timed one by one.
- A move that touched no task, all three: 0.54 and 0.95 before, 0.19 to 0.32 after.
- Nothing moved: 0.01 to 0.03, before and after.
- THE ANSWERS ARE THE SAME: the whole print of the repairs, the holds and the ranking, its passed-over work with each reason, was compared byte for byte at each of the six
  readings of every run, old against new: no difference. 58 tasks offered, some 658 passed over, 10 held off, no open repair; so an open repair was not compared here, its tests alone hold that.
- Memory held by the process: after the first reading 395 MB before and 380 after; with no task moved 361 to 363 before and 373 to 381 after, 10 to 20 more; after a move that touched one 399 to 413 and 404 to 413.
- It is NOT as quick as a pick with nothing moved, which the task asks for: most of the rest is the ranking in, whose last steps go over every kept task. Filed as S3523.
- The first runs of the draft found two faults that its tests then caught: one task's own file was never read alone (the folder's name was compared with the key), and an empty commit name read as
  held once a branch moved. Both are mended, and every figure above is of the mended code.

## The live runner before (`parts.py` and `gaps.py` of `2026-12-31/s3377-kept-ranking/`, from 2026-12-31T23:30Z, read 2027-01-01T06:38Z)

| | |
|---|---|
| places a task could start at | 74 |
| pass to tree taken | median 4 s, 90th percentile 35 s |
| place free to tree taken | median 14 s, 90th percentile 68 s |
| briefs refused a hundred starts | 0.0 |

## NOT measured

- The live runner after the change: the `looks` trigger of S3496 reads it.
- A real hand-in writes the pool's and the lane's logs too; here they stood still, so a part kept by a log's size looks better than it is, before and after alike.
- Whether `sweep::warm` has made the parts first in the live runner.
