# A number against five classes, on time and tokens (S2451, 2026-12-31)

**The answer.** A number: the points of what a task is, plus its saving in proportion. It beats S2456's five classes on minutes and on tokens, and
critical bugs wait no longer. With measurements where the GM ruled them, ahead of savings, it loses more minutes than the classes in window 2. The weights are in `.settings/builder-policy.toml`.

Goal and bar: `goal2.md`, written before this replay ran. Method: S2456's replay (`replay2.py`), the same builder minutes given out in another order.

| | window 1, 12-25T22:00Z to 12-28T14:34Z | window 2, to 12-31T03:00Z |
|---|---|---|
| tasks, finished | 1,285, 784 | 1,169, 440 |
| that say minutes, tokens | 130, 0 | 32, 12 |

| order | minutes lost for 100 finished, 1 and 2 | tokens lost, points of a week, 2 | critical bugs' wait, middle and longest, 1 and 2 |
|---|---|---|---|
| what happened | 256, 90 | 1.13 | 296, 472; 232, 440 |
| the order before | 135, 40 | 1.73 | 122, 232; 232, 332 |
| five classes | 96, 27 | 2.45 | 6, 50; 11, 19 |
| the number, measurements at 150 or 250 (`built-1.txt`, `built-2.txt`, `meas.txt`) | 76, 18 | 0.64 | 6, 50; 11, 19 |
| **as built**, measurements at 350 (`meas.txt`) | 80, 45 | 0.70 | 6, 50; 11, 19 |
| the size alone (`number-1.txt`, `number-2.txt`) | 72, 14 | 0.59 | 301, 557; 431, 440 |

Against the five classes the 90% range of the number, measurements at 150, is -28 to -14% and -40 to -18% on minutes, and -81 to -63% on tokens.

- **Why S2456 left the size out and this does not.** There an exact size put a small saving behind the bugs. Here any saving has its 300 points first.
- **A percent of a week against minutes**: 100, 200 or 400 min/day to a percent gave the same result, so 200 is a choice (tokens above time) and no finding.
- **Points for a size**: at ten times the size taken, large savings passed critical bugs (middle wait 16, not 11).
- **Measurements** (`meas.py`). The GM, 2026-12-16: they are "the next priority down" after showstoppers and critical errors, "even in advance of other
  bug fixes or tooling tasks or process improvements". So 350, above savings. As built against the classes: -23 to -10% minutes in window 1, +49 to +82% in
  window 2, tokens -80 to -57%. Of the 27 minutes it loses beyond 250 in window 2, 18 are S2277's alone. Measurements wait 3 and 7 at the middle, at 250 6 and 10.5;
  savings 4 and 7.5, at 250 3 and 5. `meas.py` gives a task one kind's points, as the code does; `built.py` added a measurement's to its other kind's.
- **Age**: 0.5 to 5 points for 100 tasks lost as many minutes or more in both windows. Left at 0.

## What it does not do

- Tasks that are neither bug nor saving wait: 702 not started in window 2, 677 under the order before. All 17 theoretical bugs too, 2 before.
- **The token figure is thin**: 12 tasks, their percents read by hand from the filing (`PCT` in `number.py`), mostly the size of what the task works on and not
  what it saves. With half of them at a tenth: 0.34, against 1.17 and 0.50.
- What happened in window 2 was shaped by designated token work, so it is no fair rival there. Critical bugs before S2665 were told by a program that is often wrong.

## Again

`table.py` (its paths), then `WIN="<from> <to>" python3 number.py`, `weights.py`, `built.py`, `last.py`, `meas.py`, beside S2456's `sev.py`.
