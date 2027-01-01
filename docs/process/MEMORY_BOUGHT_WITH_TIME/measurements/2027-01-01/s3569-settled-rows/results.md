# S3569: what the lane runner's kept logs take once the lines of settled work go

Measured 2027-01-01, about 11:55Z to 12:15Z, over one copy of the live logs (`lane.jsonl` 25.8 MB, `builder-pool.log` 57.3 MB). Read-only on
the live runner, which is not read with the change in it: S3570 reads it.

## The verdict

**The rows a runner keeps of its two logs take 96.4 MB of heap, where S1003 left 143.9: 33% less, and under the 100 wanted.**

| kept log | after S1003, MB | rows | settled lines gone, past a week | settled lines gone, past three days | and each task's last end kept | rows |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `lane.jsonl` | 81.5 | 44,696 | 75.3 | 60.8 | 63.9 | 34,951 |
| `builder-pool.log` | 62.4 | 46,046 | 38.0 | 32.5 | 32.5 | 18,866 |

The last column but one is what was built. A second run of it gave 61.8 MB for the lane's log: the heap is read beside other work of the test program.

## What still grows

By an estimate from the kept lines, at the week's cut: of the lines past the cut, hand-ins (`done`) take the most, then the runner's own `run`, `batch`,
`fixup` and `landed` lines, and the briefs of repairs. They are read whatever their age, so the kept rows still grow, more slowly than the logs.
How much a day was not measured.

## What it costs

The pass from a log's end took 0.39 s of 2.40 s for the lane's log and 0.20 s of 3.11 s for the pool's, in the test build, which is not optimized. It is
made where a log is read from its start: at a runner's start, and after each release before a long check.

## How

A test of the crate, not kept, called `tail::enable` and `tail::rows` on the copy and took `mallinfo2`'s live bytes before and after. The
figures of S1003 are those of its own probe, over a copy made an hour before.
