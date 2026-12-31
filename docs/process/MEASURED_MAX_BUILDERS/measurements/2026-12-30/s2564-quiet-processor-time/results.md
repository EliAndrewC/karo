What each step of a builder costs in processor time with 0 to 2 code builders at work (S2564), read on 2026-12-30 from the logs. Nothing was
compiled or timed anew. It fills the column that S2551 ([its results](../../2026-12-28/s2551-steps-by-load/results.md)) had to leave empty.

**The answer.** With 0 to 2 builders a compile hardly waits: 2 of the 136 one-crate builds of 2 s or more spent under a quarter of their time on the
processor. In the calm runs, those at a load under 8, such a build costs 3.25 processor seconds in 3.06 by the clock. The steps that stand far above what they
should take do so in processor time too, so that part is work and not waiting: process-idents 2.62 s against 0.40, a whole hand-in 6.75 against 2.70.

**Processor time is not free of the load.** The same steps cost more processor seconds at 17.5 W than at 25 W (process-idents 4.00 against 2.47, a
hand-in 19.5 against 10.5), and more with six builders than with two. The clock is one likely reason: with 0 to 2 builders it read 0.98 GHz
at 17.5 W and 1.68 at 25 W. The runs are not paired, so how much of it is the clock is not known.

- `python3 -I quiet_processor_time.py`, in place in a tree, prints every figure here; its output is `quiet_processor_time.txt`. 13 s.
- **Window**: 2026-12-28T17:13:11Z, when S2558 (a34df0b43b) landed on `develop`, to 2026-12-29T18:56Z, where the logs end (`develop` e9f002f221).
- **The first stretch alone is too short.** It is 17 minutes, 17:33Z to 17:50Z on 2026-12-28, at 25 W throughout, clock 1.85 GHz, load 8.7. It holds
  5 hand-ins and 9 runs of process-idents. So every stretch of the window is taken, 18 of over 2 minutes; the output says how many runs are the first's.
- **Quiet builders are not a quiet machine.** The middle load of those samples is 11.7, against 3.6 in S2551's quiet hours: promotions ran beside
  them. The column "calm" is the nearer to a quiet machine.

## Each step

Middle processor seconds of a run, the middle seconds by the clock of the same runs in brackets, then the number of runs. "Calm" is the part of the
quiet runs at a load under 8. Processor time above the clock's is several cores at once. "Should" is from `builder-steps.json`, much of it a guess there.

| step | quiet | calm | quiet, 25 W | quiet, 17.5 W | six builders | should |
|---|---|---|---|---|---|---|
| build of one crate, something compiled | 3.20 (2.95) 236 | 3.25 (3.06) 33 | - | - | 8.40 (11.7) 695 | - |
| build that compiled one unit alone | 4.26 (4.29) 55 | 3.45 (3.23) 14 | - | - | 8.28 (11.5) 370 | - |
| rust-test: build | 9.66 (7.79) 78 | 4.38 (3.68) 20 | 6.78 (6.82) 47 | 11.0 (9.38) 11 | 6.89 (8.78) 424 | - |
| builder-checks: tests | 3.35 (1.08) 85 | 0.92 (0.33) 23 | 4.25 (1.86) 44 | 3.78 (1.44) 12 | 4.12 (2.48) 810 | - |
| builder-checks: process-idents | 2.79 (1.21) 95 | 2.62 (0.90) 28 | 2.47 (1.16) 53 | 4.00 (1.54) 17 | 5.66 (3.18) 654 | 0.40 |
| builder-checks: pick of the tests | 1.37 (1.33) 39 | 0.80 (0.80) 10 | 1.29 (1.26) 17 | 2.97 (1.88) 10 | 1.92 (2.14) 402 | 0.36 |
| builder-checks: md-size | 0.16 (0.18) 95 | 0.12 (0.14) 28 | 0.16 (0.18) 54 | 0.24 (0.26) 17 | 0.24 (0.34) 641 | 0.07 |
| builder-checks: feature-sets | 0.05 (0.07) 23 | 0.05 (0.06) 13 | 0.05 (0.07) 10 | 0.11 (0.12) 6 | 0.13 (0.18) 204 | 0.10 |
| hand-in, whole, passed | 10.9 (9.65) 29 | 6.75 (4.89) 5 | 10.5 (9.51) 15 | 19.5 (15.0) 7 | 15.6 (18.2) 167 | 2.70 |
| hand-in: keep | 2.38 (2.17) 35 | 2.17 (1.70) 5 | 1.62 (1.47) 15 | 4.45 (4.88) 10 | 2.29 (2.37) 138 | 0.35 |
| hand-in: write | 1.87 (1.65) 36 | 1.17 (0.98) 6 | 1.54 (1.44) 19 | 2.64 (2.30) 8 | 3.27 (4.23) 186 | 0.36 |
| hand-in: tick | 1.50 (1.55) 37 | 1.07 (0.79) 6 | 1.48 (1.57) 18 | 2.45 (2.05) 7 | 2.71 (3.05) 180 | 0.30 |
| hand-in: apply | 0.68 (0.85) 32 | 0.57 (0.41) 6 | 0.65 (0.94) 18 | 1.11 (1.14) 7 | 1.52 (1.95) 194 | 0.24 |
| hand-in: first-pass | 0.54 (0.23) 32 | 0.42 (0.17) 6 | 0.53 (0.22) 19 | 0.75 (0.29) 7 | 0.86 (0.54) 162 | - |

The other steps, and the few runs with 11 to 13 builders, are in `quiet_processor_time.txt`.

## What waited

Counted: quiet runs of 2 s or more whose processor time was under a quarter of the clock's. Builds of `rust-test`: 1 of 56. Tests of `builder-checks`:
0 of 34. Whole hand-ins: 0 of 29. Pick of the tests: 2 of 14. The line is a GUESS, and a build on several cores can wait and still pass it.

`shared-build` cannot be judged so: its `cpu` is the cache server's own, 0.00 s in the middle quiet run of 10 to 12 s, and the compiler's seconds
stand on the `build` line.

## Limits

- The rows are of whatever work came: calm runs may be smaller jobs, so a column less another is not the load's part. S2551's pairs are for that.
  Here only 2 compiles of the same source ran both with 0 to 2 builders and with six, too few to tell.
- A hand-in's calm column is 5 or 6 runs. Take it as a first figure.
- 9 quiet lines of build, test or shared-build held no `cpu`, from trees on older code, and are left out.
- The limit columns take only runs that stood at one limit throughout; the processor is let past it for moments (over 30 W), which is not counted as another.
