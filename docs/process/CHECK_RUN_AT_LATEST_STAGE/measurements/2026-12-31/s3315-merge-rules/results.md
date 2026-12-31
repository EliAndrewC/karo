# A new file with no merge rule: how often, and what the check costs (2026-12-31, S3315)

**The fault.** 6 new files or sets of files with no merge rule turned a promotion red in the 6 days from 2026-12-25 to 31, each in
`every_file_has_a_rule_or_a_reason`: check-4027, 4091, 4225, 4455, 5085 and 5089 (`grep` for the test's panic over
`.git/karo-lane/attempts/check-*.log`, attempts of one file taken as one). In 5089 it was the only red.

**What one costs.** The builder of the repair held its tree 10.6 minutes for check-5085 (r789, two other reds beside it) and 21.2 minutes for
check-5089 (r792, this red alone), from `take` to `done` in `.git/builder-pool.log`. The promotion of check-5089 took 36.8 minutes.

**The check over past commits** (`past.py`, the built check, `develop` since 2026-12-25): 426 commits added a file of a kind that no rule merges by
its name, each judged by the lists it held itself. It refuses 8 and passes 418. Six of the 8 are the six faults, by the file named:
83a24e984b, 028f44f8e6, e16c0b0b75, 2494ebcffc, fc00e6fc76 and 59a2797ddc. The other two, 1dd15bebfe (a folder moved whole) and
03db6dc49d (a sheet moved to a new program), had the same fault: files with no rule or reason in the lists of their own commit. 111 commits
hold no such lists and were not asked. The run started on 2026-12-23 was cut off by its time limit, so the replay starts at 2026-12-25.

**A run**, at a load of 40 to 77 on 22 cores: the git question asked of every run took 0.020 s by the clock and 0.008 processor seconds (20
runs). The check itself, started where that question names a file, took 0.074 s and 0.029 processor seconds (20 runs, the launcher left out).

**A day.** 2,280 runs of `make builder-checks` (the count of the row `last-run.sh before make`) at 0.020 s are 0.8 minutes. 426 commits in 6
days are 71 a day; at 4 runs each (a GUESS) and 0.12 s with the launcher (a GUESS), 0.6 minutes. Together 1.4 minutes a day, for one
fault a day at 10.6 builder minutes or more.
