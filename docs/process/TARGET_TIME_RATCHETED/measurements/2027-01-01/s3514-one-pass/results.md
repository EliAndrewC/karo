# The whole-tree `check process-idents`, where its instructions went (2027-01-01, S3514)

Program: the kept build 3efb0b9a82 (optimized; has S3464, not S3492), over this tree, under callgrind: 8.83 G instructions
(`inclusive-old.txt`). `refs::naming` 2.28 G, of which 1.25 G is a set of names built 1,169,542 times, once for each line of each file
naming a decision, and 0.22 G is `rules::spans`, asked 76,393 times. `suite::calls` 0.80 G and `tested::tests_of` 2.38 G are from before
S3492, which parses each file once. Pattern compiles: 0.75 G in `measurement::check` (before S3492) and 0.33 G in the `looks` triggers' form.

**The change, counted by its code**: a set for each line (1,169,542) and a call of `rules::spans` for each name of a line (76,393) are gone,
replaced by one pass over each file; a search of a suite's line for each helper's name becomes one split of the line; a search of each
line of each cited file for `PROCESS:` becomes one search of the file. No work is added.

**Not timed**: no optimized build of the new code is made in a builder's tree. The later look (`../s3464-whole-tree/cpu.py`) reads it.
