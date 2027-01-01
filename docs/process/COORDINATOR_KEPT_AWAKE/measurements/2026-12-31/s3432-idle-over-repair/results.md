# S3432: how often promotion was called idle while its repair was in work

The question: of the watchdog's lines that promotion stands idle, how many were said while the one repair of a red promotion was in work?

**Answer: every one since a red promotion is given whole to one builder (533 T04): 30 of 30, over 19 of the 25 such repairs.** None of them was called held on
purpose. Before that there were 43 lines, 8 of them held on purpose over a repair, and 35 with no such repair open.

Measured 2026-12-31, read-only, over `karo-lane/watchdog.jsonl`, `lane.jsonl`, `repairs.jsonl` and `builder-pool.log`, by `count.py` beside this file: `make
look-script SCRIPT=<it> ARGS=2026-12-30T21:48:00Z`, and again from 2026-12-01. That a builder had each of the 30 was read by joining each line with the
`dispatch` move of its repair before it and with no `builder-ended` line between: 30 of 30.

- FALSE 30, the lines that call it idle over an open repair without saying that nobody works it.
- UNSAID 0 of 9 repairs open 20 minutes or more, those over which no line at all was said.
- HELD 0, the lines that name such a repair as holding promotion on purpose.
