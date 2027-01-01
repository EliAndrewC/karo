# Tasks that wait on each other, and second briefs refused (S2747, 2027-01-01)

**Figures.** measured 2027-01-01 (`rounds.py 2026-12-26T00:00:00Z 2027-01-01T20:00:00Z`: the open tasks' `waits-on` at one commit of `staging` an hour, 160
commits; the lane's log for the second briefs)

| what | count |
|---|---|
| waits that stood, each pair of tasks once | 770 |
| rounds among them | 1: F532.T24 and F532.T64, from 2026-12-29T01:57Z |
| second briefs of a stopped task refused | 3 |
| of those, with no builder started by the runner within the hour | 1: 532 T24 |

The same search over all 477 commits of `staging` since 2026-12-25 that touch a `waits-on` finds the one round too. So the rule would have caught 1 of 1 and stopped none
of the other 769 waits.

**What it cannot say.** A wait written and taken out between two hours' commits is not among the 770. The runner's log does not say why a task was started later, by a hand
brief or otherwise.
