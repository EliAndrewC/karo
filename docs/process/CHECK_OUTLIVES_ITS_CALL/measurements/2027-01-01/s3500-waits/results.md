# What the builders of 18 long tasks waited for (2027-01-01, S3500)

`python3 -I waits.py 2026-12-31T19:00:00Z 2027-01-01T05:42:00Z <the 18 tasks>`, from the builders' transcripts. It writes nothing. The 18 are those
of `karo-reports/long-tasks-2027-01-01.md`. A call's whole time counts, calls side by side each, so the sum is over the 219 min of that table,
which reads the pages of `make ttt` and holds a followed make under what it did.

| what was waited for | min | calls |
|---|---|---|
| its own timing, script or read | 190 | 112 |
| a cut `rust-test`, its check going on | 170 | 71 |
| a build of its own, most of them an optimized copy to time | 117 | 87 |
| a cut `builder-checks` | 112 | 47 |
| the plan review | 45 | 33 |
| a coverage run of its own | 36 | 20 |
| a cut `rust-recheck` | 33 | 12 |
| a cut `builder-done` | 13 | 15 |
| a cut `decide` | 2 | 5 |

**What following costs.** 150 makes were cut. 72 were asked again at the very next call: 6.9 min between the calls in all, the middle one 3 s. The others
had other work between. 10 were followed by another run. Before 9 of them the builder had edited files or ended the run, by the calls between. The tenth
(F538.T01, `rust-recheck STEP=cover`) ended green after its own history page was edited, and was asked once more by the rule `unread_edit_stops_no_run`; the
event log holds no second coverage build or run of its crates.

**So** nearly all these minutes are the compiles, tests and timings themselves. Closing every gap between a cut and its next ask would save 7 of them.

**The names.** The desk's step pages of S3276, F534.T12 and S2608, the same pages made by this tree's report:

| waits on the pages of the three tasks | before | after |
|---|---|---|
| with no name | 32 rows, 67.9 min | 1 row, 0.1 min |
| told as "waiting for an earlier command to end: ..." | 18 rows, 20.2 min | 21 rows, 24.5 min |

The rest are told in the builder's own words ("waiting for the timings of old and new"), which these two rows do not count.
