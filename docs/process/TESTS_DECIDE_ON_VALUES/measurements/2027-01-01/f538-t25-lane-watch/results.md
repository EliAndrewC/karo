# Two tests of lane_watch read again (F538.T25, 2027-01-01)

Each alone with the load taken out, in milliseconds. `make test-times` lists only the slower tests of a crate; a dash is a test it did not list.

| test | `make test-times`, 2026-12-31 | the same, before | the same, after | the run of the changed tests |
|---|---|---|---|---|
| `the_lines_kept_answer_as_the_whole_log_does` | 140 (load 9.1) | 125 (load 12.4) | 72 (load 6.1) | 42 after |
| `a_priority_s_wait_is_explained_by_something_in_motion_or_a_task_still_open` | 101 (load 35.1) | - | - | 46 as it stands, 57 with two rankings fewer |

One reading each, a best of three. The two timers differ for the same code (72 and 42), so a figure is held only against one of its own column.

**The first** asked its questions at each of 99 lines, three rounds of a log, each time of the whole log so far. It now has two rounds, 66 lines.

**What it catches is kept.** Each thing `needed` keeps was taken out in turn, 18 faults, and the test run over three rounds, two and one. Twelve faults turned
it red, the same twelve over three rounds as over two; one round missed the tier's snapshot. The other six are red at no length, before this change as after:
the newest move, the newest start, the newest start with no batch, the park, the last batch, and the open batches. Each was taken out alone. Why none shows was not
looked into: another rule may keep the same line, or this log may not hold the case.

**The second** is under the bar: its 101 was read at a load of 35. Two rankings made only for a failure's message were taken out as a trial, which saved nothing that could be read, so it is left as it was.
