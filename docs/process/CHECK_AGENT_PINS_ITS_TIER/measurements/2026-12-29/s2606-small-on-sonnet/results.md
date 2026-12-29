# Small changes to tooling on Sonnet: the trial by turns, read (S2606, 2026-12-29, 21:06Z)

`.settings/sheets/model-and-effort.md`, filled in. The tasks are those the lane's runner began from 2026-12-28T18:27Z, dealt to an arm by the first id's second
binary digit (S2596). From the root of a tree, `python3 docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-29/s2606-small-on-sonnet/arms.py read`
prints S2596's own figures and the same without `read` the comparisons below; both run its `read.py` on the live logs, which that script did not yet
open itself (S2952). Later runs hold more tasks.

**Verdict**: `builder-model` goes to `small-on-sonnet`. The price is plainly lower, and neither reds nor bugs are clearly more. It was read before
40 finished an arm, as the task allows where the price is plain. Two things are not settled, and S2951 reads both: bugs found late, since
no task has had its three days, and Sonnet at low effort, at which every small change now starts and of which only four tasks have finished.

## The seven questions

1. **Figures.** Price in fresh tokens, all a task's builders and reviews, a Sonnet token at half.

   | | Sonnet | the session's model |
   |---|---|---|
   | tasks begun, finished | 40, 37 | 28, 26 |
   | price, middle | 251 k | 661 k |
   | price, mean | 447 k | 958 k |
   | minutes from start to staging, middle | 14 (36 tasks) | 22 (22 tasks) |
   | a second builder | 0 of 40 | 4 of 28 |
   | put out of promotion for a red | 3, 8.1% | 0 |
   | named by a bug filed since | 6 | 2 |
   | of those, a bug of the task's own | 0 | 1 |

   The typical price is 51.8% lower, 95% range 28.7% to 67.2%; `make how-sure MATTERS=15%` on the 26 and 37 prices says BETTER. The minutes are 10.9% fewer, range
   42.8% fewer to 36.8% more: too few to tell, and not shown longer. Before the trial the halves stood 4.3% apart (S2596).
2. **What causes the trouble.** Size and place cannot be told from three reds. They fell in three places: a page a tool opens, `measure_where` and
   `rust/guard/builders`. Each is read below.
3. **Better words.** The two reds in tests came from a test outside the crates the builder ran, which the first tier leaves to promotion by
   design. No words of a brief were at fault, so none are changed.
4. **One thing changed.** No. Of the session's 26 finished, 24 ran at low effort, and of Sonnet's 37, 33 at medium. Against the 24 alone the price is 45.8% lower (range 20.4%
   to 62.7%), so the effort does not explain it. Sonnet went to low at 2026-12-29T16:19Z. The builders' count moved between 3 and 12 and the compiler
   places from 9 to 12, for both arms alike; they move the minutes and not the price.
5. **Ahead of its trial.** No; but Sonnet at low effort is, at the GM's word, and S2951 reads it.
6. **Repairs.** In neither arm, and not moved by this setting.
7. **Before.** S2591 moved plain measurements, S2864 the mechanical tasks, S2860 the mends of failing tests.

## Is it the price of like work?

Sonnet's tasks changed fewer lines, 182 at the middle against 338, by chance or because it writes less. So the price was read again at like sizes:

| compared | tasks | Sonnet's typical price | 95% range |
|---|---|---|---|
| tasks with one builder alone | 37, 22 | -41.3% | -59.3% to -14.5% |
| under 100 lines | 8, 5 | -43.7% | -65.7% to -14.6% |
| 100 to 399 lines | 22, 7 | -45.1% | -63.8% to -18.0% |
| 400 lines or more | 6, 10 | -42.2% | -69.3% to +8.1% |

The bounds of 100 and 400 lines were chosen by hand. The answer is the same in each, so no single dear task makes it; the largest size alone is too few to be sure of.

## The trouble, each case read

- **Reds, 3 of 37 on Sonnet.** S2531 (medium): it deleted a page that `develop`'s tool still opened by its path, so `builder-steps` failed: broken behavior, caught
  in time. S2787 (low): the code was right, and a test in `measure_usage`, a crate it did not run, held an old name. S2915 (low): a test that loads
  a script without its `main` met two unset names; what ships was not broken. By the sheet's bars: broken behavior 1 of 37, 2.7% against 1.7% before for both
  kinds of red together, inside the 2 of a hundred; reds in tests 2 of 37, 5.4%, against 0 in the other arm: at the bar of 5 of a hundred, by one task.
- **Is that more?** 3 of 37 against 0 of 26 comes by chance one time in five (Fisher's exact test, one-sided, p = 0.20). Against the 13 of 776 from before
  low effort p = 0.03, though those are not the same hours. So: not clearly more, and not shown to be equal.
- **Two of the three are among the four tasks at low effort**, against 1 of 33 at medium (p = 0.026). Four tasks settle nothing, and the comparison was picked
  after seeing it; but this is the first thing S2951 reads.
- **Bugs, 6 on Sonnet named.** None is a fault of the task's own. S2715 names S2531, S2614 and S2667 as cases of a slow compile that was there before.
  S2915 and S2940 read S2751's lines as an example. S2821 is an older fault that S2810's replay brought out. S2917 counts S2838's turns under a wrong heading.
- **Bugs, 2 on the session's model.** S2715 names S2612 in the same way. S2750 is S2717's aim not wholly reached, minor.

## What was counted and what was not

- **Left out**: 3 Sonnet tasks and 2 of the session's begun and not finished, whose prices are not whole. Reviews and work after a hand-in are in the price.
- **Can still change**: the bugs, up to 2027-01-01; a task finished late in the window has had an hour.
- **Largest**: 1,678 k on Sonnet, a tenth of its arm's 16.5 M; 2,946 k on the session's, 12% of its 24.9 M.
