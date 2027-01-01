# Where the time of lane_watch's tests went (F538.T18, 2026-12-31)

**One test held nearly all of it**: `wake::seen::tests::a_poll_on_a_long_log_reads_what_was_added_and_keeps_little`. In two whole runs of the coverage
build it took 13.4 of 13.8 s and 11.9 of 12.1 s; the other 378 tests, side by side, were done within that.

**Why**: its log was 600 rounds, over 19,000 lines. `needed` goes through the lines kept at every 256 added, and this log keeps some ten a round, so
the work grew with the square of the rounds. The live log does not do this: of its 67,444 lines about 565 are of the kinds always kept (a count by hand of those kinds).

| reading, before and after the log went from 600 rounds to 60 | before | after |
|---|---|---|
| the whole test program of the coverage build, started directly, s (load 67 to 70; 52) | 13.8, 12.2 | 1.4, 1.4, 1.3 |
| the same, processor s | 18.5, 17.1 | 6.8, 7.1, 6.7 |
| `make rust-recheck STEP=cover`, tests alone, s (load 46; 47) | 11.8 | 6.1 |
| the same with its report, processor s | 18.4 | 8.1 |
| the test alone, load taken out, s (`make test-times`; the builder's run) | 3.709 | 0.076 |

The make command's 6.1 s is one reading, and more than the direct runs of the same program; what the difference is was not looked into. Started directly, one test
of the 379 failed in every run, `a_dead_line_that_cannot_be_written_is_an_error`, since the namespace used there lets a read-only file be written; it passes under `make`.

**What the test catches is kept**, each fault put into `seen.rs` and taken out again: with no line dropped it is red at `1925 kept`, with the log read anew at each poll at
`145790 of 145370`. The lines that no test reaches are the same before and after.

**Why F538.T15's two readings differ** (`runs.tsv`, by `runs.py`): in good part the processor's clock. The slow one (29.0 s, 41.8 processor s with the report) ran at a mean of 0.60 GHz,
held down at 80 C; the quick one (12.6 s, 14.3) at 0.99. That is a factor of 1.65 of the 2.9 between their processor seconds. The rest is not explained: the clock is a mean over
all cores, and this was one thread on one of them. Each run's time was that one test's, so nothing evened the clock out. A copy of the test program starting itself
(S3423) is not the cause: no test of this crate did so at T15's commit, by its code.

**Left**: three tests over 0.1 s alone (`test-times-before.txt`): 0.140, 0.112 and 0.101 s. They run beside the others and hold none of the 1.4 s by themselves. The 0.112 is on the kept-slow list (491 T64); the other two are F538.T25.
