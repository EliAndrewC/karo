# S3402: busy loops started by hand, and the shells that are none (2026-12-31)

- **The loops**, from the task's record (the transcripts of 536 T01's builder): 7 calls of one script from 19:13Z to 22:33Z, 14 to 36 loops
  each, some 135 minutes in all. 14 of them took some 9 of the 22 cores, two thirds of a core a loop. Each call held more than 4 loops for
  longer than a loop needs to be found, so the rule catches 7 of 7.
- **The honest shells**, by one look at `/proc` about 22:52Z, load 39.7, the 15 shells with the most processor time of their own: 46 s (a
  watch that had run for hours), 7, 5, 2, 1 and 1 s, the rest under 1 s. None meets 10 s at a tenth of a core: 0 of 15 stopped. One look, not
  a day's: a shell that does heavy work itself between looks is not in it.
- **From now on**: `count.sh <from>`, over the samples' `busy_loops`. The samples before this change do not hold it.
