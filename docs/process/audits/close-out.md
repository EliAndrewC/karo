---
kind: declined
title: a procedure task's close-out run once by a saved workflow, taken out
for: the coordinating session spends one Workflow call and one wake on a conversion task's close-out, and no agent spends turns on its fixed order, because a script runs the close-out's judgments as typed agents and branches on their structured verdicts
measured: 2027-01-01
measurement: no close-out agent has run since 2026-12-25 (that day 137 runs of `close-out-runner`, 25 of `verdict-apply`, 10 of `fix-reader`) and 0 `decision.md` are left to convert, counted 2027-01-01 (`docs/process/CLOSE_OUT_RUN_BY_SCRIPT/history.md`)
command: none now - the code is deleted (S2629) and is in git
falsifier: what would reopen it - decisions to be converted to a new layout in numbers again
threshold: more than 20 such conversions to do (GUESS)
cost: none: deleted
last-audited: 2027-01-01
cadence-days: 14
---

Retired on 2027-01-01 (S2629): no old decision is left to convert, so no close-out runs. What follows is the record of it in use.

485 T133. The GM, 2026-12-16 (`F485/request.md`, "2026-12-16, the GM (on the close-out cost
measurement)"), approved scripting the sequence. 485 T56 had moved the close-out from the main session into one defined agent, the
`close-out-cycle`, which dispatched and waited in its own turns; its order was fixed, yet its turns were a quarter of five
close-outs' cost. The script holds that order as code: each judgment (`process-format`, `verdict-apply`, `claims-triage`,
`process-drift`, `round-arbiter`, a fix round's `builder`) an `agent()` of its type returning a structured verdict, each branch a
condition on it, and each `make` a `close-out-runner` step, since a Workflow script reaches no shell. The Workflow guard lets this
saved file alone dispatch those types (`workflow_hooks.rs`, `CLOSE_OUT_TYPES`).

Weighed and not taken: the close-out-cycle agent kept (its turns are what is cut); the mechanical steps as one Rust command (each
step's prompt is built from the judgments' replies, so the script still needs one shell call per step, and the runner is that
call); the check-wave route (its units are known before the run, a close-out's prompts are printed mid-run).

The reading at once (2026-12-24). The GM asked why the final check ran one agent at a time (`F503/rulings-2026-12-24.md`, "The
close-out's final check run in parallel (2026-12-24)"). The 24 close-outs of the night before took 31, 41 and 83 minutes (10th, 50th
and 90th percentile), 26 to 74 agents each, never two at once. Taken: the first format run and claims pass judge the handed-in text
at once, the code faults are filed beside the fix-reader, the figures are written beside a held tree's record, and mechanical steps
with no judgment between them share one runner. Kept in order: every fix, naming and filing, since each edits what the next review
reads, and the second claims pass, held until the format runs end so that it reads their last text. Weighed and not taken: that pass
beside the second format run, whose fixes would leave a claim no fix round; process-drift split over several judges, as one reads a
whole bundle in 0.7 min. Expected from those runs' own step times: about 5 minutes less at the median, about 8 where the format runs
now read what the closing run read. What reopens it: a claim or a format finding recorded on text a later fix moved, or a median
that has not fallen by 4 minutes over the next 20 close-outs (a GUESS).

Known limits: the per-dispatch guards a hand dispatch meets (bundle, owed, freeze, round caps) do not see the script's calls - its
stopping rule and caps are its own conditions; a builder's brief built mid-run passes the brief guard unread, as any interpolated
prompt does; a second run on the same task while one runs is not refused (485 T63's limit, kept).

`HELD_S`, one day, a GUESS (`rust/gate/crates/task_add/src/task_add/close_out.rs`, S2255): how long a fix round waits for its close-out's brief before the
ranking offers it. Too short where a round is handed out while its close-out is still at work, too long where one whose close-out died stands that day.
