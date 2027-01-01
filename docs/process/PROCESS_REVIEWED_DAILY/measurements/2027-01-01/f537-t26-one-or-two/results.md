# Large runs held to as many times the time of one or two crates (537 T26, 2027-01-01)

**Decides**: that an estimate for one or two crates is held to half the crates of a run, and to one such amount at the least.

**Counted**: the 14 days of logs to 2026-12-31 read twice from nothing by this task's build on two scratch repositories, which differ by the one entry of `amounts` in `.settings/step-times.json`. Slow runs are those of 2026-12-28 to 30 whose load could be taken out.

| | without the entry | with it |
|---|---|---|
| slow runs of `make:builder-checks`, of 3,490 | 91 | 48 |
| seconds they lost | 7,274 | 2,863 |
| slow runs of all steps | 2,498 | 2,455 |
| flags above, below, slower, tail | 70, 7, 13, 170 | the same steps |
| `FLIPPED` of `make step-times TEXT=1` | 4 | 4 |
| slow runs of the nine steps that the kept lines name within their estimate, by `look.py` from 2026-12-28 on | 8, of 33 | 0, of 26 |

No other step changed in those three days. The eight were all of `make:builder-checks`, of 4 to 59 crates: 139.8 s for 59, 78.0 s for 4.

**What this cannot say**: a run whose own line counts no crates. Of the 26 slow runs still named 13 are so: `look.py` passes over them and the program holds them to one amount. Three of `promotion-fix:run`, 224 to 321 s, were of 88 crates by other lines of their
runs. Filed as F537.T27.

**Took**: 161 and 171 s for 14 days, 146 and 150 s of processor time; a day's own call reads one day.

**Again**: `make step-times TEXT=1` in a scratch repository whose `.git/karo-events` is a link to the logs, once without the entry; then `compare.py` of `2026-12-31/f537-t18-real-work/`, and `look.py 2026-12-27 <the kept days>`.
