# What a ranking parses of the two logs, and what S3818 leaves out (2027-01-02)

**What was wrong in the task's own words.** A ranking did not parse the 86.5 MB whole: the lines its readers ask for were already found by a kept
index. It parsed about 23 MB (a sum over the asks of S3802's `callgrind` profile, at the sizes below): the kept lines were mostly old lines of
finished checks and settled tasks, which the lane's runner leaves out of its own rows, and the briefs were parsed for each asker.

Counted by a throwaway test in the queue crate over a copy of the live logs (lines, then bytes written out again):

| lines asked for | before | after |
|---|---|---|
| the lane's, for the ranking | 24,666, 11.6 MB | 14,435, 6.6 MB |
| the lane's moves, for the held trees | 8,684, 2.8 MB | 5,315, 1.4 MB |
| the pool's briefs and ends, for the same | 9,023, 1.6 MB | 3,135, 0.6 MB |
| the briefs alone, three asks of 1.4 MB | 8,220 each | none: they are the row above |
| the dispatches alone, 1.8 MB (by `grep`) | one ask | none: they are the moves above |

With the pool's hand-ins, 1.5 MB and as they were, that is about 23.4 MB before and 10.1 after: 57% less (an estimate, the asks counted in the profile
of the build before S3802). Parsing the ranking's lane lines took 50 to 80 ms of processor time before and 20 to 30 after, two warm runs each in the test build.

**The same answers.** From the two sets of rows, the 684 batches' states, the open repairs, and for each of the 10 held trees its end, its briefs and
whether the run list holds it, were equal.

**What it costs.** The old lines are told once for each of the three sets of lines, and again when the log has grown 2 MB: 0.34 processor seconds
with the first parse, in that test, for the largest.

Also gone: two reads of the whole lane's log to ask whether a builder's task was left over, 147 of the 7,436 million instructions; they are asked of the
kept index.

**Not shown yet: the whole command.** Tools not landed are never built optimized, and a tree that changed only libraries builds no command of its own. `kept-count`
beside this page has `develop`'s refresh count `lane_log::parsed` before and after: `make kept-counts T=S3818`. It counts that function and not
the run, since a count's first run may also tell the old lines, which later runs do not.
