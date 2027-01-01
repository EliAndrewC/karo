# The refusal of a slow guard suite, weighed before it is switched on (535 T08)

Measured 2027-01-01, 13:20Z to 14:31Z, on 22 cores at a load of 25 to 79.

## What the step costs builders

`cost.py 2026-12-31T18:50:00Z 2026-12-31T23:50:00Z 2027-01-01T13:24:00Z 2027-01-01T14:45:00Z`. The step stood for those hours only, and the
second stretch was still open: its figures are to about 14:30Z.

| stretch | runs of the step | minutes waited | builder-checks in it | minutes a day, at 970 builder-checks a day |
|---|---|---|---|---|
| 2026-12-31, 5 hours | 23 | 41.7 | 181 | 223 |
| 2027-01-01, to 14:30Z | 10 | 10.6 | 50 | 206 |

970 is the mean of the last four whole days (1,741, 1,036, 340 and 761), so the daily figure is a scaling and moves with the day: 74 to 400 minutes by the same rate.
Both stretches hold feature 535's own builders, who change suites more than others do. The step's row said 24.7. Its counted faults save 57.9 minutes a day
(4 in 1.05 days, 15.2 minutes each), so `make builder-steps` says of the row with 206: take it out, or make it cheaper.

## Whom the bar would refuse

- `weigh.py 2026-12-28`: 96 suites, 11,437 green runs. 18 suites were past their limit (the bar, or their line in the list) by their fastest run.
  10,342 runs were past it by the clock, 7,780 of them of a suite that also ran within it. The clock alone cannot judge.
- `alone.py 2`, 18 suites, 35 runs alone (`alone.tsv`): the machine was 1.8 to 9.1 times slower than calm. By the clock 22 runs were past the limit, and with the load taken out 5,
  of 4 suites. `shell-check-hooks` took 5.8 s calm and then 0.4 s, so one lone run would have refused it wrongly; with the shorter of two lone runs only `placed-cargo` is
  refused (2.55 and 3.57 against 2.52). It had no line in `tests/hooks/slow-suites.txt`, and its fastest run since 2026-12-28 is 3.2 s.
- **Sleeps.** At 5 times slower than calm, dividing the whole time lets a suite with an expected 1 s sleep some 14 s unseen. A first form took as waited what the processor seconds, each stretched by the load, could not
  explain. It found no wait in the 35 runs, and could not have: a suite runs things side by side, so those seconds are more than its time. The form built looks at the suite's processes each 20 ms (`rust/guard/shared/os/src/waited.rs`).

## Tried for real

By this tree's own guard (`KARO_GUARD_OWN_BUILD=1`), 15:08Z to 15:50Z.

- `agent-model-hooks` with `sleep 5` planted: the first form passed it at 1.9 and 1.5 s against its limit of 2.4. The form built refuses it, at 5.1 s (load 48) and 5.2 s, the second in a whole `make builder-checks`, which ended red. `builder-green.sh stands`, which a hand-in asks, then named no green for that tree.
- The same suite with the sleep in one branch and a busy loop of 5 s in another: refused at 5.3 s (load 45) and, by the form handed in, 5.4 s (load 43), once a long `sleep` or `timeout` that ran out counts whatever runs beside it.
- The 18 suites above as they are, before that last change and before a listed time had its room, at a load of 38 to 47: 17 green, `agent-model-hooks` at 2.2 s among them. `stall-watchdog-hooks` was refused, at 2.7 s against its line of 2.3.
- The 18, `parts.2` and `karo-gate.5`, by the form handed in, at a load of 42 to 44: 17 green, `parts.2` at 14.3 and `karo-gate.5` at 58.3 s among them, and 3 refused. `static-run`, 4.1 s against 1.7: nothing in it waits, and it read 1.65 to 3.81 s in four other runs, so it stands at its bar and has a line now.
  `check-tool-signals`, 1.9 against 1.3, and `plan-gate`, 4.0 against 3.4, were green at 0.4 and 1.3 s before `karo_os` was changed here. The gate is built from that crate, so each start of the gate then checked, and ran, this tree's own unoptimised build (`/proc` looked at each 20 ms). No suite owed by this work is among them.
- A form between the two counted every long sleep that ran out. It read 9.1 s of `no-poll-hooks`, whose background loops of `sleep 3` nothing waits for; the form handed in reads 3.2.
- `waits.py 4 stall-watchdog-hooks`, at a load of 41 to 45: 2.56, 2.45, 2.69 and 1.36 s calm, 0.06 to 0.08 s of it waited. So the refusal was the error of the load's measure against a line that is the suite's least time. A listed time has a quarter more since, a GUESS from these runs.
  The same on `placed-cargo`: 2.65 and 1.97 s, 0.94 and 0.75 s waited.
- `look.py` counts, for the look after the landing, the suites left past their bar, those refused and then within it on the same content, and the runs.
