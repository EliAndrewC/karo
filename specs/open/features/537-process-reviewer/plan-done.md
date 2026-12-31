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

<!-- plan-archive: archived 2026-12-31 -->
### D4. The run (T01, T04, T05; FR-010 to FR-014)

1. **Due** when the tasks landed since the last run reach the median of a day's count over the project's last 14 days, never within 12 hours of the last, and at the latest after 48 if any landed (GUESSES). It is started as `make pace` is: apart, at low priority, a late run filed.
2. **The page**: `make process-review` runs `make step-times`, then `make ttt`'s text form and promotion's and validation's for the same hours, each only where its target exists and something ran. It numbers what stands out, under the checklist it belongs to. For a step with no estimate it first starts `step-sentence`, then `step-estimate` with that sentence alone (D1).
3. **The readers**: one `process-review` agent (Sonnet, low effort) a checklist. For each number and each question: `FINE` and why, or `WRONG` and what.
4. **The cause**: one `process-review-cause` agent (Opus, low effort) for all that is `WRONG`, the eight that lose most (GUESS); with none, it is not started. It answers each `NOTHING` and why (for a step that got slower this sets its new past, D2), `NOTE <id>` (an open task holds it), `TASK`, or `ESTIMATE` and what more the step accomplishes.
5. **The filing** is a program's: at most three tasks a run (GUESS), by minutes and tokens lost, each as its share of the day's total, the larger share counting. Each holds its step, its figure, the estimate and the command. What is left over stays on the next page. Past the week's soft cap it files none (D7).
6. **Afterward**: each task's change carries its `looks` trigger with that command (`DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at`). The next page after its second look lists each with the figure before and after. One that saved a part of what was
   promised stays, its shortfall said. One whose figure fell by no more than it varies from day to day did not help: it goes to the cause reader, who answers `OUT`, and the program files its removal, or names the fault it also mended. Of the last ten judged, more than half without gain (GUESS): the run files nothing more and the session tells the GM.

- Turned down: the watchdog as the starter. It wakes the session; the runner already starts such agents and closes them.
- Turned down: an Opus agent for each finding. Several findings often have one cause.

<!-- plan-archive: archived 2026-12-31 -->
### D7. What a run costs (T01, T05; FR-017)

All GUESSES, in tokens of every kind, cache reads among them: four Sonnet readers at 0.3 million each (the fourth from T11 on), the Opus reader at 1.5 million on a day with something wrong, new sentences and estimates 0.2 million. **About 2.9 million a day**, some 0.04 points of the week, at the 69 million a point that 536's plan reckons.
**The limit is 5 million a run**: the program adds up each agent's tokens as it ends and starts no further one past the limit. The cheap readers are each ended at their share; the cause reader has only its 30 minutes (T01), so a run may pass 5 million, to about 8. T19 puts the measured figure here.
What it files costs far more: three tasks at the 11 to 17 million of a tooling task (536's plan) are about 0.6 points. That is why three is the most, and why each must show its gain.
**Our choice, not the GM's words** (the coordinating session, 2026-12-31): what a run files is follow-up work under the week's soft cap, as standalone tasks. Past the cap a run still reads and answers, writes its findings
on its page only, and files no task. Each page shows the points of the run and of what it filed. The coordinating session tells the GM the running cost: about 0.04 points a run, and up to about 0.6 a day where a run files three tasks (GUESSES).

