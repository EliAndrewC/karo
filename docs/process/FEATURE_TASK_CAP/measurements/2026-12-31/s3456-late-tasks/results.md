# S3456: features that hang open for what comes much later, before the change (2026-12-31)

By `late.py`, `make open-features` run with the change built in:

- open features with nothing left to work now: 0
- tasks split out and put back: 0
- tasks split out of a feature: 0
- open features nine tenths done with one task open: 0

Each of the five open features has a task that can be worked. F532, which stood open at 96 of 98 done, was closed by hand that day.

**Past cases**: caught 2 of 4, stopped 0 of 0. The four are the tasks moved by hand that day (`moved-from:` in S3451 to S3454). F537.T08 and F536.T05 have
a day a month off and would have been filed apart. F532.T41 and F532.T37 were held on the session with no day, which no tool can tell the length
of: `make open-features` and the watchdog name their feature instead.

**What the look costs**: `make open-features` whole, the scan in it, took 1.0 s of processor time in an unoptimized build (three runs). The scan
alone was not timed; the watchdog makes it once a minute.
