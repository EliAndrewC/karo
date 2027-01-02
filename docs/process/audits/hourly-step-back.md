---
kind: adopted
title: the hourly step-back, deleted
for: a look from outside at each hour a session worked on one feature; suspended by the GM on 2026-10-21, deleted on their word of 2026-12-25
measured: 2026-12-25
measurement: 77 hours ruled from 2026-10-13 to 2026-10-21, 5 of them change-route; 50 asked for a tooling fix, 11 of those to the step-back itself; none ruled since (specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1647-step-back-salvage/results.md)
command: bash specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1647-step-back-salvage/count.sh
falsifier: the process reviewer's design needs a part this entry calls not worth keeping
threshold: one such part named in that design
cost: none once deleted; git keeps the code at 9ef2403ec2
last-audited: 2026-12-25
cadence-days: 30
covers: .claude/agents/round-arbiter.md
---

Measured by S1647 on the GM's words of 2026-11-26 (RN-002: "delete it completely if it's still there, or if there is anything worth
salvaging, then we can decide whether it gets adapted into this new thing").

- **Decided** (the GM, 2026-12-25): "Yes, the hourly step-back was my original attempt at a process reviewer, and it caused more harm than
  good, so it should be deleted. The process reviewer is still being designed/created but is our attempt at a more rigorous version".
- **Deleted** (S1651): the checkpoint, its bundle and its switch; `make step-back`, `step-back-on` and `step-back-off`; the arbiter's hour
  rulings and their page; the decision `SESSION_STEPS_BACK_HOURLY`. The command `karo-gate reviews checkpoint` is gone too.
- **Kept**: `make fix-yield`, `karo-gate measure turn-time`, the past `hour:` rulings, and the clock of a feature's time
  (`rust/gate/crates/checkpoint/src/feature_clock.rs`), which the map project's glyph checks ask for their hour. The bar a fix must
  meet, with its preference for removing, stands in `.claude/agents/round-arbiter.md`.
- **For the process reviewer**: `words.rs` with its session gathering, which git keeps at `9ef2403ec2`. What was weighed is in
  `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1647-step-back-salvage/results.md`.
- **Would reopen it**: a process reviewer designed to stop a session each hour.
