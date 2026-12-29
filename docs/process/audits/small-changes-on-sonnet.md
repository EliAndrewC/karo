---
kind: adopted
title: small changes to tooling built on Sonnet, after a trial by turns against the session's model
for: whether a small change to tooling is built as well, and for less, on Sonnet - the setting builder-model's value small-on-sonnet (small-by-turns for the trial), read at each start and resume of a run-list builder by rust/gate/crates/lane_dispatch/src/dispatch/model.rs (S2596)
measured: 2026-12-29
measurement: docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-29/s2606-small-on-sonnet/results.md - 37 finished tasks on Sonnet against 26 on the session's model: the typical price 51.8% lower, 95% range 28.7% to 67.2%, and lower at like sizes; reds 3 against 0, bugs of the task's own 0 against 1, minutes to staging not longer; before the trial the halves stood 4.3% apart (docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2596-small-by-turns/results.md)
command: python3 docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-29/s2606-small-on-sonnet/arms.py
falsifier: a finished task's price on Sonnet no lower, or plainly more of its tasks put out of promotion for a red or mended by a later bugfix, or its builders plainly longer from start to staging
threshold: a middle price above 661 k over ten tasks or more, the middle on the session's model in the trial; or reds and bugs of the task's own past 15 of a hundred over 25 or more
cost: what Sonnet builds worse before S2951 reads it, and a second builder where it stops
last-audited: never
cadence-days: 30
covers: builder-model
---

Builders are 68% of a day's price and small changes near half of theirs (S2596's line), and Sonnet costs half as much a token. The GM, 2026-12-28:
"identify ... categories of things and sub-agents and types of builders that could work on Sonnet, and then we can give that a try while
establishing the measurements that we will be able to use to know whether that is working or not". To put them back at once:
`make tiers SET=builder-model=measurements-on-sonnet REASON="<why>"`.

**The answer** (S2606, 2026-12-29): all of them on Sonnet, `small-on-sonnet`. A finished one costs about half, and 42% to 45% less at like sizes. Its
three reds against none are not clearly more: one broke something, two were tests in places the builder did not run. Read before 40 an
arm, since the price was plain. Not settled: bugs found late, and Sonnet at low effort, 2 of whose first 4 tasks were put out for a red (S2951).

- **Taken**: what the filing says, since `**Small change.**` is written only later: kind `local/tooling`, its rule served or none, first type
  not Measurement, not blocking, no red to mend. A rule not settled yet is not shown small.
- **Taken**: the arm by the first id's second binary digit. The tens digit was turned down: tasks of one ten are alike, and its halves
  differed by 21% before the trial.
- **Taken**: one builder that stops, on either model, leaves the task on the session's; its price stays with its first builder's arm.
- **Taken**: every Sonnet builder at medium effort, a plain measurement's too, and out of the effort trial's arms (S2548).
- **Turned down** (S2606): waiting for 40 an arm. The range of the price ends at 28.7% less, far past the 15% that counts, and 40 would not have settled the reds.
- **Turned down** (S2606): Sonnet's effort put back to medium for the two reds at low. Four tasks are too few, and low is the GM's word of the same day.
