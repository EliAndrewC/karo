# The second group's mapped cases moved to Rust (535 T13, 2027-01-01)

All of it on 2027-01-01, `make hooks-test SUITE=<suite>` in a pool tree, load 25 to 41, so no figure is a calm machine's. "Before" is the waited
seconds of 535 T12's own "new" column (`../535-t12-second-group/results.md`), taken the same day.

| suite | before, s | after, s (least of three) |
|---|---|---|
| coordinator-hooks | 4.2, 6.1 | 2.0 |
| guard-file-hooks | 3.8, 3.4 | 1.5 |
| main-tree-hooks | 2.0, 2.0 | 0.6 |
| no-poll-hooks | 4.5, 4.2 | 3.8 |


## Faults put in on purpose, one for each moved group

Each row of `cases.tsv` marked `move`, 34 of them, had one fault planted in the function that decides it, its own Rust test run, and the source put
back. Every one of the 34 tests named first in its row went red. In the order of the rows:

- `coordinator-hooks`, rows 1 to 12: `held` answers none; `carry_of` none; `kept` false; `kept` true; `kept` false; the small-doc `judge` none;
  the log `script` false; `permit` none; a subagent judged as the main session; the unbriefed `judge` answers nothing; `scratch` false; the archive's `held` none.
- `guard-file-hooks`, rows 13 to 18: `named` false; `asked_at_hand_in` false; a marker with no reason let by; `read_context` none; `permit_reason`
  empty; `scratch` false.
- `no-poll-hooks`, rows 19 to 30: a disguised sleep unjudged; `file_wait` answers nothing; `bracket_pattern` none; `proof_of_life` none;
  `self_matching` empty; `periodic` none; `add_ceiling` none; the disguised sleep's openings lose the quote and the parenthesis; `sleep_in_loop` true;
  `detach` none; `slow_poll` none; the waiter's `backgrounded` none.
- `main-tree-hooks`, rows 31 to 34: no rewrite taken; a named write not refused; every command refused; the escape's token unread.

Rows 10, 12 and 26 went red on a second fault: the first one planted for each did not touch what the row asks.

`look.py <start>` prints the figures of this task's look.
