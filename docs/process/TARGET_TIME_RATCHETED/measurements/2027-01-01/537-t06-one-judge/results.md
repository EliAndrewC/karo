# Two agents and one figure: what each part to be taken out had named (537 T06)

**Measured** 2027-01-01, over the 44 kept looks of 2026-12-26T16:38Z to 2027-01-01T14:24Z (`karo-lane/pace.jsonl`), by `python3 -I named.py` and `python3 -I cover.py`, and by `make step-times TEXT=1 DAYS=14` and `STEP=`.

| part | what it named | did `make step-times` name it | so |
|---|---|---|---|
| `crates-tests-slower` | one crate, `measure_time`, 4.5 to 64.1 s at the look of 2026-12-28T06:19Z: a true cause (S2308) | no flag: of its 44 runs that day 2 could be judged, and 5 are wanted | stays |
| `hook-suites-slower` | nothing yet, being a day old | it has all suites as one step, `check-tier:suite` | stays |
| `crate-times-usual` | 33 answers, none with a crate at fault: the load, the power cap, or one task by chance | the load a day, and a mark for the cap | goes |
| `steps_walked` | 146 askings | a flag on the same step or a part of it that day for 98 | goes |

Of the 48 askings without a flag, 12 named a task, 21 noted one, 11 were chance and 4 had no answer. Of the 12, 9 were faults of the walk itself (S2366, S2408, S2417, S2618), two were steps mended since (S2361, S2366), and one was no step: a search of every
transcript by the builder's own script, 173.5 s (S2471). `make ttt` tells such a call, so the daily checklist for tasks asks for it (T5).

**Its limits**: a flag on a step is matched by name, the walk's names put into those of step-times by rule; 2026-12-28 and 12-29 were days of heavy load, on which step-times judges few runs. `judges.py <time>` counts what the looks back at this task read.

**What the new command takes**, measured 2027-01-01 by bash's `time` at a load of some 36: `make pace SINCE=2026-12-31T23:54:19Z UNTIL=2027-01-01T14:27:16Z JUDGE=review-promotion`, 480 s by the clock, 343 processor seconds, on the tree's own build.
The kept looks of four hours took 32 and 43 on develop's. The daily run makes the same look twice, once for each checklist.
That build was not optimized: the same look took 47 processor seconds on develop's (537 T32, `docs/process/PROCESS_REVIEWED_DAILY/measurements/2027-01-01/f537-t32-one-look/results.md`).
