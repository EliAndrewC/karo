# S1003: what the lane runner's kept logs take, before and after

Measured 2027-01-01, about 10:30Z to 10:46Z. Read-only on the live runner; the heap is of a probe over a copy of the live logs.

## The verdict

**The rows a runner keeps of its two logs take 143.9 MB of heap, where they took 226.5: 36% less.** The live runner is not read yet with
the change in it: S3570 reads it.

| kept log | before, MB | rows | after, MB | rows |
| --- | ---: | ---: | ---: | ---: |
| `lane.jsonl` (25.8 MB, since 2026-11-28) | 138.9 | 68,296 | 81.5 | 44,696 |
| `builder-pool.log` (57.2 MB) | 87.6 | 46,046 | 62.4 | 46,046 |

The hand-ins' lists set apart (0.7 MB) and the fold of the `done` lines (2.7 MB) are the same in both.

## The live runner before

`karo-gate lane --work --tier check`, up 7 h 41 min, built from 23f946e835, by `/proc/<pid>/status`: 256,324 kB of anonymous memory at one look and
509,016 kB at the next, some minutes later, its highest resident set 689,756 kB. So about 220 MB of it was the kept logs, and the rest
what a sweep holds for a while. That the copies `tier::lines` and `lane_only` make of their rows are part of it was read in the code, not measured.

## What took it, before

By event: `move` 35.4 MB, `run` 19.4, `owed` 18.3, `snapshot` 10.4, `moved` 10.0, `rebuilt` 8.4, `direct` 7.8, `knob` 6.9. By field, estimated from
the copy by malloc's sizes and not measured: a run list's `tasks` 12.6 MB over 822 lines, a direct route's `left` 7.3, a priority's `was` 16.8 and `joined` 10.2.

## How

- The probe: a program of its own outside the tree that calls `tail::enable`, reads each log through `tail::rows` and takes `mallinfo2`'s live
  bytes before and after; then clones each row and adds what each took to its event's.
- Before is the code of 23f946e835, after is S1003's, over the same copy. Two runs of the after gave the same figures.
