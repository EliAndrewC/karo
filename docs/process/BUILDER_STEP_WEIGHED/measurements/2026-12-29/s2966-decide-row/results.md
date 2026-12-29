# What `make decide` saves builders, against what it takes (S2966, 2026-12-29)

<!-- PROCESS: BUILDER_STEP_WEIGHED.row_judged -->
**Answer.** It pays by its figures: some 475 minutes a day saved against 314.6 taken. It stays a builder's step.

| figure | value | from |
|---|---|---|
| plan reviews ruled BLOCKED while their builder waited | 60 in 2.375 days (2026-12-23T20Z to 12-26T05Z), of 175 verdicts waited for | `docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-26/s1856-verdict-wait/results.md` |
| what each costs without the bundle: a fresh builder's 21.9 minutes less its own builder's 3.1 | 18.8 minutes | the same |
| saved a day, 60 / 2.375 x 18.8 | 475 minutes | |
| the step, 2026-12-28, the last whole day: 1559 runs, 12.11 s a run | 314.6 minutes, 42.7 GB-min | `make builder-steps-cost DAY=2026-12-28` |
| the step, 2026-12-29, part of the day: 688 runs, 4.84 s a run | 55.5 minutes | `make builder-steps-cost DAY=2026-12-29` |

## Why it cannot go

The plan review is run while the builder builds (the GM, 2026-12-23, RN-243), only the builder can dispatch it, and this command makes what
it reads. After the hand-in the builder and its tree are gone.

## Limits

- The 60 count a block of the written answers alone, which changes nothing built (S2583): the minutes saved are the most they can be.
- A block found later is taken to cost what a fresh builder costs; none such has been timed (the same file, S1856).
- The row's 646.4 of 2026-12-26 would not pay by these figures; 314.6 does. S2789 has since made a run cheaper.
