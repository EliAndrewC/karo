# Builds by length, and the queue for a place (S2659)

Measured 2027-01-01, method: `make build-lengths BEFORE=2026-12-28T10:00:00Z..2026-12-28T15:00:00Z AFTER=2026-12-28T18:20:00Z..2026-12-28T19:36:00Z`
(12 builders and 10 places against 6 and 7), its whole output in `table.txt`. The two sides differ in the builders, the places and the power cap, so they are a check of the table and no trial.

| ran, past its wait | min an hour, 12 and 10 | of it held a task up | min an hour, 6 and 7 | of it held a task up |
|---|---|---|---|---|
| under 15 s | 5.2 | 5.0 | 7.1 | 7.0 |
| 15 to 60 s | 21.1 | 20.7 | 21.8 | 20.8 |
| 1 to 3 min | 52.8 | 47.9 | 19.9 | 18.2 |
| over 3 min | 99.1 | 90.3 | 16.3 | 14.8 |

- **The slow builds are what grew with the builders**: the builds over a minute took 152 minutes an hour against 36, and those under a minute 26 against 29. Most of every class held a task up; 9% of the
  minutes of the longest class, and of the next, held nothing up.
- **Against the count by hand** (`../../../../MEASURED_MAX_BUILDERS/measurements/2026-12-28/s2505-six-and-twelve/`): the waits by line agree (39.2, 12.9, 2.3, 1.9 and 18.2, 13.2, 1.7, 0.0 against 39, 13, 2, 2 and
  18, 13, 2, 0), and so does the queue's length. The minutes by length do not: 99 against 352 over 3 minutes. By hand each build was counted with its own wait, and again as the `shared-build` line that lies
  inside it, 207 minutes an hour of those in the first window (`unowned.py`).
- **The queue**: 3 places more would have left nobody waiting 90% of the time at 12 and 10, 2 at 6 and 7. `s2505`'s page says two for the first: with two, 11% of the time a build still waited.
- **The line `first`**: the long builds of prioritized tasks, which go ahead of other long builds (`rust/gate/crates/rustc/src/rustc/slot/first.rs`).
- **Waits that no build held**: a wait mostly ends before its build's line begins, so 24 of 56 minutes an hour belonged to no build by the spans alone (`unowned.py`). Given to the next build of the same tree and make
  within 10 s (a GUESS), 6.5 are left.
- **Started builds short of a further place**: not on record in either window. What the new field costs: a line was 91 bytes at most; each stretch adds some 10, and no further write.

- **The rule for "held a task up" was wrong twice, and is mended.** Told by calls that name the build's make alone, 40.1 minutes an hour ran beside other work in the first window: the plan review found that builders
  wait in scripts that name none. `beside.py` sorts those minutes by what the session was doing: some 30 were such waits. With those counted, 1.2 were left, too few: a call that a hook refused has no end in the log
  (714 of 19,402 calls that day), and was read as open to its session's last line. Such a call now lasts to the session's next one, and 14.2 are left, as `beside.py` has it.

Not known: whether a call open was waited on for its build alone. A check that runs on past its call is asked again some seconds later, and those seconds count as beside other work.

`looks.py` counts for the later looks; on 2027-01-01, from 2026-12-31: 2 looks at a count without the table, 0 with it, and no line of a started build that says when.
