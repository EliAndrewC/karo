# S3795: the sizes of tasks whose landing was taken out, before and after (2027-01-02)

Method: `make task-time-turns-and-tokens SINCE=2026-12-26T00:00:00Z UNTIL=2027-01-02T07:00:00Z`, by the kept build 83e5c63fcf and by this
task's own (`KARO_GATE_OWN_BUILD=1`), the two tables compared row by row. 1,999 rows in each, all with a size in both.

- 29 rows differ. Their lines, tests with them, fall from 135,069 to 68,971.
- S1059 with S2134: 984 / 687 to 465 / 342, which is their two repairs by git's own count (374 / 226 and 91 / 116).
- S1610 with S2093: 1,103 / 804 to 1,228 / 866, the repair's own. Its subject, `S1610, S2093 repair r740: ...`, was read as naming no task for
  its comma, so that only the two landings taken out had been counted.
- S131: 128 / 7 to 33 / 0. Its first work was withdrawn by its reader, and the repair's own lines are what stands.
- The other 26 fall to between a half and seven tenths: the first landing's lines are gone.

Since 2026-12-26 the lane took out 31 landings, and 28 of them have another commit that names the task (`reverts.py`); since 2026-11-01, 238 and 210.
The search for the reverts is one `git log` over 54,761 commits: 0.96 s by the clock, 0.76 s of processor time.
