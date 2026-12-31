# The bar of a guard's suite, weighed, and what the builder's run of it costs (535 T07)

Measured 2026-12-31 on 22 cores at a load of 28 to 77, from the event log, the lane's log and the builder pool's log.

## The bar of 20 s (a GUESS)

`weigh.py 2026-12-28`: 93 suites, 6,372 green runs, 208 red.

| | from 2026-12-28 | 2026-12-31 alone |
|---|---|---|
| suites past the bar by their middle run | 32 | 48 |
| suites past it by their fastest run | 13 | 15 |
| green runs past the bar | 2,889 of 6,372 | 1,957 of 3,639 |
| of them, of a suite that also ran within it | 1,760 (61%) | 1,265 (65%) |

So a single run beside others names a suite for the machine's load in about three cases of five. The bar is judged by a run alone, divided by how much
slower than when calm the machine is; the first run's time is divided so too, and only one still past the bar is run again. The 13 past it by their fastest run are the `standing` lines of `tests/hooks/slow-suites.txt`. The fastest run of 3 days is itself not of a calm machine.

## Reds the builder's run would have met first

`faults.py 2026-12-30T17:40:00Z`, to 18:48Z on 2026-12-31: 114 promotion runs held 41 reds of a suite (a suite once a promotion). 12 were of a suite whose own files, guard's script
or guard's own module the promotion had changed, in 8 promotions: 7.0 of 100 runs. The other 29 came through shared code, which owes no run here. Whether each of the 12 would be
red in its builder's tree too was not tried. In 4 of the 8 (check-5084, 5104, 5107, 5108) another suite was red as well, so the repair would have been needed all the same: the step could have spared 4.

`owed.py`, the same time: 21 repairs of a red promotion were handed in, 15.2 minutes from brief to hand-in on the average, 11.9 at the middle. 4 repairs in 1.05 days at 15.2 minutes: 58 minutes a day, at most.

## What the step costs

`owed.py`: of 1,339 commits on staging in 1.06 days, 90 owed a suite. At each suite's middle time in the log, 4 at once, their builders would have waited 54 minutes for the first runs, 51 a day, each content run
once. The middle commit 0.4 minutes, the longest 2.4.

- **Lone runs** come on top. Were each time past the bar run again, load and all, they would be 56 minutes more. With the load taken out of the first run they are few: by each suite's fastest run, none; that is a floor.
- With `scripts/gates/karo-gate.sh` owing its suites too, first and lone runs were 190 minutes, 102 of them for that file (11 commits, 24 shards each). 28 other suites name it: it is shared, and owes none.
  `scripts/hooks/karo-guard.sh` owes its one suite: 5 commits, 6 minutes of first runs.
- Not in it: a suite run again after an edit of its own files, and the build of a guard whose Rust changed.
- Dividing a time by the machine's load also shortens what a suite spends in sleeps and waits, which load does not stretch, so on a busy machine a suite slow by its sleeps can pass (the plan review of 535 T07). T08 weighs it before it refuses anything.
- Two real runs, before the first run's load was taken out: `makefile-layout` three times, 192 s waited; `guard-log` twice, 102 s waited and 98 processor seconds.

So 51 minutes a day against 58 at most: on reds alone the step does no better than break even, and runs repeated after an edit can make it cost more than it spares. What the step is for, a slow suite named while its
author is at work, is in neither figure, and has to carry it. `step.py <start>` prints what builders really wait for it, and 535 T08 weighs the step on that before it refuses anything.
