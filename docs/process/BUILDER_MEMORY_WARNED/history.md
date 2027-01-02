## The figures before the cap (2026-12-21, 501 T12, RN-226)

- **Weighed**: a cap on one builder's memory reasoned out in advance, or each builder's memory logged first and the cap taken from it.
- **Rejected**: a cap reasoned in advance: the GM had a guess at the figure and asked that measurements decide it.
- **Taken**: the logging, as `tree_sum_judged` has it, on the line the load sampler wrote every 10 s already (501 T12's line),
  read back for each task by `make task-time-turns-and-tokens`. Answers RN-226 with `tree_sum_judged`.
- **Reopens**: a runaway builder that the sum did not show.

## The cap, and what crossing it does (2026-12-24, 501 T24)

- **Weighed**: a cap of 2 GiB or of 3; and, past it, the builder's process killed or the builder warned.
- **Rejected**: 2 GiB: it would have warned 38 tasks in the three days, nearly all of them compiling.
- **Rejected**: killing: seven of the eight tasks past 3 GiB were the checks' own compiles.
- **Taken**: 3 GiB and a warning, `cap_is_a_setting` and `warned_at_next_call`; `CAP_GIB_UNREAD` was measured from the 668 tasks of
  `docs/process/BUILDER_MEMORY_WARNED/measurements/2026-12-24/501-t24-builder-memory/results.md`. It would have warned 15 times in the three
  days. Answers RN-225 with `warned_at_next_call`. Answers RN-226 with `cap_is_a_setting`. Answers RN-226 with `warned_at_next_call`.
- **Reopens**: more than 1 in 100 of the last 500 landed tasks warned, with fewer than 1 in 5 of the warnings a runaway, the cap then
  too low; or the memory guard ending a builder's own script whose tree had stood past 2 GiB unwarned, the cap then too high. Each
  figure is a GUESS, the first being the ten warnings a week of `docs/process/audits/builder-memory-cap.md` put as a share of tasks.

## An ident of its own (2026-12-25, 528 T03)

- **Weighed**: which decision owns the warning, which cited none: `MEASURED_MAX_BUILDERS`, `MEMORY_BOUGHT_WITH_TIME`, or an ident of its own.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it sets how many builders run, from what the whole machine carries; this cap was read from
  one tree's own peaks, and moving either would not mean weighing the other again.
- **Rejected**: `MEMORY_BOUGHT_WITH_TIME`: it makes chosen work slower on purpose to hold less; a warning slows and narrows nothing.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-08-00Z/` - about two hours after the warning landed: no crossing and no warning yet; over the
    740 tasks sampled since 2026-12-22 a peak of 3.14 GiB at the 99th percentile, the same eight tasks past 3 GiB.
- **Reopens**: a rule about one builder's memory found in the code that this card does not hold.

## An endless capture refused, and no warning in mid-call (2027-01-02, S1070, `endless_capture_refused`)

- **Weighed**: a further attempt after 501 T12 and 501 T24, not enough because other: their log and their warning, made after the same capture, tell a
  builder as its call ends, too late for a command that fills gigabytes in seconds. The choice: a bound on time and output, as asked; a bound on the input too; and a warning while a builder's one call still grows.
  **The cause**: `script` queues its input in memory for the program it runs, and the builder fed it `/dev/zero` to hold that input open.
- **Taken**: `endless_capture_refused`, all three bounds, for a builder alone: of 6,054 past commands it refuses that one. Answers RN-225 with
  `endless_capture_refused`. Answers RN-226 with `endless_capture_refused`.
- **Rejected**: time and output alone: with both bounded and `/dev/zero` as its input, `script` held 1,498 MB within 4 s; with `/dev/null`, 2 MB.
- **Rejected**: a warning in mid-call (RN-225, RN-226, S2177): a hook speaks to a builder only before a call or as it ends, so nothing could
  carry it. Ending the call instead would be the kill that 501 T24 rejected.
- **Measurements**: `measurements/2027-01-02/s1070-endless-capture/results.md`.
- **Reopens**: a runaway capture the guard let through, or a refusal of one that was bounded.

## The call that still grows is ended, not warned (2027-01-02, S2177)

- **Weighed**: whether the warning in mid-call, rejected above, is still owed for RN-225 and RN-226, now that S1121 ends a Bash call past 2,048 MiB
  (`MEMORY_BOUGHT_WITH_TIME.call_bounded`).
- **Taken**: nothing further. 501 T24 rejected killing because seven of its eight tasks past 3 GiB were the checks' own compiles; S1121 leaves those
  out of its sum, so its end of a call is not the kill rejected there. The agent is told at its next hook, and no other session loses work.
- **Rejected**: a warning beside it: still no hook speaks while a call runs.
- **Reopens**: a hook or a tool that can speak to a builder while its call runs.
