# S3469: what the lane runner holds beside its kept logs, before and after

Measured 2027-01-01, 12:05Z to 12:29Z. Read-only on the live runner, logs and repository.

## The verdict

**A ranking left 125 MB in the runner beside its kept logs, and leaves 66 MB now.** Three copies that no reader needed are gone. The kept
logs, 137 MB, are two thirds of what is left: S3569's. The live runner is not read yet with the change in it: S3570 reads it.

| after | live before, MB | live now | resident before (`RssAnon`) | resident now |
| --- | ---: | ---: | ---: | ---: |
| both logs read | 137 | 137 | 138 | 138 |
| one ranking, its thread alive | 262 | 203 | 277 | 219 |
| a pick beside it, its thread ended | 236 | 205 | 266 | 223 |
| the highest resident set (`VmHWM`) | | | 345 | 288 |

The row of the pick is the least sure: what a pick leaves differed between two runs of the same old code (236 and 257 MB live, the second with
the sampling allocator in it).

## The live runner before

`karo-gate lane --work --tier check`, built from aa0fc48fc9, which holds S1003, by `/proc/<pid>/status`: 374,480 kB of anonymous memory at
11:56Z, 349,316 at 11:57Z and 274,040 at 12:29Z; its highest resident set was 600,764 kB at 11:56Z and 337,712 kB at 12:29Z, each since its last
exec. It starts again at each new build of its tool, every 10 to 16 minutes that morning. So more than the probe's figure is held at times: what the
other sweeps hold (the tells, the builders' ends) was not run by the probe, since they start agents.

## What held it, before

Live bytes by the code that took them, sampled once every 128 KiB taken on a thread:

| holder | MB | now |
| --- | ---: | --- |
| the rows of the two logs | about 120 | the same, S3569 |
| a copy of the logs' lines that an idle hold is asked of (`handout/idle.rs`) | 25 | the kept rows themselves |
| the texts of the task files, read for their rulings (`features/rulings.rs`) | 18 | the rulings' rows alone |
| the task files as read (`features/task_file.rs`) | 20 | the same |
| a second copy of the ranking, in the thread that makes it for another (`policy/kept.rs`) | 11 | none |
| other texts of the spec root | 10 | the same |

## How

- The probe: a test of `lane_dispatch`, not kept, that turns on the kept logs and caps the arenas as a runner does, then over the live logs and the
  coordinator's tree reads both logs, makes a ranking by `policy::sweep::warm` and a pick by `picked::pick`, each on a thread of its own. After each
  it trims and reads `mallinfo2` (in use and mapped) and `/proc/self/status`. The pick found no task to start in every run.
- Before is aa0fc48fc9, after is S3469's code. Before was run twice, the same to 1 MB; after once.
- The holders: one more run of the old code under an allocator that keeps a backtrace for each 128 KiB taken and drops it as it is freed.
