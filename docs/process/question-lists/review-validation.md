# The daily checklist for validation

Load this file when: you are the `process-review` agent and your prompt names the checklist `validation`, or you change one of its questions.

Written on 2027-01-01 (F537.T07) from notes of the GM's (RN-090, RN-161, RN-232). The GM has not gone through it. No task carries it. Every bar here is a GUESS, but for the 24 minutes of V3, which was measured.

<!-- PROCESS: PROCESS_REVIEWED_DAILY.checklist_read_cheaply -->

A validation is the full check that moves `develop` to `main`. A practice run goes through its steps and moves nothing. The report is the text of `make validation-report`, by its `TEXT=`. How an answer is written:
`.claude/agents/process-review.md`. First answer each numbered line that the page has under `validation`. Then answer these nine, each with the number it rests on, and the batch or leg.

The first line counts the validations that ended in these hours and names the practice runs; each practice run's own text stands whole further down, under `A PRACTICE RUN OF THIS TIME`. Answer for all of them together.
Where the first line says that a practice run could not be read, V1 is `UNTOLD`, with its name.

Each leg of a practice run counts as one validation. Read its `note:` lines first: what a note gives a reason for is no finding, and you name the note.

- **V1. Did the whole take longer than it should?** From start to finish, with and without a problem apart.
  - `WRONG` where one without a problem took over an hour, or one with a problem over two. `UNTOLD` where a note says that the time is not that of a validation; give the time all the same.
- **V2. Did one stage hold it up most?** The column `held` of the table of stages, which adds up to the whole; `ran` does not.
  - `WRONG` where one stage held it up for over ten minutes and over a third of the whole: name the stage, both figures, and its longest step.
- **V3. Was a red mended quickly?** The stage `repair`, which has the wait for it too, and `again`, the checks after it.
  - `WRONG` where `repair` held one up for over 24 minutes, or `again` for longer than the checks before the repair. `FINE nothing was red` where no step failed. `UNTOLD` where steps failed and the report says that `repair` is not in its logs.
- **V4. Was work done twice?** The line `done again on the same content`, and the crates compiled again that are marked needless.
  - `WRONG` where either comes to over a minute: name the largest. What was done again after an edit is no finding, since the report cannot say which of it the edit touched; write its time beside your answer.
- **V5. Did one stage run alone while another could have run?** The column `beside it`, for `tools`, `lint`, `coverage`, `tests`, `suites` and `others`. The stages `forming`, `fixes`, `repair` and `push` change what is checked, or wait for it, and run alone by right.
  - `WRONG` where one of those six held it up for over five minutes with nothing beside it, or with others beside it for under half of the time it ran: name it.
- **V6. Is there time that no step covers?** The stage `bare`, and the lines `UNCOVERED`.
  - `WRONG` where `bare` is over 5 in 100 of the whole: give the longest `UNCOVERED` line.
- **V7. Did several end without reaching `main`?** The first line's two counts.
  - `WRONG` where two or more did, and they are a third or more of all that ended. `FINE a practice run moves nothing` where there was nothing but practice runs.

V8 and V9 are read from `WEEK BY WEEK` and the table of crates under it, whose first row is the last seven days, whatever hours were asked.

- **V8. Is validation getting worse over the weeks?** Runs to land, refusals a batch, and the hours that `main` stood still less those switched off: the first row beside the best of the rows below it in which ten or more ended, so that a slow decline is seen too.
  - `WRONG` where one of the three is half as much again as that best, or more: name it with both figures and the week. `WRONG` also where fewer than ten ended in the first row though validation was switched off for under half of the week (84 h). `UNTOLD` where it was
    off for longer and fewer than ten ended, or where no row below has ten.
- **V9. Did a crate's tests break unseen until validation?** The column `built on a changed one` of the first row.
  - `WRONG` where it is over 1 (the threshold of `docs/process/audits/builder-dependents-tests.md`): name each crate with its batch, and give `mending` beside `spared`.

**Not asked here**: that validation is switched off is no finding.
