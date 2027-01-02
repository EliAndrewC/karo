# Trial 6 (538 T10), its steps beside what each should take

Read 2027-01-02 00:1x UTC from `make ttt SINCE=2027-01-01T23:29:00Z UNTIL=2027-01-01T23:32:00Z` (page
`ttt.2027-01-01T232900Z-to-2027-01-01T233200Z`) and the `cover-build` Phase lines of tree b2 in `.git/karo-events`.
One builder, 23:03:59Z to 23:30:36Z, 26 min 41 s, 73 turns, 15.29 M tokens, 204 lines in 5 crates; 1.2 GHz at the mean.

| step | expected | taken |
|---|---|---|
| start and reading | 13 s | 1 min 58 s |
| writing | 52 s | about 2 min 40 s for the first version; 7 min 11 s of reading and writing code in all |
| coverage builds | 10 s | most of 9 min 45 s of compiling (17 compiles, 3 failed), 1 min 10 s waiting for a compile place |
| coverage runs | 1 | 15 |
| tests and checks | 33 s | about 3 min, 3 runs red at the end |
| hand-in | 3 s | 21 s |

## What the minutes were

- Compiling. The piece edits library code of `lane_facts`, `lane` and `rustc_base`, which 23 to 69 crates are built on, so the
  libraries above them are new and have no stored copy: `lane_base`'s first build took 75 s (22 units, 17 built) and
  `lane_snapshot`'s 3 min 41 s (19 units, 17 built, ending in a compile error). The estimate's 10 s did not count them; the piece
  was chosen for having much built on it.
- Runs: five crates, the lower ones clean first, each further run a mend of a compile error, a red test or a line left.
- The end: three red test runs (slow tests with no `// SLOW:`, a module's limit of real-git tests, a trigger's field); the
  first two are on the page.

## The mends of trial 5, in force here

T41: 30 of 41 units of the first build came from the shared cache. T42: `make builder-checks` first compiled nothing after coverage.
No context cap was met: one builder, where trials 4 and 5 needed two.

## The number of coverage runs, which the GM asked about (2027-01-01, 15:09Z and 15:29Z)

15 runs where 1 or 2 were hoped. The five crates stand on one another, so they run lowest first, each level with its own mends.
From the `cover-build` lines: the first build of each level came to about 390 s of the 570 s, and all the repeats together to about
180 s, some 3 of the 27 minutes. A validation fix-up over crates that stand on one another would meet the same. Judged not big;
a rollout piece that loses much more than this to repeats reopens it.
