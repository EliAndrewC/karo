# S3439: a pick whose parts are kept, against one that reads them again

Read 2027-01-01 at a load of 60 to 75 at the start, so in processor seconds of one process (`/proc/self/stat`, children counted once ended), never clock
time. The probe ran the runner's own steps in an UNOPTIMIZED test build over a copy of the live records. One run a version: differences under about 0.2 are noise.

| step | before | after |
|---|---|---|
| nothing moved: the stopped builders | 1.0 to 1.4 | 0.2 to 0.3 |
| nothing moved: the pick from the kept ranking, by a new reading of the logs | 1.4 to 2.0 | 0.04 to 0.06, once 0.25 |
| `staging` moved: the open repairs | 0.5 to 0.6 | 0.5 to 0.7, made again |
| `staging` moved: the tasks held off | 0.7 to 1.3 | 0.8 to 0.9, made again |
| `staging` moved: the filed tasks ranked in | 3.4 and 3.9 | 1.8 to 2.6 |

- A pick with nothing moved: 2.4 to 3.4 before, some 0.25 to 0.35 after, once 0.55. About 0.1 s in the runner by S3377's ratio of 3 to 1 alone: a GUESS, no release build was timed.
- The first pick after `staging` moved: some 3.5 to 4.5 after, more than a second in the runner by that ratio. It goes on in S3496. The thread that makes the
  next ranking may have made the kept parts by then: not measured.
- The designated set made again once `staging` moved: 4 to 5, asked only where a stopped builder's tree is held for no repair. The copy had seven such
  trees because its registry is older than the processes read beside it. How often the live runner has one was not counted: S3497.
- After these runs the holds were given an end to the second, and the prints one helper: neither was timed again.

## The live runner before (`parts.py` and `gaps.py` of `2026-12-31/s3377-kept-ranking/`, from 2026-12-31T23:30Z, read 2027-01-01T05:40Z)

| | |
|---|---|
| places a task could start at | 59 |
| pass to tree taken | median 7 s, 90th percentile 44 s |
| place free to tree taken | median 18 s, 90th percentile 73 s |
| briefs refused a hundred starts | 0.0 |

The pass to the tree taken holds the pick, the brief and the wait for memory, so the pick is a small part of it.

## NOT measured

The live runner after the change: the `looks` trigger of S3439 reads it.
