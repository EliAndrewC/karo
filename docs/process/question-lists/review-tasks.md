# The daily checklist for finished tasks

Load this file when: you are the `process-review` agent and your prompt names the checklist `tasks`, or you change one of its questions.

Written on 2026-12-31 (F537.T04) from the GM's words of that day; he has not gone through it. No task carries it. Every bar here is a GUESS.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply -->

The report is the text of `make ttt` with `FULL=1`, then THE FIGURES WITH A LIMIT, by `make pace JUDGE=review-tasks`. How an answer is written: `.claude/agents/process-review.md`. First answer each numbered line that
the page has under `tasks`. Then answer these twelve, each with the number it rests on, or the step.

- **T1. Do several of the numbered lines, or of the steps that the page only names, have one thing in common?** The same step under several make goals, the same tool, the same day it began.
  - `WRONG` where three or more do and no open task is named beside them: name what they share. The one cause is worth more than the lines.
- **T2. How much of the time went to compiling?** In the table of all tasks, add `compiling` and `waiting for a turn to compile`, and set the sum beside `time`: once at the
  middle, once at the 90th percentile. Each row is ranked by itself, so this is a rough share.
  - `WRONG` where either is over a quarter. It was 12 in 100 at the middle and 14 at the 90th on 2026-12-30.
- **T3. How long did the tests take?** The lines and names `test:<crate>` on the page, and in the tasks told step by step each step that ran tests: its time beside how many ran.
  - `WRONG` where a crate's tests take over 10 seconds at the median, or a step that ran under 300 tests took over a minute and compiled nothing. Where it compiled too, the report
    cannot part the two: say so, and leave it `FINE`.
- **T4. Did each told task take about as long as its change is large?** Its minutes beside its lines of code: about 3 minutes for up to 10 lines, 5 for up to 40, 8 for up to 150,
  and more above that.
  - `WRONG` where one took over three times that and its own steps do not show why. A measurement, a trial or a search is such a reason, and so is a long wait for one: name the
    step. A task with no code has no such number: judge it by its longest step.
- **T5. How much time has no step's name, or went to a search or script of the builder's own?** The report's closing line on time that no step logged, and the told tasks' steps.
  - `WRONG` where the first is over 5 in 100 of the told tasks' time, or over a minute of it is unaccounted for, or where one call that ran no make goal took over two minutes: name the task and its step.
- **T6. What could have run side by side?** The report's lists of steps that ran one at a time and need not have.
  - `WRONG` where one task could have saved over 30 seconds so. Name the steps.
- **T7. Did a told task compile too often for the lines it changed?** Its compiles beside its lines of code and of tests added together, from its heading.
  - `WRONG` where one compiled more than 5 times for up to 50 lines, or more than one further time for each 50 lines beyond: 6 for 100, 7 for 150. Name the task, both numbers and the bar.
    The 5 are what such a change needs: its first version, its tests, a mend of what they find, the last check, and one after the review.
    It is not raised because many tasks pass it. Of the 49 told tasks in the reports kept from 2026-12-28 to 12-31, one did.
- **T8. Is a figure with a limit past it?** The report's last part, over all finished tasks: `work-min-to-10`, `work-min-to-40`, `work-min-to-150` and `work-min-over-150`, the minutes at work by the lines changed, and `checks-other-min`.
  - `WRONG` where a figure's mean is past its limit. Give the figure, its limit, and the largest part of where the minutes went. Past it in a few tasks alone is `FINE`.
<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
- **T9. What held all the work up most?** Under `Where the builders' time went`: the largest cause of an empty place, in minutes, beside the minutes in all. Where hardly a place stood empty, the builders' own work did:
  say so, and name the longest row of the table of all tasks that is a wait or a compile.
  - `WRONG` where one cause left places empty for over a tenth of the minutes in all: name it, both figures and the hours it fell in, also where the report says that the log gives no reason. It was 3450 of
    8640 min on 2026-12-31, and 36 of 5939 the day after. `FINE` where the report says that the GM or the week's limit had stopped the work.
- **T10. Has something ordinarily cheap come to use many tokens?** Tokens over turns, for each told task, and in the table of all tasks the middle of `tokens, millions` over the middle of its row of turns. A turn reads again all
  that was read before it, so a large record or a long answer shows here, however few the turns. Each row of that table is ranked by itself, so its share is a rough one.
  - `WRONG` where a told task is over 200,000 tokens a turn, or the middle of all over 160,000: give both numbers, and the steps that read the most by their words. The told tasks had 79,000 to 213,000 in the two
    reports kept from 2026-12-31 and 2027-01-01, and the middle 126,000 and 129,000.
  - **From**: RN-020, S3655. Answers RN-020.
- **T11. Has a small change come to cost much beside its minutes?** The table `What each change of 1 to 10 code lines cost`, at the end: its turns, tokens, builds, processor seconds, memory and disk written. T8
  and T12 judge the minutes. These are the day's real small tasks, a standing test of the route: one that is dear shows a procedure to mend, whatever its title.
  - `WRONG` where the middle is over 25 turns, 1.5 million tokens, 3 builds, 150 processor seconds or 1.5 GiB; or where one task is over 60 turns, 5 million tokens, 8 builds, 600 processor seconds or 4 GiB. Name
    each cost past its bar, both numbers, and the task. Past a bar with an open task that names the cause: `FINE`, with that task.
  - Disk written has no bar yet (S3684): name its middle and its highest, and judge nothing by it.
  - A cost that is `unknown` is passed over and named as such, never called `FINE`. `UNTOLD` where the table is missing. With no small task that day: `FINE`, and say so.
  - The bars are GUESSES, from one day: on 2027-01-01 the middle of 21 tasks was 21 turns, 1.9 million tokens, 2 builds, 78 s and 0.70 GiB, and the eight of fewest turns took 10 to 15 of them and 0.4 to 1.4 million tokens.
  - **From**: RN-245, S3681. Answers RN-245.
- **T12. Was each one-line change done in under a minute?** The last part, `Changes of 1 or 2 code lines`: how many were not, which, and where their minutes went. The GM, of a missing word in a help message: the builder is done within
  "10 seconds or something", "less than a minute at the absolute most". So each one is held to it and no mean is: T8's limit would pass a day of them at 5 minutes each.
  - `WRONG` where one or more were not under the minute: give how many of how many, the shortest, and the largest part of where their minutes went. What they share is the finding, never one task's title. With an open task that
    names that part as its cause: `FINE`, with that task.
  - `FINE` where no such change finished, or all were under it. `UNTOLD` where the part is missing, or no such change has known minutes: say how many are unknown.
  - 1 or 2 lines is a GUESS for a one-word fix: a line put in place of another counts as two. Among them are changes whose cause had to be searched for, or whose
    work was in documents; a word changed in a document alone, which has no code lines, is not. On 2027-01-01 it was 5 of 5, the shortest 5.6 minutes.
  - **From**: RN-245, S3687. Answers RN-245.

**Not asked here**, since the four-hourly look judges it (`.claude/agents/pace-look.md`): crates compiled again for nothing, compiles that answered no edit, checks that came back red, turns of the model, waits
for a command of the builder's own. Seen in passing, they are no finding.
