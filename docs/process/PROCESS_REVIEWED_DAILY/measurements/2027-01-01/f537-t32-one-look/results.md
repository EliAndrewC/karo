# What the daily run's two calls for figures take, and what each reads (537 T32)

**Measured** 2027-01-01 over the hours of 537 T06's own figure, 2026-12-31T23:54:19Z to 2027-01-01T14:27:16Z (239 tasks), by bash's `time` at a load of 37 to 49 on 22 cores.

| what ran | build | clock | processor |
|---|---|---|---|
| the whole look, which each `JUDGE=` call made until now (`make pace SINCE= UNTIL=`) | develop's kept one, optimized | 66 s | 47 s |
| `JUDGE=review-promotion` before this, by 537 T06 | a builder's own, not optimized | 480 s | 343 s |
| `JUDGE=review-promotion` with the parts left out | a builder's own, not optimized | stopped after 226 s, not ended | 187 s by then |

So the 343 s that this task was filed on is a builder's unoptimized build. The daily run uses develop's, where two whole looks take some 94 processor seconds.

**Where the unoptimized run was**, by marks put into the look for one run and taken out: git, the logs, the compiles before and the power caps 11.2 processor seconds in all; then promotion's part, still running when it was stopped at 170 s. Which step of that part it was in is not shown.
One step there held each finished task of the hours and the day before against each change that reached `develop`: 503 tasks by some 447 commits, 225,000 comparisons. It now asks the index by task id that `make ttt` uses (534 T14).

**What each call leaves out now**: `review-tasks` the session's turns, the refusals, the repeats, promotion and the two test times; `review-promotion` those but promotion, and every task. Three of them are a `make` of their own, so six fewer a daily run.

**Not timed**: the calls after the change on an optimized build, since a task may spend ten minutes on trials. `look.py` reads it from the daily runs: the most seconds one took for its reports. The two runs before any `JUDGE=` took 67 and 57.
