# Copies of one test program, and the processes one run of tests holds (S3423)

Read 2026-12-31 in the evening, by the sampler's log (`copies.py`, all its kept samples) and by a sampler of `/proc` at work beside other builders' checks.

| what | reading |
|---|---|
| most copies of one test program at once, 2026-12-31T23:50Z to 2027-01-01T00:13Z | 458, `karo_gate_lane_`, at 00:10:11Z |
| the same over the 54,780 other samples kept | 24 |
| processes and threads a copy, in five samples of that chain | 3.5 to 3.9 |
| most processes and threads in one run's namespaces, about 25 minutes, sampled every 0.2 s | 242, of which 195 `git` |

So 512 is about twice the most seen in a sound run, and ends a chain at some 140 copies. Short peaks between two samples are not seen.

The bound counts a run alone: with about 700 tasks on the machine, a limit of 20 set inside `unshare -Urm` let ten processes start and refused the
next 25 with `Cannot fork`.
