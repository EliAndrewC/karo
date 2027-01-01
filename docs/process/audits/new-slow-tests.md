---
kind: adopted
title: a builder's new slow test refused, unless its reason stands above it
for: the bars of a unit test's time are met as the test is written, while its builder can still rewrite it
measured: 2026-12-31
measurement: of the 1,323 unit tests added in three days 122 took 100 ms or more, 81% of the time of them all (docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/new-slow-tests/results.md)
command: make look-script SCRIPT=docs/process/TESTS_DECIDE_ON_VALUES/measurements/2026-12-31/new-slow-tests/acted-on.py
falsifier: builders pass the names over, or it stops sound tests
threshold: LEFT PERCENT above 5, or two sound tests refused in a week (GUESS)
cost: nothing where no test is past 10 ms, else one git diff of 0.04 to 0.06 s and up to three runs alone of each slow new test, about 0.8% of builders' test time (GUESS of four runs a test)
last-audited: 2026-12-31
cadence-days: 30
---

S1638, and since 2027-01-01 536 T02, which refuses at 10 and 100 ms. `rust/gate/crates/rustc/src/rustc/new_slow.rs`. The `looks` trigger of the task in `docs/process/TESTS_DECIDE_ON_VALUES/ident.json` has the
command read a day after the landing.
