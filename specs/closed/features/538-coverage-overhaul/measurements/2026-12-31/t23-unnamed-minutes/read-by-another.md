BLOCKED
**Figure.** Minutes of no kind inside the 13 runs: the record 11.6 (56.0 spanned, less 34.1, 9.6 and 0.6), made again in part. A script of my own over the step lines that bear a
run's id, in every events file, found the same 13 runs (12 that compiled or tested, and 3071394). For the 12, from first to last line: 52.8 minutes, 44.3 of them compiling, testing
or waiting, 3.0 on no line. The `make` start and end lines, which bear no run's id, I did not add up myself: with them `split.py` gives 56.0, 44.3 and 3.25, and its output is the
same as `split.txt`. The rows of the table add up to 11.6, and the five gaps after the coverage tests to 1.5. `unnamed.py` gives 19.2% and 5.2% as written; its longer period now
gives 13.3% and 3.8% over 1,013 runs, lines having been added since.
**Cases.** The first, the 7th and the last of the 13 in `split.txt`, each read line by line in the events.
- 1745531, `rust-test`, 03:00:24 to 03:01:42: one build (33.9 s) and one test run (8.8 s) of crate os. It is what it is called.
- 2782854, `rust-recheck`, 03:32:27 to 03:36:38: a coverage build (164.5 s) and the coverage tests of 5 crates, then 9.3 s on no line before `times-kept`. It is what it is called.
- 3353247, `builder-checks`, 04:02:42 to 04:03:41: two builds (26.8 s) and the checks' own steps, no test. It is what it is called.
**Conclusion.** The table, the kinds added and the percents follow. Two things do not.
1. "The whole machine stood nearly still, not this run alone" is contradicted by the sampler it rests on. From 03:45:50 to 03:48:15 `host_busy_us` rose by 21.5 cores' worth of the 22
   and `host_idle_us` by 0.5; `cpu_us` (the container) by 17.7 cores' worth. The 49 s before had 21.7 and 18.3, the whole trial 21.7 and 18.6. The machine did as much work as at any
   other time; only the sampler wrote late. In those 145 s some task waited for a processor in 98 s (`cpu_some_us`), and for memory in 14 s. What would be right: the machine was
   full, at about 0.55 GHz with a load of 76 in the middle, and these steps, which used little processor, were mostly waiting; a wait for a turn on a processor fits the figures, and is not shown for
   these steps. "What stopped the machine was not found" goes, since nothing stopped it. The same words stand in Aims 2 and 3 of `tasks/F538.T23.md`. It matters because a reader would look
   for a stall, where the figures point to too much running at once.
2. The guess at the 3.0 minutes not found rests on a figure that cannot be part of them. The 76 s "between its calls" are cut to each run's own first and last line (`mid` in `split.py`), so they are
   already inside the 56.0. The time before and after the runs is 164 s and 313 s in `split.txt`, 7.9 minutes and not about 3, most of it in a few calls. What would be right:
   the 3.0 are not traced, with no likely cause given, or those edges given as they are.

Notes, which do not block:
- "11.6 are found, and they are the small steps" is more than the table says: 7.2 are named steps, and 4.4 (3.25 on no line, 1.2 inside a holder) are placed in time but not named.
- That the 67.5 s were the reading of a crate's report is read from the code, not measured. The record says so; the comment on the new test in `tests/phases.rs` tells it as a fact.
- The 67.5 s run from 03:46:36.5 to 03:47:44.0, not 03:46:38 to 03:47:45.

**Mended.** `results.md` and the task's section say that the machine was full and slow, with the sampler's figures above, and no longer that it stood still or was stopped. The
3.0 minutes are told as not traced, with no cause given and the edges of 164 s and 313 s beside them. The three notes are taken too: 7.2 named and 4.4 placed, the gap's times, and the test's comment.
