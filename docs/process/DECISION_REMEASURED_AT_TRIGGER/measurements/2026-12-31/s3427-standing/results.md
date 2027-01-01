# The standing hooks and reviews, each asked whether it earns what it costs (2026-12-31, S3427)

<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at -->
Load this file when: you make the next look at standing things, or weigh whether a hook or a review should stay.

`hooks.py FROM [TO]` prints, for each hook, the minutes of its timed runs (`~/.claude/guard-log/stop-timing*.tsv`), and how often it refused, was
escaped, changed a command or told something (the guard log, its archives with it, rows written by no named session left out). The minutes are a
floor: a run is timed only where a call's hooks took a second together. They are waiting added up over all the agents at work, not time by
the clock. `hooks-4-days.txt` holds 2026-12-28 to 12-31 whole, 64 guards. Four days and not 14, since the guards loud before 2026-12-27 are mostly quiet
now (`plan-gate` 4,806 rows in 14 days, 80 in these four). `reviews-14-days.txt` is `make review-yield SINCE=2026-12-18`.

**Hooks**, the whole list read. The worst by cost against what came of them:

| hook | 4 days | on 2026-12-31 | what came of it | what becomes of it |
|---|---|---|---|---|
| `readme-hooks` | 288.8 min, 4 refusals | 36.0 min, 1 refusal | no README stands in the tree; the files a commit changes say the same | S3446: one check at the commit and the hand-in |
| `guard-file-hooks` | 140.2 min, 52 refusals, 205 permits | 29.9 min, 9 refusals | 51 refusals were the look after a script, 29 of them in builders' trees, where the hand-in asks again | S3447: that look left out there |
| `wake-calls-hooks`, the ninth command in a row | 25 refusals, 1,845 escapes | 5 and 469 | the escape is typed beforehand; rows past 8 a day 30 on 12-25, then 8, 7, 7 and 11, of 429, 166, 162, 88 and 134 rows | S3444: it comes out, as its own history asks |

Kept, with the reason:

- `static-runs-hooks`: 48.3 min in four days and 0.0 on 2026-12-31: S3051 mended what it read.
- `last-run-hooks`: 25.3 min, 23.8 of them on 2026-12-28; it gave a kept answer in place of a run 993 times.
- `no-poll-hooks`, `shell-check-hooks` and `builder-confine-hooks`: 479, 348 and 1,819 refusals. That is far past 10 a day, and what sends sessions into
  them is the matter of `GUARD_FIRINGS_LOGGED.refusals_budgeted`, one guard at a time, not of this look. The last one's two loudest rules have budgets of their own.
- `coordinator-hooks`: `COORDINATOR_EDIT_OK` stood on 1,245 calls that no rule held and 636 that one did. It is typed beforehand too, but it
  stands between the session and code written by hand, and 100 of its 106 refusals were of log reading. Asked again at the next look.
- `clone-sync-hooks`: 16.6 min and no refusal in four days, after 1,266 in the 14. What it still guards was not read: part of S3445.
- Of the rest none took 13 minutes in the four days.

**Reviews**, the 18 with a run in 14 days. "Acted on" is no measure: every finding of the 14 days stands as acted on, so the figures say how often a review
finds something and never what the finding was worth. No finding was read for its worth here.

- `plan-review` (12.2 h, 367 runs, 245 with a finding) and `spec-fidelity` (67.0 h, 2,609 runs, 772 with a finding; 11.6 h in the last four days) are
  the two that cost most now. A builder works on beside its plan review. Neither is changed: nothing here shows what either's findings prevented.
- `rule-check`: 2.8 h, 54 of 138 with a finding. Kept: it alone reads the earlier attempts.
- The research and depiction reviews (`source-reader` and the like) have no run from 2026-12-28 on, and cost nothing meanwhile.

**The route past promotion**: `make develop-fix` was used twice, both on 2026-12-30, each for a red that had stopped batches the lane's log names
(three and two), as its rule asks.

**Not reached**, and filed as S3445: the pieces of filing a feature, duties in parts that can be switched off, the hand fixes of 2026-12-23 with their later
faults, headless builders against dispatched ones, and what the findings of `plan-review` and `spec-fidelity` were worth.
