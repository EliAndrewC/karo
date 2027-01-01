# A slow new test refused at 10 and 100 ms (536 T02, measured 2027-01-01)

**The finding.** At the real `make rust-test`, at a load of 40 to 61, every form was judged as it should be. In T01's 21 loaded runs, read against the new bars, both slow tests are refused in each, and none of 40 fast
ones. The timing takes builders about 104 minutes a day, 49 of them under
`make builder-checks` (GUESS from the parts below).

**The forms** (`trial.sh`, one run each, `forms.txt`): 41 fast tests beside one of 0.15 s and one of 0.03 s, by T01's least time of a loop.

| what stands above the two | the one of 0.15 s | the one of 0.03 s | the run |
|---|---|---|---|
| nothing | refused at 100 ms (read 0.120 s) | refused at 10 ms (read 0.021 s) | red |
| a reason above each | refused, the reason passing it only under 100 ms | passed | red |
| the checklist above the first, a reason above the second | passed, not timed | passed | green |
| the checklist with a yes to line 1 | refused, line 1 named | passed | red |
| a test that sleeps 40 s, nothing above it | ended at 1 s as calm time, not run again, refused | - | red |

No fast test was refused in any of the five.

**Under load** (T01's `f536-t01-calm-time/runs.txt`, 21 runs at a load of 42 to 64; the timing is unchanged since). The tests of 0.65 and 0.20 s were told of at 100 ms or more, for sure, in all 21:
caught 42 of 42. The 40 fast tests were past no bar for sure in any: stopped 0 of 840.

**What it saves.** `seen.py`: of the 122 tests of 100 ms or more that three days added, 64 stood among the three slowest of their crate in 297 of builders' runs in 15.2 hours, 500 seconds of tests.
That is 6.5 seconds a day for each of the 122. Standing for 30 days (GUESS) one costs builders 3.2 minutes. Left out: a slow test that three slower ones of its crate hide, coverage, and promotion.

**What it takes.** `told.py`: builders were told of 690 tests in 17.4 hours, 952 a day, 324 of the 690 new and the rest changed or in doubt. Each read 1.6 s under load at the mean and is timed up to three times.
The loops and the program's start add up to 0.6 s a timing: 31, 28, 16 and 22 seconds of the log's `slow-alone` for some 45 timings in the trial, 8 to 14 of them processor seconds. So 952 x 3 x 2.2 s is 105 minutes at
most for these. Tests that one timing passed are not counted. All but the changes of this task was paid since 536 T01.

**By command.** `split.py`, the event log of 2027-01-01 to 17:46 UTC: 95 runs of `make builder-checks` were told of 116 such tests and 112 of `make rust-test` of 133. So 47% of the 104 minutes, 49, and 46% of the
377 runs a day (952 tests at 2.5 a run), 173, are of `make builder-checks`, which the step's row states; the rest is in the row of `make rust-test`.

**The 122 overstate**: each was read once, at a load of 28. What it saves does not move with that count, since it is the 500 seconds divided over them.

**Not covered**: a calm machine, which there was none of: the load stood at 40 or more. SC-002 asks that the two slow tests be refused there every time; the ratio can only be nearer 1 there. A test only moved, or unchanged, is
tried by `a_test_is_the_change_s_by_its_own_lines_and_only_a_new_one_is_refused` and not at the real command. What a builder spends on making a refused test fast is not measured.

- `trial.sh <runs> <form>...` makes the runs. `refused.py [<since>]` is what a look reads: the tests refused, and how many stand signed or with a reason.
- `seen.py` and `told.py` count what it saves and what it takes; `split.py` parts the latter by command.
