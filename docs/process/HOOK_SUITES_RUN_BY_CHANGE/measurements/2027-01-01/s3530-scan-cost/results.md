# What the two scans cost, and why `rust-tooling` took seconds (S3530)

- Cause, `valgrind --tool=callgrind` on `check rust-tooling` on 2027-01-01: 5.03 thousand million instructions, 59% in `fancy_regex::vm::run`
  and 5% in its `State::save`. One of the three reader patterns held a lookbehind, `(?<![.\w])compile\(`, so its whole alternation ran
  on the backtracking engine over every `.sh` and `.py` file.
- The kept build against this tree's own with `(?:^|[^.\w])compile\(`, by hand, 5 runs each in turn, load average 23 to 39, user seconds:
  old 0.62, 0.59, 2.12, 2.08, 1.98; new 0.35, 0.35, 1.00, 0.98, 0.98. Wall seconds: old 0.66, 0.60, 2.16, 2.11, 2.02; new 0.69, 0.43,
  1.18, 1.09, 1.14. The new build also reads untracked files, and is the cheap profile's.
- `check tool-signals`, kept build: 0.83 s wall, 0.52 s user in one run; 1.05 and 1.78 s wall in two more.
- `make builder-checks` asks both beside its other quick checks, all at once, so a run's wall time grows by less than their sum.
- `look.py <UTC>` counts the promotions since then red by either scan, and the builders' runs of the two with their middle time.

## What the two scans' steps save (for their rows in `builder-steps.json`)

- Promotions whose `make hooks-test` was red by the scan and at most one other name, distinct check numbers, the logs of
  `.git/karo-lane/attempts/` from 12-02 to 12-31 (30 days), counted 2027-01-01: `check-tool-signals` 10 (584, 1576, 1786, 2433, 2434, 2435,
  2436, 3179, 3196, 5083); `rust-tooling` 6 (890, 1572, 3010, 3011, 3429, 5131). A red batch costs a builder 20 minutes (S3498's row).
- Beside them in `make builder-checks` on 2027-01-01, from the event log's Phase lines: `process-idents` middle 2.37 s over 725 runs,
  `pipe-race` 0.87 s over 129; the 3 runs of the two new asks, made at a load average near 38, took 1.87 s (`rust-tooling`) and 5.05 s
  (`tool-signals`).
