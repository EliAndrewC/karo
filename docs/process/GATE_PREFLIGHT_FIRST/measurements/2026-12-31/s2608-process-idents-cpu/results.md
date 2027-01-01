# What the citation check costs a builder's run, before and after (2026-12-31, S2608)

**The figure of the look**: `make look-script SCRIPT=<this folder>/cpu.py ARGS=<from UTC>`, the median processor seconds of `check:process-idents`
over those of `check:md-size` in the same runs of `make builder-checks`. The day's medians before this work, from the event log:

| day (UTC) | runs | process-idents | md-size |
|---|---|---|---|
| 2026-12-28 | 675 | 3.90 | 0.20 |
| 2026-12-29 | 1,101 | 4.10 | 0.25 |
| 2026-12-30 | 345 | 0.97 | 0.15 |
| 2026-12-31 | 817 | 1.58 | 0.22 |
| 2027-01-01, to 01:45Z | 77 | 2.34 | 0.25 |

Nobody changed `md-size`, and its median moved by two thirds: the seconds alone do not tell the check from the machine.

**Old against new**: three landed changes laid uncommitted in a scratch copy, the tree's reading handed on as `make builder-checks` does; optimized
builds by turns, seven runs each, load 50 to 70, processors at about 0.5 to 1 GHz; own and child processor seconds. The old build is the running
one of commit 22e6ee12ec, the whole program; the new one is the part that holds the checks. Start-up is 0.04 s of either.

| change | old, median (runs) | new, median (runs) | `make how-sure MATTERS=5% LESS=1` |
|---|---|---|---|
| 76b5be2d7f, 41 files, guard suites among them | 4.64 (3.25 4.50 5.57 4.74 4.64 4.77 4.37) | 3.43 (2.36 3.43 3.67 4.05 3.25 3.28 3.66) | BETTER |
| 1a40a9a287, 17 files | 1.95 (1.83 2.00 1.96 2.03 1.78 1.87 1.95) | 1.50 (1.56 1.47 1.50 1.38 1.69 1.36 1.62) | BETTER |
| 97b73b0879, 7 files, stored lists | 3.88 (3.88 3.91 3.92 3.94 3.83 3.54 3.61) | 2.59 (3.14 2.78 2.59 2.84 2.54 2.47 2.52) | BETTER |

Words, exit code and written lists were the same for each change.

The whole-tree form, which no builder waits on, in two sets of three by turns: old 29.1 27.3 24.8 and 29.4 26.2 18.0, new 25.3 23.4 28.3 and
25.7 17.8 21.6: too scattered to tell. What is left of it is S3464.

**Where it went**, by callgrind on the old build: on the 17 files, of 0.96 G instructions, 18% the pattern of a refusal asked of every code line, 23%
the stored lists, read twice, 7% git's list of 20,531 files, asked four times. On the 41 files, after those were mended, of 2.8 G: 32% the
suites' cases, read once for each decision whose code they test, and 6% those test files looked up on the disk.

**Threads**: the old build held to 2, 4 or 8 processors, three runs each by turns, took 4.4 to 5.8 s, no fewer for fewer.
