---
kind: declined
title: a cap of 100 tasks a feature, taken out
for: no feature's files grow to the megabytes that tools and subagents read whole (489 T02); since then each task is a file of its own
measured: 2026-12-31
measurement: S2167 - a task in a feature of 100 tasks or more cost 1.06 times the tokens of one in a smaller feature (0.83 to 1.33); 14 overflow features were filed for the cap, each with a spec of its own
command: make look-script SCRIPT=docs/process/FEATURE_TASK_CAP/measurements/2026-12-31/s3440-no-cap/sizes.py
falsifier: what would reopen it - a tool or an agent found reading a feature's files whole, at a cost that grows with its tasks
threshold: a task's tokens in features past 100 tasks a third or more above those of smaller ones, the range clear of 1 (GUESS)
cost: none: taken out (S3440)
last-audited: 2026-12-31
cadence-days: 30
---
<!-- PROCESS: FEATURE_TASK_CAP.task_cap -->

S3440 took out the cap that 489 T02 had set until the process reviewer looked: `make task-add` files in an open feature however many tasks
it holds. A closed feature still takes none, and `make task-move` carries a closing feature's open tasks into one successor.
`docs/process/FEATURE_TASK_CAP/history.md` has the GM's words and what was weighed.
