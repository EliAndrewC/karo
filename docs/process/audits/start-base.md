---
kind: adopted
title: where a builder's tree starts - develop's tip, once a setting beside origin/main
for: make builder-tree hands a tree out at the commit the knob start-base names - origin, the clone's HEAD held equal to origin/main (the default, D13), or develop, develop's tip, the hand-ins the correctness tier has run green (461 T134, plan D18) - read from the clone's docs/settings/switches.json by l7r_lane::tiers::start_base; set to develop only beside hand-in-base staged (the set's clash rule), and both together by make tiers-staged and make tiers-origin (464 T05, 461 plan D24); the setting, its value origin and both commands are gone since S1774 (2026-12-27): every such tree starts at develop
measured: 2027-01-01
measurement: docs/process/WORK_COMPARED_WITH_DEVELOP/measurements/2027-01-01/standalone-s3640-start-again/results.md (S3640): of 120 conflicts met at a hand-in from 2026-12-29T19:00Z to 2027-01-01T15:29Z, a start at staging would have spared 37, 35 of them in 585 starts of a builder's tree at develop
command: make look-script SCRIPT=docs/process/WORK_COMPARED_WITH_DEVELOP/measurements/2027-01-01/standalone-s3640-start-again/starts.py ARGS=<since, UTC>
falsifier: at develop, hand-ins that conflict with work staging already held as their tree was handed out, often enough to outweigh what a start at staging costs in compiling and in reds
threshold: 11 such conflicts in 100 starts of a builder's tree at develop, 6.0 when measured: at 12.3 minutes each they then outweigh the highest price of the compiling, 1.33 minutes a start, reds left out, with which it would be about 13 (S3640); until then one among 100 landed tasks, a GUESS
cost: none at origin; at develop, one rev-parse of develop a handout, and a tree that starts without the hand-ins still on staging
last-audited: 2027-01-01
cadence-days: 30
covers: start-base
covers: tiers-staged
covers: tiers-origin
---

<!-- PROCESS: WORK_COMPARED_WITH_DEVELOP.starts_at_develop -->
THE SETTING IS GONE (S1774, 2026-12-27; feature 503's FR-023). As it stood in `switches.json`: `start-base` `develop`, set by Eli
Courtwright at 2026-11-29T08:46:52Z, its reason "the GM 2026-11-29: build 464 overnight, then a dozen through the three tiers - 464 T01-T29
built, the full gate on staging's tip green but for T28's lint, which the first batch's fix-up takes". What follows is as it was while the
setting stood.

461 T134 (`rust/gate/crates/task_tree/src/builder_tree/env.rs`) read the knob where a tree is handed out. `develop` and not
`staging`: `develop` holds only what the correctness tier ran green, so a tree never starts on a change the tier may yet eject
(plan D18); weighed and not taken, `staging`'s tip (fresher, but a red there would sit under every tree handed out after it).
`origin` stayed a value for the way back. The switch (464 T05) moved this knob
second on the way to `staged` and first on the way back, so neither order leaves a handout on `develop` with its hand-in bound
for `origin/main`; it is refused, nothing written, unless both branches hold `origin/main`, the correctness tier's tree is in the
pool and both runners can start, every ground that does not stand named with its fix at once.

Weighed again on 2027-01-01 (S3640), its old line passed: `develop` stays, and S3664 starts a tree at `staging` where the task's text names a crate
that `staging` is ahead in.
