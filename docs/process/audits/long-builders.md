---
kind: adopted
title: the watchdog says once that a builder has been at work past the 95th in 100 of its kind, or that its task is likely to keep it so long
for: a builder that holds a place for hours is judged while it works, as the GM asked on 2026-12-05 (RN-084), and not found by chance
measured: 2027-01-02
measurement: 165 of 4,288 runs from 2026-12-13 to 2027-01-02 passed their kind's bound; 25 of the 73 whose task had already taken as long did, and 140 of the 4,215 others
command: make watchdog-report
falsifier: more than half of the first ten long builders' flags marked false-alarm, or more misses than flags marked right
threshold: half of ten flags (GUESS)
cost: one read of the lane's log for two kinds of line a minute, in the watchdog's child; 8 notices a day to the desk's helpers and about two turns of the session in three days, by the week to 2027-01-02
last-audited: never
cadence-days: 30
covers: BOUND_S
covers: BUILD_HALF_S
---

S1645. Code: `rust/gate/crates/lane_watch/src/watchdog/long_builder.rs`. The rule is `long_builder_said` of COORDINATOR_KEPT_AWAKE; the count is
`docs/process/COORDINATOR_KEPT_AWAKE/measurements/2027-01-02/s1645-long-builders/results.md`.
