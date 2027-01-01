# S2985: refusals outside the tree, a builder, and the commands behind them, measured 2027-01-01 at about 14:00 UTC

<!-- PROCESS: GUARD_FIRINGS_LOGGED.refusals_budgeted -->

**The budget of 0.1 a builder was not passed.** From 2026-12-28T20:28:03Z to the count, 106 refusals over 1,187 builders started: 0.089. Look 2 at S2621
read 0.42 because it divided by the 78 builders that `make builder-turns` put in its table, which are only the fix builders that have handed in.

`refusals.py <since>` prints the refusals, the builders started and the one over the other; `make look-script` runs it. A builder is a transcript
whose first message holds the marker of `make builder-brief`.

| day | refusals | builders started | a builder |
|---|---:|---:|---:|
| 2026-12-28, from 20:28 | 2 | 72 | 0.03 |
| 2026-12-29 | 36 | 322 | 0.11 |
| 2026-12-30 | 9 | 143 | 0.06 |
| 2026-12-31 | 40 | 371 | 0.11 |
| 2027-01-01, to 14:00 | 19 | 275 | 0.07 |

## What was refused

Replayed by S2621's `replay.rs.txt` (`../../2026-12-28/s2621-outside-tree-refusals/`) on the old code and on the new: 96 of the 106, the rest having no brief that could be read. The disk is read as it stands now, so
a directory made or gone since may count wrongly. The old code refuses 95 of them today. Each was read by its command, by one reader.

| of the 95 | |
|---|---:|
| needed: a place with no name of the task in it (`/tmp/x`, `/tmp/s2564.l`), shared state, another's tree | 63 |
| correct, passes now: `git apply --check` or `--stat` on another tree | 7 |
| correct, passes now: the programs the tools keep for a copy in the task's large scratch | 4 |
| correct, passes now: a `cd` to a directory that stands, after a `sed` or a `cp` | 3 |
| correct, still refused: a `cd` that may fail, which `\|\| exit 1` clears | 11 |
| correct, still refused: a word misread | 4 |
| not settled: what the command did could not be told from it | 3 |

About ten of the 63 name the task by its number alone (`/tmp/s2826-a`), a name the landing's sweep does not clear.
The last run of the replay came before the drive's folder of those programs was opened, so it counts 13 passing and not the 14 of this table.
