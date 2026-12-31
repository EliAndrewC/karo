# F530.T20's figure `works`, read by hand (S2697, 2026-12-30)

**The figure**: fixes landed since F530.T20 (on `develop` 2026-12-27T18:10:16Z) of a fault that load brought out, called done with no reading
taken under that load; above 0 is a miss.

**Answer: a miss, at least 2.** A floor, not a full count.

| task | the fault and the load | what it was called done on | counted |
|---|---|---|---|
| S2305 | the hourly disk sweep reached no build folder on a busy machine (sweeps of 2026-12-28 04:29Z and 05:30Z) | tests; its report: `The new code was not timed on the real folder` | yes |
| S3051 | hooks stalled waiting for a disk busy with builds | directories opened and bytes read; its report: `The new guard has not been timed in use` | yes |
| S2949 | a test of `last-run.sh` red now and then on a busy machine | a bash built with a pause that forces the race (3 of 3 red before, 0 of 3 after), no run under load | no: by the rule's letter it is one, though the forced race shows more than load would |
| S2375 | a flow test red at a load of 105 | 32 of 32 green under load to a 1-minute peak of 62 | no: under load, short of that load |
| S1873 | a test failing by chance | 0 reds in 2,138 runs under load, 1 in 2,097 before | no: read under load |
| S2411 | a test failing by chance in promotion | 24 of 24 green under `make under-load`, load 17 to 22 | no: read under load |
| S3163 | hook tests red under load | 100 runs each under load, 4 red before, 0 after | no: read under load |

**How**: 925 reports under `<git common dir>/karo-reports/` changed since the landing (by file time, 2026-12-30). A word search of their task
titles and of their text for load, a flaky or racing test and a time-out gave 57 and 93. From those hits, by title and matching lines, the
likely fixes of a fault that load brought out were picked and their reports or plan sections read: the rows above and others that were no such
fault. A case named in other words, and a fix made by hand with no report, is not seen.

**What the two counted and the two beside them share**: each was a small change, which owes no question list, so question 3 of
`docs/process/question-lists/aim.md` was not put to it as a question (S2305 and S2949 hold an `Aims` line, neither names a reading under load),
and `docs/instructions/builder/fix.md`, which the card says asks it, holds no words about load (read 2026-12-30).
