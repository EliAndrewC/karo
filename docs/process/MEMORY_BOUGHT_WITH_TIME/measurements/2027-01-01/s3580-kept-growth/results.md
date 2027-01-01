# S3580: how fast the lines a runner keeps grow, and what they take with more of them let go

Measured 2027-01-01, about 12:35Z to 12:50Z, over one copy of the live logs, cut back to what each held at the end of earlier days. The live
runner was not read with the change in it: S3570 reads it.

## The verdict

**The lines kept from before the cut grew by 4.3 MB of heap a day. The change takes 0.9 of that away now and about 0.25 more once the log holds
eight days of `test-again` lines, so some 3.2 MB a day still stay. The rows kept today take 86.7 MB, where they took 94.4.**

| logs as of the end of | kept before, MB | kept after, MB | less |
| --- | ---: | ---: | ---: |
| 2026-12-26 | 74.3 | 71.6 | 2.8 |
| 2026-12-29 | 87.3 | 82.3 | 5.0 |
| 2027-01-01 (12:31Z) | 94.4 | 86.7 | 7.7 |

Both logs together. The lines older than the cut took 44.7 MB on the 26th and 68.7 on the 1st, 5.52 days of cut apart.

## What grows, and what does not

The task supposed that old batches, runs and landed lines grow. The batches, the landed lines and the runs of no tier did not grow at all in those
days: 684, 682 and 1,052 lines on both, 6.5 MB for good. What grew, MB a day, before the change:

| line | MB a day | now |
| --- | ---: | --- |
| hand-ins (`done`) | 0.69 | stay |
| `run-ended` moves | 0.47 | stay: a task's last end, and those of a task that ended owing something |
| `run-dispatch` moves | 0.40 | stay: of tasks that ended owing something, were started again after a review, or were held off |
| `owed` lines of those | 0.32 | stay |
| `test-again` | 0.25 | go past eight days |
| `hand-in-conflict` | 0.25 | go |
| `run-places` moves | 0.20 | all but the last go |
| promotion's red `run` | 0.19 | stay |
| `priority` | 0.12 | go |
| `promoted` | 0.11 | all but the last go |
| `recheck` | 0.11 | the green ones go |
| `brief` of a light builder | 0.11 | as before |
| `builder-ended` | 0.11 | go with their hold |
| moots | 0.01 | stay |

## How

- A test of the crate, not kept, called `tail::enable` and `tail::rows` on each cut copy and took `mallinfo2`'s live bytes before and after, one run
  each. By kind: each old row copied and the copies held, so that no freed piece is counted twice. One program run, so a figure may be some tenths of a MB off.
- The growth after is the growth before, less what the change saves at the two ends (2.8 and 7.7 MB). That of `test-again` is its growth before the change: the
  copy holds none eight days old.
- Who reads each kind: `git grep` of its name over `rust/`, 2027-01-01. `hand-in-conflict`, `priority` and `memory-refused` are read by reports alone, in processes of their own.
