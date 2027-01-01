# The whole-tree `check process-idents`, each test file parsed once (2027-01-01, S3492)

Old: the kept build 56ac7fb270 (has S3464). New: an optimized build (profile `tool`) of the changed tree in a scratch copy. Load about 44.

**Processor seconds** (`../s3464-whole-tree/pairs.py`, `pairs.txt`), five runs each by turns over the same tree, own and child: medians 8.95
old and 7.80 new, ranges 7.31 to 10.73 and 6.47 to 9.88, which overlap. Same exit code and same words.

**Instructions** (callgrind), inclusive: `tested::tests_of` 1.97 G to 1.05 G, `measurement::check` 0.85 G to 0.43 G, `refs::naming` 2.27 G
both times. The old profile was taken before the tree was changed and the new one after, so their totals (7.78 G and 14.81 G) are of different
work and are not compared. An old-build profile of the changed tree was refused: the task's 10 minutes of timed trials were spent.
