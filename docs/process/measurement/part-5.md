# How the project measures its own work - part 5 of 5

Part 5 of [measurement.md](../measurement.md), which lists every part; the end of section 6, moved here when part 4 passed the 20,000-byte bar (535 T21).

## 6. The reports, continued

**Targets that call a measurement only beside their own work.** Each of these acts first; the measurement is a side line:

- `make done` (the whole gate, tier 3): records the run's host snapshot, failures and phases (`karo-gate measure runstats`,
  `rust/gate/crates/measure/src/measure/runstats.rs`) and holds the run to its runtime ratchet, the median of its recorded green runs
  (`karo-gate measure gatecost`, `rust/gate/crates/measure/src/measure/gatecost.rs`, and `measure ratchet`,
  `rust/gate/crates/tree/src/measure/ratchet.rs`).
- `make quick`: holds a run that built no tool to its ceiling, net of the host's load (`measure ratchet`, the same file).
- `make help`: lists every target, then prints `make done`'s median time over its recent recorded runs (`measure gatecost`).
- `make hooks-test`: runs every hook suite and writes one Phase line a suite (`measure event-log phase`).
- `make events-refile`: rewrites the event logs, re-filing the lines written before 451 T26 under the feature of their task, and
  prints its counts.
- `make coordinator-handover`: in section 6's first table ([part-2.md](part-2.md)).

`make step-back` writes the round arbiter's step-back bundle, the hour's time, dispatches, refusals and fix yields
(`rust/gate/crates/measure_session/src/measure/stepback_bundle.rs`).

**Measurements no target runs**, each asked as `karo-gate measure <name>`, all of what a review check costs:

- `model-trial`: a review check run again on another model against a recorded run, its reply and its cost beside the old one's
  (`rust/gate/crates/trials/src/measure/model_trial.rs`).

**Helpers the reports share** (no command of their own): `rust/gate/crates/measure_where/src/measure/events.rs` (the event log for
a feature, the one log in the git common directory that every tree writes to, and any transcript, deduplicated and in time
order), `rust/gate/crates/measure_where/src/measure/lean.rs` (reads a few fields of a JSON line without building the whole value, for
transcripts and event logs), `rust/gate/crates/measure_where/src/measure/task_phases.rs` (tells the session's
tool calls from its subagents', for `make feature-report` and `make where-time`), and
`rust/gate/crates/measure_where/src/measure/regressions.rs` (the regression rate: tasks filed with `REGRESSES=` per task landed, for
`make task-time` and `make feature-report`). `rust/gate/crates/measure_where/src/measure/shared.rs` holds what the task times share with
the other reports: the categories, the pool's holds, the ticks, the `SINCE=last` marker and the samples' files.
`rust/gate/crates/measure_where/src/measure/spec_figures.rs` finds a past feature's file and writes its figures beside the command that takes
them again, for the `measure spec` commands.
`rust/gate/crates/core/src/measure/sized.rs` counts the size of a change, its lines, files and crates, for `make builder-done`, which keeps it, and the
reports that set it beside a task's time; `rust/gate/crates/measure_where/src/measure/shared/sized.rs` reads a task's from its hand-in or git for them.
`rust/gate/crates/core/src/measure/tool_inventory.rs` lists the project's tools from the code (guards, checks, targets, steps), for
`make tool-yield` and `make fix-yield`.

**Added after the list above was split** (each a target's line, with its module where it has one of its own):

- `make process-review`: the daily review's page of where the time went; `make process-review-answered` takes an agent's answers into it, and
  `make process-review-report` lists the last runs.
- `make changes-short`: how many changes to the process fell short of their figures, then each.
- `make start-load`: what loads into each main session, part by part in bytes.
- `make step-times`: each step's logged times beside its estimate and its own past.
- `make fixed-compile`: how long one fixed compile takes in each of two spans of hours.
- `make overload`: how long work waits for the processor, disk and memory, and who uses them.
- `make usage-report`: what each type of agent used of the week; its words and layout are read by
  `rust/gate/crates/measure_usage/src/measure/template.rs`.
- `make words-said`: what was said of a pattern in the transcripts (`rust/gate/crates/measure_session/src/measure/words_said.rs`).
- `make reviewer-step`: whether a step of a reviewer's prompt is taken, out or cannot tell
  (`rust/gate/crates/trials/src/measure/reviewer_step.rs`).
- `make expected-suites`: what each guard suite should take beside its least green time; `READ=<suite>` for one.
- `make suite-lines`: where a guard suite's seconds go, line by line.
- `make format-repeats`: how many times a finished task formats beyond the one at its hand-in, and what started each run of the formatter (S3107); `MOST=1` gives the most of any one task in place of the mean (S3759).
