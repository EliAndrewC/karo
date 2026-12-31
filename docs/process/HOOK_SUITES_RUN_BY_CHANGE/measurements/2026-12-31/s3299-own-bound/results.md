# S3299: a suite bounded by its own green times

2026-12-31. Method: `replay.py` over every `"step":"suite"` line of `.git/karo-events/` (77,427 runs, 76,810 green): a green run is
"killed" where it ran longer than max(floor, K x the slowest of the job's last N greens), at most 1200 s. Recorded times hold the
compiler waits the bound leaves out, so the counts are no lower than the bound would give.

- N=5 kills 14 to 191 of 50,884 green runs since 2026-12-01 (K 3 to 5): too few times kept. N=20, K=5: 7 at a 60 s floor, 5 at 120 s,
  2 at 180 s.
- Floor, at K=5 N=20, since 2026-12-01: 120 s kills 5 (two on 2026-12-30, at 125 and 126 s), 150 s 3 (174, 222, 438 s, the last
  on 2026-12-16), 180 s 2. Taken: 150 s, a hang told in two and a half minutes.
- `look.py 2026-12-01`: 5 suites killed at a bound, the longest 1201 s, 1 of them followed by a green run over half as long.
