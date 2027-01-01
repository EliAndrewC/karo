# What a sync-in and a push start once take-tip, state-sync and the merge drivers ask the named program (S3709, 2027-01-01)

`count.sh`, on the suite's own fixture: the scripts of 0c4d64384d4 and this task's, three times each, with one launcher and one kept build
(dbf71c3c0c) for both sides. It reads the fixture's log of its launcher's starts and bash's `time`. 22 cores; load 28 to 35 for the new, 35 to 42 for the old.

| | launches, old | launches, new | processor s, old | processor s, new |
|---|---|---|---|---|
| a sync-in that merges main | 3, 3, 3 | 1, 1, 1 | 1.78, 1.79, 1.94 | 1.31, 1.37, 1.38 |
| a sync-in over an uncommitted `tasks.md`, its take and the tasks driver | 6, 6, 6 | 1, 1, 1 | 2.61, 2.63, 2.66 | 2.20, 2.38, 2.06 |
| a push that merges main's `tasks.md` by its driver | 4, 4, 4 | 3, 3, 3 | 4.71, 5.01, 4.96 | 5.00, 5.25, 4.50 |

A sync-in is a quarter and a sixth cheaper. The push's one launch fewer does not show in its seconds. Its three: the first ask, `push-checks` and
the guard log's line, which 535 T18 left as launches. A plain sync-in's gain is part the launches and part that `take-tip.sh --owed` starts no Python in
a tree that holds nothing uncommitted.

**Should take.** A plain sync-in: 24 git calls at 5 ms, 1 launch at 0.15 s, 1 answer at 0.03 s: 0.3 processor seconds; 4.5 times above (6.1 before). The
rest, by a trace of one sync-in, is the fetch (0.16 s by the clock), the merge, the main checkout moved under its lock, and the shell's own small programs
(`dirname`, `stat`, `date`), none of these over 0.02 s.

**The suite.** `make suite-lines SUITE=sync-with-main`, once, one case after another: green, 163.5 s at a load of 40, of which 24 sync-ins 43.4 s and 13
pushes 37.1 s. S3437 read 244.3 s, 76 s and 72 s at 41 to 61: two loads, so no proof of the size of the gain. `times-new.tsv`: each case.
`state-sync`'s suite, whose own runs now ask one named program: 11.3, 14.3 and 15.3 processor seconds against 17.9, 21.3 and 16.0; by
`make builder-checks` 4.3 s alone on a calm machine, within its bar of 4.3 s, and 5.9 s before the suite asked so.

**A suite in a builder's tree** names a program too: `name_fresh_gate` hands the launcher one build for every command. The count above was 1 there as well.
`look.py <start>` prints the figures of this task's look.
