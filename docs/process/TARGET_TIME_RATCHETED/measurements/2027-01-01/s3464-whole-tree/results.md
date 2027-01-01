# The whole-tree `check process-idents`, before and after (2027-01-01, S3464)

**Before** (`callgrind-old/`, the kept build f5a066cfab, optimized, instructions of the program, not git's): 7.91 G. The task-id pattern asked over
every decision's own files (`refs::assemble` to `captures_iter`) was 1.99 G of it, 25%; `format::check` 13%; `tested::check` 11%.

**After**: ids are found from their marks, and two other patterns are asked only of lines holding their word. No optimized build of the
new code can be made in the builder's tree, so its instructions were not counted. A count of the two unoptimized builds was stopped after 17
minutes under valgrind.

**Old against new, unoptimized builds** (`pairs.py`, `pairs.txt`), three runs each by turns, load 40 to 50, own and child processor seconds:
old 43.26 41.98 36.81, new 39.47 38.12 38.85: medians 41.98 and 38.85. `make how-sure MATTERS=5% LESS=1`: CANNOT TELL (under four runs a side).
Same exit code and same words both builds.

**The later look** (`cpu.py`): before, with the kept build, process-idents 13.27 processor seconds against md-size 0.10, 135 times, load 34 to 51.
