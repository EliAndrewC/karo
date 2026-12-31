# Filings that say they are built on an open task, and do not say they wait (S3364, 2026-12-31)

**Figures.** measured 2026-12-31 (each of the 3,273 task files first committed on `staging` in the 14 days before, its title, description and details as first
committed; a task counts as open from its own first commit to its move to `specs/closed/`; every filing asked was read by one reader)

| words | asked | needed the wait |
|---|---|---|
| any `after`, `once`, `until`, `waits on`, `built on`, `needs`, `uses` beside an open task's id, or `<id> lands` | 40 | about half |
| the words of `needs.rs` | 21 | 17 |
| a sentence that opens `Built on`, `Built after`, with no id in it | 1 | 1 |

The four asked wrongly: S3128 (`once S2756 ... is at its size bar`), S3194 (`after 532 T28`, what a log did), F532.T47 (a count made after F532.T14) and S3095
(when a figure begins). 263 of the filings gave a wait.

**Builders stopped.** `asked.py 2026-12-17T00:00:00Z` lists six that stopped before building for a task theirs spoke of: S1536, S2374, S2462, S2510, F534.T05 and
F534.T09. The words ask five of them, not S2374.

**What it cannot say.** Which filings needed a task and said nothing of it in words. The needed ones were judged from the filing's own text.
