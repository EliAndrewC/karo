# 537-process-reviewer - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-31 -->
### D1. The estimates' file, and who fills it (T01, T02, T03; FR-001 to FR-005)

`.settings/step-estimates.json`, a row a step: `step`, `accomplishes`, `size`, `per` (the amount it is for, where the work grows), `reason`, `on` (the date), `raised` (each time: the
date and what more it accomplishes). `step` is `<make goal or source>:<step>` as the event log names it, `hook:<name>`, `make:<target>`, `test:<crate>`, `promotion:<step>`.

- **Two agents**, in the first pass and in the daily run alike. `step-sentence` (Sonnet, low effort; T03 makes it) writes `accomplishes` from the target's help line, the hook's header or the `does` of its row in `builder-steps.json`,
  and where none says it, from the step's own files: what is so afterward, with no word of how or how long. It is given no times, and the program sends back a sentence that holds one.
  The estimator (`step-estimate`, Opus at low effort) has no tools, gets the checklist, the project's counts (files, crates, lines, commits, log sizes) and those sentences in alphabetical order, many to a call.
- **Raising**: the Opus reader of D4 may say only what the step accomplishes beyond the sentence. `step-sentence` puts that into the sentence and the estimator is asked again, as blind as before.
- **The `should` in `builder-steps.json`** stays: its author weighs a new step with it (`BUILDER_STEP_WEIGHED.should_stated`). The run judges by the blind estimate. Where the two are of different sizes, the page shows both.
**Mended.** D1, D4 and T01, a new step's sentence: its writer is named, the agent `step-sentence`; D4 item 2 now says when it is started, and D7 counts its tokens.

- Turned down: the `should` alone. Its author knows the code and often the time, which is what the GM wants kept out.

<!-- plan-archive: archived 2026-12-31 -->
### D2. What is flagged (T02; FR-006 to FR-009)

`make step-times` keeps a line a step a day in `karo-lane/step-times.jsonl`: runs, total, median, 90th percentile, longest, processor seconds where logged, the load, and the longest runs' ids. Its first run fills in the last 14 days (GUESS). All numbers here are GUESSES and stand in one settings file:

| flag | raised | ended |
|---|---|---|
| above its estimate | the median is 3 times the top of its size or more, over at least 5 runs, on 2 days of its last 3 | under twice the top |
| below it | two sizes under, the same runs and days | one size under |
| got slower | the median of 2 days running is 1.5 times that of the week before the first of them, and the rise times the runs loses 10 s a day or more (GUESS) | under 1.2 times that same week, or answered `NOTHING` |
| a slow tail | 3 runs or more in the last 3 days take 10 times the median (GUESS), whatever share of all they are | no such run in the last 3 days |

- **Got slower is held to one week**: the seven days before the day it began are kept with the flag and do not move on. So a step that stays slow stays flagged, with an open task's id beside it where there is one.
  A task that lands ends it only by making the step faster. Where the cause reader answers `NOTHING`, that day's median is its past from then on, and a further rise is flagged anew.
- **A slow tail has no share**: a step whose slow runs are half of all or more has a slow median, which the first and third flags hold to its estimate and its past. The page says the share, and the loss ranks a rare one low.
- Steps that got slower but lose less than that floor are counted on the page.
- The tops of the six sizes: 0.1, 0.7, 2, 10, 60 and 600 s (GUESS). So a step expected under 0.1 s is flagged from 0.3 s, and one of about 1 s from 6 s (GUESS).
- The load is taken out as `DECISION_REMEASURED_AT_TRIGGER.time_judged_with_load` does it, up to a slowdown of 2.24; past that the day is not judged.
- Each flag has its loss a day: runs times what is over the estimate or over its past, and for a slow tail what those runs took over the median; whether anyone waited is said beside it, and the two kinds are never added.
- `STEP=<name>` prints one step's median as `NUMBER`, for FR-013 and FR-014.

**Mended.** Slow tail, "2 to 20 in 100 of all": both shares are gone, so the reviewer's two cases, 30 slow runs in 100 and 100 in 10,000 (made-up sizes, GUESS), are both flagged. The flag now ends only when no such run is left, so that it does not flip at three; its loss is reckoned; T02 tests both cases, and T05 also reads steps that were not flagged.

**Mended.** Got slower, "ended under 1.2 times" the week before: the week is the one before the day it began, kept with the flag until the step is faster or the cause reader answers it. D4 item 4 says what that answer does.

**Mended.** D2, the 0.05 s floor: it is now a loss of 10 s a day (GUESS), so a hook that goes from 0.02 to 0.06 s over 50,000 runs is named.

- **What it should take**: it reads only what the logs gained since its last line, tens of MB, at some 100 MB a second: some seconds (GUESS).

