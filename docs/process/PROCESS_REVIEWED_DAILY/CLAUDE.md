About once a day a program and cheap agents read what our work took against what it should have taken

- `expected_time_blind`: each step has an expected size of time, one of six from under 0.1 s to minutes, in `.settings/step-estimates.json`. It is worked out from what the step
  accomplishes and the size of the project, by a reader shown neither its code nor its present time nor its place among the slow ones. It is raised only for something the
  step was found to accomplish that was left out, written beside it with the date; never because the step is slow.
- `wide_gap_flagged`: a step is flagged for a wide gap from its expected size, from its own past, or between its usual run and its slowest ones, over several runs. One run
  on the wrong side of a line flags nothing, and a flag once raised ends only well inside the line. A run is slow only where it is also past its step's estimate, for the amount it was of. The machine's load is taken out first; where that cannot be done, the step is
  not judged that day and the page says so. A flag whose runs the laptop's low power cap may alone have slowed, what they are held against having had none, is marked where the step mostly computes, and no task is filed for such steps alone; one whose step logs no processor time is said to be of unknown kind, and one whose step mostly waits has no mark. `make step-times` lists them by the seconds a day loses; every limit is in `.settings/step-times.json`. A guard's runs on
  tool calls are counted by time in ten-minute slots, a step for each event, whose slow runs count where they lose 10 s that day.
- `run_after_a_days_tasks`: the lane's runner starts the review after about a day's worth of finished tasks, never twice within 12 hours, and after 48 at the latest if any task
  landed (GUESSES). Nobody asks for it and nothing waits for it. When a run ends, whole or broken off, the session is woken once with its line and its page, to tell the GM. Past 5 million tokens it starts no further agent, and it files at most three tasks (GUESSES), those that lose most first; past the week's soft cap
  it files none, and its findings stand on its page. Each task names its figure, what that should become and the command that prints it. Once it has landed the figure is read again:
  a change that did not help is taken out, unless it also mended a fault. Where over half of the last ten did not help, the runs file nothing more and the GM is told.
- `checklist_read_cheaply`: an agent at low effort on the cheaper model answers one short checklist for each report, `docs/process/question-lists/review-tasks.md`,
  `review-promotion.md`, `review-changes.md`, and `review-validation.md` where a validation or a practice run of one ended in those hours: every line that the program numbered and every question, each `FINE` or `WRONG` with its number. A question that its report cannot answer is `UNTOLD`, and the page and the run's line name it as not passed. A step that loses under 2 in 1,000 of a day's step time (a GUESS, `worth-a-look`) is only named on the page, for the question on what several share. Only for what is `WRONG` is a stronger agent started, once for
  the eight that lose most, and it may answer that nothing is owed. The rest is counted as not asked about, apart from what an agent failed to answer. A report that does not exist or had nothing to tell is skipped, and the page says so.
- `short_changes_asked`: once a day the changes to our process that fell short at the looks back at them, or at a setting's trial, are counted by `make changes-short`, which reads what was recorded and judges no figure again: how many of those judged
  in the last day and the last three, against the seven before, and what became of each. One that made nothing better counts as one that made things worse does. A figure that missed by chance or by another's doing, that nobody could tell, or whose miss is unchecked is in no
  share. A checklist then asks what several have in common and what would have prevented them; a change that is open with no task is called wrong.
- `bugs_against_fixes`: once a day a checklist is gone through on `make task-origins`, of the bugs alone: does the pile of open ones grow over a week or the last three days and which kind of work grows it, how many new bugs follow every ten fixed, which fixes brought several,
  and is a fall only less filed. That many tasks are filed is never called wrong, and a repair of a batch is no task. What it finds is looked into before the slow steps, as one task at most.
- `start_load_read_monthly`: what loads into each main session is read part by part once a month, or sooner once the whole has grown by a tenth since the last reading (GUESSES): the root `CLAUDE.md` and the pages it imports, the GM's own, and the
  skills, agents and hooks' text of its last start. `make start-load` lists them with their bytes, and the daily review asks it each time whether a reading is due. The checklist, `review-start-load.md`, asks of each part whether a session would go wrong
  without it, whether something else says it, and whether a page would do. Cuts of our files become a task; cuts of the GM's own file are told to them, and no task is filed for it. A reading that broke off counts as none. What it finds is looked into and filed before the day's own findings, and is kept till it is filed.
- `one_judge_a_figure`: no figure is judged both here and by the four-hourly look (`TARGET_TIME_RATCHETED.finished_tasks_looked_at`). That one keeps what a task did needlessly, which is
  worth knowing within hours; how long things take is asked here. Each row of `.settings/pace.json` names its figure's one `judge`, and `make pace JUDGE=` gives this run its own.

The review is on since F537.T05; its first two runs took 1.72 and 3.62 million tokens (F537.T19, 2027-01-01).

**Escape**: none; nothing here refuses any work. A run is stopped by the switch in `.settings/process-review.json`, `on`.
