# What a `make builder-next` makes anew, and what S3802 keeps of it (2027-01-02)

The program profiled is S1002's own optimized build, which holds its changes, run on the live clone: `callgrind`, with callers and callees, one
run, the command's own process without its gits. 7,436 million instructions. Three runs by `/usr/bin/time` at a load of 29 to 38 on 22 cores took
4.0, 5.8 and 4.3 processor seconds, and it starts 49 gits, each of those tried alone under 0.01 s.

| part, by inclusive cost (the parts overlap) | million | asked | now |
|---|---|---|---|
| the designated set, `designated::set` | 1,493 | once | |
| of it, what 2,090 finished tasks waited on | 886 | | read back by the object it was read from |
| the spec texts, `Reads::preload_of` | 791 | twice | read back by the feature's stamp, but the standalone tasks' home, about 290 |
| the holds of stopped builders, `early::standing_in` | 647 | 5 times | once a ranking |
| the box lines of 34 features, `run::boxes_of` | 353 | 34 times | read back by the feature's stamp |
| the waits on nothing, `dead::dead_waits` | 398 | once | `staging` asked before the tree, whose names were listed 25 times |
| freeing the logs' lines and the memo as the command ends | 530 | once | left to the system |
| a directory asked whether it is the standalone tasks' home | 105 | 4,473 times | once a ranking |
| the standalone tasks put in order | 60 | twice | each key made once |

The key is no commit: `staging` took 1,470 in 24 hours, so nearly every command would find another.

**What was not taken.** The new build's count. Tools not landed are never built optimized (S3793), a run of the unoptimized build under `callgrind`
had not ended when the 10 minutes a task may wait on trials were used up, and the old code was not built unoptimized to set beside it. So the gain
is **not shown yet**. The cuts aim at about 2,300 of the 7,436 million (an estimate from the table, less what overlaps and what stays). `kept-count`
beside this page has `develop`'s refresh count the build before and the one after: `make kept-counts T=S3802`. That count's first run finds no kept
file of its own build and writes them, so it reads low.

**What was seen.** Old and new printed the same 114 lines in two pairs of runs, the first writing the kept files and the second reading them: 97
files, 9 MB.

**What is left.** The lane's and the pool's logs, 86.5 MB, parsed on threads beside: about 1,500 million. No commit fixes a log.
