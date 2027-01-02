# The question list for an overhaul

The GM signed this list off on 2026-12-22 (495 T43; written by 500 T37). `make feature-shape F=<n> GATE=1` asks each phase's questions, and
`make task-add` writes what the last table adds into a task (S1091): keep the form of both tables. [Which model each task runs on](#which-model-each-task-runs-on) was added later.

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase -->
<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.overhaul_proven_before_rollout -->
An overhaul is one change made many times over, too costly to redo if it turns out wrong
([shapes.md](shapes.md)). It goes through four phases, and a phase's questions are answered **once, for the
feature**, at the gate where that phase ends. A task answers only what the last section adds to it.

As in the other lists, **SETTLED BY** is the cheap look that answers a question in the common case, and **DEEPER WHEN** says what
sends you further and how far. A bar marked GUESS has not been measured.

Almost everything here comes from one overhaul, the rewriting of about 100 process decisions into a new format. After a first
round of ten conversions, it has had 14 more trials, and each of the 14 needed a fix to the way conversions are done.

| # | The question | Asked at the end of |
|---|---|---|
| 1 | Should it be done to all of them, and what will it cost? | design |
| 2 | What counts as a fault, and when do the trials stop? | design |
| 3 | Has the GM seen one finished example and said yes to it? | reference change |
| 4 | Have the tools been run over every remaining piece at once? | reference change |
| 5 | Did the trials run the way the rollout will? | trials |
| 6 | Was each fault fixed at its cause, and was the fix working before the next trial? | trials |
| 7 | Are the trials getting cheaper and their faults milder? | trials |
| 8 | Has the stopping rule been met, and has the GM said go? | trials |
| 9 | What will stop the rollout, and how much would then be redone? | rollout, before it starts |
| 10 | Is the old form gone everywhere? | rollout |

# Design: how it will work, and what it builds towards

## 1. Should it be done to all of them, and what will it cost?

- **SETTLED BY**: how many pieces there are, one sentence on what gets better when all are done, and the cost of one times the
  number. Before the first trial that cost is a guess and says so. After each trial it is worked out again.
- **DEEPER WHEN**: the total is more than the GM has agreed to, or some pieces gain nothing. Then sort the pieces: do now, do when
  next touched, leave as they are.
- **What happened**: on 20 December 88 decisions were left. The trials with a full record took between 6.6 and 16.4 million tokens
  each, so the rest would come to somewhere between 580 million and 1.4 billion.
- **The estimate says four things** (added 2026-12-30, S1091, from 532's night, 2026-12-28 to 12-29, told as 24 tasks and 3 to 4 hours and found to be 58
  tasks and over 12 hours with the move not made): the count its plan has, and twice that where no trial has shown how far one change reaches; the
  longest chain of waits, not the sum over the builders; the trial that shows the size, run first; an hour for each restart planned in it.
- **From**: RN-227; the trials' figures.

## 2. What counts as a fault, and when do the trials stop?

- **SETTLED BY**: two or three sentences written before the first trial and agreed with the GM. They sort what a trial can find
  into three: a fault in the procedure, a general fault every piece would meet, and a fault in the piece itself. The first two
  count against the trial. The third is the trial doing its job.
- **DEEPER WHEN**: a finding fits none of the three. Then settle that one with the GM, and go back over the earlier trials.
- **What happened**: the session counted faults in the decision itself as failures of the trial. The GM corrected it after trial
  12, and trials 8 to 12 had to be judged again. The stopping point moved from five trials to ten, fifteen, twenty and then no
  limit at all.
- **From**: RN-227; the GM's "what counts as a procedure fix". Answers RN-227.

# Reference change: one, done and checked

## 3. Has the GM seen one finished example and said yes to it?

- **ASKED ONLY WHERE** the result is a matter of taste or has to read well to him, as a page's form does. Where a build, a test or a count can
  say that the example is right, name that check and its result, and go on (the GM, 2026-12-28).
- **SETTLED BY**: the example, and the date and words of his yes.
- **DEEPER WHEN**: the form changes after that. Then show him the change, and list the pieces already done that now have to be
  done again.
- **What happened**: the new format was tried on one decision first, for him to look at, in a feature opened for that.
- **From**: 483; the GM's "do a reference change and then make sure that that is good".

## 4. Have the tools been run over every remaining piece at once?

- **SETTLED BY**: one script that runs the tools that already exist over every piece in a throwaway copy, and prints counts and
  one example of each fault. No agent reads the pieces.
- **DEEPER WHEN**: it finds a fault. Then fix that before the first trial. What the script cannot reach is written down, because
  the trials will have to find it.
- **What happened**: this was done only after trial 11. In about 35 minutes it found three new faults that would have stopped 13
  decisions, and showed that two already known would reach up to 69 and 9. It did not run the closing steps, and faults in those
  went on being found one trial at a time.
- **From**: 495 T87. Answers RN-227.

# Trials: one at a time, each one improving the procedure

<!-- PROCESS: BUILDER_SCHEDULING_POLICY.wait_never_passed -->
The pieces are filed with `SHAPE=rollout`, and no builder is given one before the rollout but the one task that the line `**Trial**: T03` of the
feature's `shape.md` names, read on `staging`.

## 5. Did the trials run the way the rollout will?

- **SETTLED BY**: one line for each trial: which kind of piece, how large, and in what kind of working copy and by which steps it
  was run. Beside them, one line on how the rollout will run.
- **DEEPER WHEN**: a kind of piece, or a way of working the rollout will use, has not been tried. Then the next trial is that one.
- **What happened**: trial 10 was the first in one of the light working copies, where nothing can be compiled. It met a fault
  every conversion there would have met, and trial 11 met another.
- **From**: 495 T71, 497 T73.

## 6. Was each fault fixed at its cause, and was the fix working before the next trial?

- **SETTLED BY**: for each fault, its cause in one sentence, the other places with the same cause, and the test that covers them
  all. Then the place the fix has to reach before a trial uses it, and that it is there. Each cause is a task, its id in the `causes` column
  of question 7's table: the gate stays shut while one is open, and question 8's judgment is written after the last fix's trial.
- **DEEPER WHEN**: a fault comes back after its fix. Then the next trial waits, and the cause is looked for again from the start,
  with every earlier case of it side by side.
- **What happened**: one check refused correct work and was fixed eight times, for one case each time. Trial 14 stopped where
  trial 13 had, because the fix had not reached the tool the trial ran.
- **From**: RN-229; 500 T31, T35. Answers RN-229.

## 7. Are the trials getting cheaper and their faults milder?

- **SETTLED BY**: one table in the feature's `shape.md` with a line for each trial, the latest last: `trial`, tokens, the size of the piece,
  `expected minutes` ([expected-times.md](expected-times.md)), `minutes`, the faults that count, how bad each was, which had been seen
  before, and `causes`. The gate reads the columns named here in quotes, and stays shut while the last trial has no expected minutes or no
  minutes. A trial over twice its expected time, or with more than 3 coverage runs (both GUESSES), is a flag to look at and no bar.
- **DEEPER WHEN**: three trials in a row (GUESS) show no improvement, or a trial cost far more than the size of its piece
  explains. Then stop and ask whether something earlier is wrong: the design, the example, or the tools everything runs on. That
  is one reading of the table and the faults' causes, not a new review of each trial.
- **What happened**: after 14 trials the GM asked whether that many was normal, and there was no such table to answer him with. It
  had to be made that day. It showed 52 fixes, most of them to tools that all our work uses.
- **From**: RN-227, RN-230. Answers RN-227.

## 8. Has the stopping rule been met, and has the GM said go?

- **SETTLED BY**: the session's written judgment of the last trial, after its steps are read beside what each should take, that no big general
  fault is left that would also slow a validation's fix-up. The gate ends the trials only where `shape.md` holds it, on one line:
  `**Ready to roll out**: <YYYY-MM-DD>, after trial <n>: no big general fault is left that would also slow a validation's fix-up <and why>; evidence: <path of that trial's breakdown>`.
  A later trial makes it stale. No count of trials or compiles and no time threshold stands in for it (the GM, 2027-01-01). Where he asked to see the trials first, `shape.md` has the line
  `**The GM's go**:` from the start, and the gate stays shut until it holds the day and his words in quotation marks.
- **DEEPER WHEN**: a trial's result is in doubt. Then it does not count, and another is run.
- **What happened**: loosening the rule was proposed after trial 14, and he declined. A fault that wastes time in many conversions
  is worth fixing first, even when the conversions come out right.
- **From**: RN-229; the GM's "one at a time until three clean in a row, then ask".

# Rollout: the rest of them

One rollout has been run under these questions, 538's.

## 9. What will stop the rollout, and how much would then be redone?

- **SETTLED BY**: the size of the first batch, the kind of fault that stops everything, and who looks after each batch. The first
  batch is small enough that redoing all of it would be bearable.
- **DEEPER WHEN**: a batch meets a fault the trials did not. Then stop, fix it as in question 6, and check the pieces already done
  for that one fault.
- **What happened**: 538's rollout met no such fault. Its eight pieces took 25 minutes each at the mean, where the first trial had taken 101.
- **From**: RN-227, RN-228: measure twice where a wrong guess is repeated a hundred times. Answers RN-228.

## 10. Is the old form gone everywhere?

- **SETTLED BY**: one count, by a tool, of the pieces still in the old form, and of what still looks for it.
- **DEEPER WHEN**: the count is not zero. Then each one left is done, or is named with the reason it stays. When it is zero, the
  tools that served the old form are deleted.
- **What happened**: the port to Rust set out to list the Python files left at the end of each of its phases, and again at the
  close.
- **From**: 449's specification. Answers RN-259.

# What a phase adds to each of its tasks

These come after the questions of the task's own types.

| Phase | Added to each task | When |
|---|---|---|
| Design, reference change | nothing | |
| Trials, the trial itself | Which of its faults count against it, by the three kinds in question 2? | after |
| Trials, a fix between two trials | Is the cause fixed, or only the case we saw? Has the fix reached the place the next trial will use? | after |
| Rollout | Did this one meet anything the trials did not? If so, who was told to stop? | after |

# Which model each task runs on

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.mechanical_task_marked -->
Added on 2026-12-29 at the GM's word, after the sign-off (S2863). Settled as each task is filed, in this order:

1. **A script can do it**: the script does, and no model makes the edits. The task that runs it, mends nothing by judgment and hands it in is
   mechanical.
2. **Mechanical**: it moves files, renames, or puts one form of reference in place of another, by a pattern that an earlier task has settled.
   Its title opens with `Mechanical: ` and names that task. It runs on Sonnet: the lane's runner reads the mark once S2864 has landed.
3. **Everything else stays on Opus, unmarked**: the first task of each pattern, which settles how it is done, and any task that decides where
   a line is cut or what a rule becomes.

**What the first of a pattern leaves**, before any task is marked after it: its own change as the example, and the list of the places that
remain. The list says for each place what starts it, what refuses or holds because of it, and who reads its answer, wherever the move changes that.
A place where one of these is still open goes on no marked task.

**A task that is part moving and part deciding is filed as two**: the deciding on Opus, then the moving, marked, waiting on it.

**A marked task that meets a choice its example does not settle** stops there and says which. The choice is made on Opus, never by the builder at
hand. It keeps the checks and the plan review that any task of its size owes.

- **What happened**: of 532's 71 tasks with a line in the usage log, 8 would have been marked, 13% of the spend, and 14 more were part moving and
  part deciding, 24%. Three of the 8 met a choice that their titles did not show, each found by the plan review: two moves would have left guards
  unasked or edits of them unexplained, and one would have refused a push.
- **From**: the GM, 2026-12-29: "just as getting unit tests to work could be a Sonnet task that kind of renaming things or moving things around
  could be a Sonnet task". The figures:
  `docs/process/QUESTIONS_ANSWERED_IN_PROPORTION/measurements/2026-12-29/s2863-mechanical-share/results.md`.

# What this draft does not show

- **It has been tried from design to rollout on one other overhaul**, 538, where it was asked from the start; 532 was asked only how a rollout ends.
- **Whether 14 trials is too many** (the GM's question, RN-227; S2181). Many is normal while each trial finds a fault that every piece would
  meet, and a sign of something wrong earlier once a check over all the pieces could have found them. Both were so for the conversions: most of
  the 52 fixes were to tools that all our work uses, and question 4's script, run only after trial 11, found three more at once. 538 asked
  question 4 first and mended each cause before the next trial: 6 trials, with 4, 5, 3, 4, 2 and 0 faults that counted. One case each way, of
  work that differs, so no number of trials is called too many: faults that stop falling are the sign (question 7).
- **An overhaul can spread over several features.** This one runs through seven, some of which also hold tasks of other kinds. The
  answers have to move with the work, or each new feature will be asked again.
