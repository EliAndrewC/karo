# Suites put off until the tools hold their guard's change (535 T02, 2026-12-31)

Read by `replay.py`, beside this page: the pick asked again of T01's 41 promotions (2026-12-30T22:00Z to 2026-12-31T14:40Z, repairs' runs among them),
with the second runs S2882 owes counted in, which T01's figures left out.
Again: `make look-script SCRIPT=docs/process/HOOK_SUITES_RUN_BY_CHANGE/measurements/2026-12-31/535-t02-put-off/replay.py ARGS="2026-12-30T22:00:00Z 2026-12-31T14:40:00Z"`.

| suites a promotion, 41 runs | before (T01's rule) | after |
|---|---|---|
| picked by own files | 36.0 | 20.6 |
| owed a run besides | 3.8 | 7.9 |
| together | 39.7 | 28.4 |
| suites red and not picked | 0 | 0 |

- **The cause**: all 29 green promotions say in their logs that they ran on older tools than their tree. A suite picked for a guard's change in Rust ran there on the guard
  of before the change, then again once the tools held it.
- **The reds**: of the 26 suites red in 12 of the runs, 19 are still picked in the same run. The other seven, five in check-5104 and two in check-5105, are the ones 532 T49
  broke (repairs r795, r796). It came by check-5100, so their owed run falls due in check-5101, three and four promotions sooner. Inferred: no suite was run for it.
- **20 a promotion is not reached**: 20.6 is the pick alone, 28.4 with the owed runs, which are the only ones that judge a change in Rust.
- **What is left**: the Makefile's pieces and the scripts their recipes name, for the suites that can read the tree's own (T01's rule), and a shared Rust module's readers, now once.

## Tried and turned down

- **A shared module known by its crate too**, so that `held_git`'s `state` does not wake the readers of `base`'s: `gate-write-hooks` was then missed in
  check-5104. 532 T49's change (check-5100) broke it through another module, and only the shared name had chosen it.
- **Only the items of a module that changed, and what uses them**: a trial by names kept 328 of the 482 picks that shared modules alone made, 68 more dropped than by crate.
  It cuts by the same readers, so it has the same fault.

## What it does not show

- A run whose log is empty or gone counts for what it left owed and not in the averages, as repair r793's, which brought 534 T02's change.
- The tools are taken to be `develop`'s newest at each promotion; the logs do not name them. Tools that lag make a second run later, not fewer.
- 535 T17 landed as this was handed in and changes which suites an edited Makefile piece picks; both columns were taken without it.
- No time was taken: the load was 30 to 58 on 22 cores.
