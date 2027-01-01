# The question list for task handling

Written on 2026-12-25 (S1095) from the questions the GM signed off on 2026-12-22 (495 T43), at his word that the lists not yet written
come first. The trial of the first lists (S1092) has not run, so nothing here is tuned by it, and he has not read this page yet. `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090).

Task handling is how a task is filed, kept, ranked and given to a builder, up to the hand-in ([types.md](types.md)). The list is for
work that changes how that is done, not for every task that is filed. There are eleven questions, in order: if the first answer is "not
needed", the work stops there.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer, and neither is a
review nobody asked for. The rules are in [answering.md](answering.md). No question here starts an agent. A bar marked GUESS has not
been measured. The list was tried on seven past cases: [task-handling-tried.md](task-handling-tried.md).

The three columns are the kinds of work. **A step or a brief** changes what is done when a task is filed, briefed or closed, or what a
builder is given. **An order or a limit** changes which task goes next, how many run, or what keeps one waiting. **A fault mended**
puts right something that did not do what it was meant to, and changes no rule. Work of two kinds answers both columns.

| # | The question | A step or a brief | An order or a limit | A fault mended |
|---|---|---|---|---|
| 1 | Does the trouble cost us anything, and is the reason for today's way still true? | yes | yes | yes |
| 2 | Have we tried this before, or has the GM ruled on it? | yes | yes | no |
| 3 | What does it add to each task, beside the work itself? | yes | no | no |
| 4 | Must the main session do this, or could a program? | yes | yes | no |
| 5 | Who reads what it writes, and how often? | yes | no | no |
| 6 | Does the builder start from something sound, and is it a job for one builder? | yes | no | yes |
| 7 | Does it hold back work that could go on? | no | yes | no |
| 8 | Does the work that matters most go first, all the way through? | no | yes | no |
| 9 | Can it stand still, or happen twice, with nobody noticing? | yes | yes | yes |
| 10 | What will show whether it worked, and when do we look? | yes | yes | no |
| 11 | What would someone who sees only its words take to be so? | yes | yes | yes |

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note -->

# The questions

## 1. Does the trouble cost us anything, and is the reason for today's way still true?

- **SETTLED BY**: one time it went wrong, with its date and what it cost, and the process decision that says why the present way was
  chosen, with one sentence on whether that still holds. Also any second way to do the same thing: who uses it, and why it was easier. Of a
  right way and a bugged one, the bugged one is taken out. In other processes the 30-day look at standing things lists second ways.
  <!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.standing_things_looked_at, REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
- **DEEPER WHEN**: there is no such time, or only one that cost nothing. Then look for it over the last week in the records it would
  show in (`make task-time SINCE=168h` for minutes, `make guard-log` for refusals). If that finds nothing, stop, and say so.
- **What happened**: the session filed a task to flag large features. The GM had it withdrawn, as nobody knew they were a problem.
  And on 2026-12-22 work he had named as critical was "at the front of the queue" only in a private file, kept beside the real list. Nine
  hours later it had not landed.
- **It would have caught**: that task, before it was filed, and the private file.
- **From**: RN-140, RN-179, RN-181, RN-212; declined: staging-commit-fold. Answers RN-140. Answers RN-141. Answers RN-179. Answers RN-181.
  Answers RN-239.

## 2. Have we tried this before, or has the GM ruled on it?

- **SETTLED BY**: one search of his rulings (the features' `request.md` and dated `rulings-<YYYY-MM-DD>.md` files), the reviewer notes and the audit
  register: the words searched for, and what they found.
- **DEEPER WHEN**: the search finds something like it that was turned down or taken back, or a ruling on it. Then read that entry
  whole and say what is different now. If nothing is, stop.
- **What happened**: joining small tasks into one looks like an easy saving, and it keeps being raised. It was measured at 1.6 to 6.4
  hours out of 285, and dropped.
- **It would have caught**: the next proposal to join them, unless something has changed.
- **From**: RN-010, RN-029, RN-063, RN-118, RN-182; reversed: pool-idle-queue. Answers RN-063. Answers RN-094.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->
<!-- PROCESS: GATE_TIME_ATTRIBUTED.blocking_told_apart -->

## 3. What does it add to each task, beside the work itself?

Count the minutes and tokens of filing, briefing, reviewing and closing. Every task pays them, however small it is.

- **SETTLED BY**: the minutes the step takes on one ordinary task, beside that whole task's minutes (`make task-time`), and the kinds of
  task that will pay it. Of each figure, whether the work waits on it, told apart as question 2 of `speed-ups.md` has it. For each kind of task, one sentence on what the step would find there. A new one that reads logs or transcripts
  also says what it should take, worked out from what it must read, keep and print, and how many times above that its first version
  stands (question 11 of `measurements.md`).
- **DEEPER WHEN**: a kind of task would pay for a step that finds nothing in it, or the step takes more than a tenth of a small task
  (GUESS). Then say what that kind could do in its place, or which step could go. Look at five recent tasks of that kind, no more.
- **What happened**: writing one process decision took 3.7 of 50.5 minutes. The plan reviews and the hand-in took 6.6, though other
  checks were the ones that judged it. Elsewhere cleanups of about three minutes cost 80,000 to 120,000 tokens each.
- **It would have caught**: the steps that did nothing for that kind of task, when they were first asked of every kind.
- **From**: RN-006, RN-007, RN-042, RN-046, RN-093, RN-094, RN-189, RN-212. Answers RN-042. Answers RN-044. Answers RN-137.
  Answers RN-189.

## 4. Must the main session do this, or could a program?

<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
Asked with no task too, as soon as you hold work back by hand, set yourself a reminder, or say what you must do next time.

- **SETTLED BY**: each point where the main session is woken or asked, and what it decides there that a script, a saved workflow or an
  agent could not. A point where it decides nothing is given to a program. The same goes for anything that works only if the session
  remembers it: count the times it was forgotten or broken. Where the work goes to an agent, three things weighed together: how much
  sooner the session is free for the GM, the tokens the agent adds, and what it does worse for lacking what the session knows. A little
  more time or tokens is a good trade; many more tokens, or worse work, is not.
  With no task, the answer is the command that does it unasked (`make pool-hold` with `ON=` for a held task), or the task filed in that turn to
  have a program do it. This one case mended is no answer.
- **DEEPER WHEN**: a point decides nothing and there is a reason to leave it with the session. Then write that reason down, and how
  many times a day it will happen.
- **What happened**: the session made 1,237 calls in one night, most of them to answer routine notices. The GM's own messages waited
  up to 71 seconds. The other way round, an edit the session can make in one turn costs it about half the tokens of a small builder.
  And on 2026-12-28 it held a task by hand, to requeue it from memory; on 2026-12-30 it noted what to remember when a filing fails, and filed nothing.
- **It would have caught**: the notices that ask for nothing, one at a time as each was added; and such an edit given to a builder; the hold and the note, as made.
- **From**: RN-004, RN-028, RN-053, RN-069, RN-081, RN-130, RN-135, RN-191. Answers RN-004. Answers RN-054. Answers RN-082.
  Answers RN-069. Answers RN-081. Answers RN-130. Answers RN-135.

## 5. Who reads what it writes, and how often?

This is about task lists, briefs, reports and the files a builder is told to read first.

- **SETTLED BY**: each reader of the text, whether it reads the whole or a part, and how many bytes the change adds to it. For a
  brief, or anything else handed to an agent, also that what never changes comes before what does.
- **DEEPER WHEN**: every builder reads it, or it grows with each task. Then multiply the bytes by the builders of a week, and name what
  keeps it from growing. If nothing does, that is part of the work.
- **What happened**: one feature's records added about 50,000 characters to what each of its builders read. And builders started by
  the lane had their folder and the date near the top of what they were given, which can stop the rest being reused cheaply.
- **It would have caught**: both: the first once the records had a reader who read them whole, the second when that text was written.
- **From**: RN-018, RN-052, RN-071, RN-092, RN-107, RN-111, RN-146. Answers RN-134.

## 6. Does the builder start from something sound, and is it a job for one builder?

- **SETTLED BY**: three things a builder gets, looked at for one real task of each kind the change touches. The tree: does it hold the
  code that task works on? The line: does it say what is wrong, and leave the choice of a remedy open or say what else was weighed?
  The size: about how much has to be read before the first edit?
- **DEEPER WHEN**: one of the three fails for a kind of task. Then mend it for that kind, with a test where a tool does it. If the
  size fails, make the job smaller, not the room larger: that was measured and turned down.
- **AT EACH FILING**: does any of the task need a compiler, and would the part that needs none take tens of minutes? The two answers and
  what follows from each: "What of it needs a compiler" in [part-1.md](../feature-work/part-1.md).
- **What happened**: 27 of 97 builders ran out of room. Twice a task was judged on old text it had not written, because nobody had
  checked that text first. Once the session wrote a remedy into a task's line, and the GM saw a better one at once.
- **It would have caught**: the old text and the remedy. Of the 27, those whose reading alone was too much.
- **From**: RN-137, RN-186; conversion 1, 2 and 4; declined: context-cap-600k. Answers RN-137. Answers RN-186.

## 7. Does it hold back work that could go on?

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers -->
<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
A rule may keep tasks apart, or a limit may say how many run at once, how long something waits, or at what rate it goes. Asked with no task
too: when a setting is changed, a wait is typed into a script of your own, or the GM is told what runs out.

- **SETTLED BY**: what `make builder-next` passes over now, and why, with five of those read: would each really have clashed? For a
  limit, the thing that runs out, a reading showing that it does, with its date and the setting it was taken at, and whether the number was measured or is a guess. What an
  older reading ruled out, the disk say, is ruled out only near the setting it was read at. A reading of memory
  counts what is in use against the container's limit, not the host's, and without the page cache, which the kernel gives back when it is
  needed. Where one step uses up what runs out, that step is limited before a count of workers is lowered
  (`SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers`).
  For a limit, a wait or a rate, also what it is counted in: what really passes, tasks finished say, or hours. Would it mean the same on
  a quiet day as on a busy one?
- **DEEPER WHEN**: one of the five would not have clashed, trees stand free while tasks wait, or the number, or the reading behind it, is a guess, older
  than the last change to what it limits, or from another setting. Then count over a day what the rule held back (`make pool-count` for the trees) against the clashes
  it prevented. A limit on builders is judged by tasks landed an hour, not by memory.
  If not the same on both days, count it in what passes. Hours stay only where time itself does the harm, as with a run that hangs, and
  the answer says so.
- **What happened**: one task that changed only comments made 90 others wait, with five of nine trees empty. Another
  time new builders were refused 105 times in a week for lack of memory, though it was the compilers that used it.
  And harmful bugs were to wait no more than a day in the queue, though a day may see 76 tasks finished or 200. The GM had it
  counted by tasks worked. And 30 seconds between two builders' starts was nobody's measurement; waiting for the disk, ruled out at 5 builders, was
  not read again at 12; 9 compile places were kept on a trial from before the crates were split.
- **It would have caught**: the 90, on the first day a task that only changed comments held a tree. The refusals too, as builders
  were not what ran out. And the day, when the wait was first written down; and the last three, if asked of a message and a script.
- **From**: rows 19, 28 and 50 of `make question-misses`; RN-017, RN-067, RN-072, RN-088, RN-102, RN-125, RN-154, RN-197, RN-209; reversed: builder-count-auto. Answers RN-124.
  Answers RN-125.

## 8. Does the work that matters most go first, all the way through?

- **SETTLED BY**: one urgent task followed on paper from its filing to its landing: each place it waits in line, and what puts it
  first there. For an order of work, one sentence on what the first task makes quicker or safer for those after it.
- **DEEPER WHEN**: it loses its place anywhere, or nobody can say why one goes before another. Then take the last urgent task that
  landed and set down its minutes at each wait. Mend the longest.
- **What happened**: the fix for a day's worst delay got a builder at once, then waited behind four others at the lane. It took over
  two hours to land after it was written.
- **It would have caught**: that wait, as the lane's line had nothing to put the fix first.
- **From**: RN-030, RN-033, RN-034, RN-035, RN-057, RN-058, RN-097, RN-109, RN-139, RN-204. Answers RN-030. Answers RN-139.
  Answers RN-239.

## 9. Can it stand still, or happen twice, with nobody noticing?

- **SETTLED BY**: each thing it waits for or can be refused by, with what starts it again and what tells someone if that never comes.
  The name of a test for two of the same at once: two filings, or two builders for one task. For two different jobs side by side, what
  both can write: files, the shared git directory, temporary directories, locks, the machine itself. For a rule that stops work, the
  result that stops it, and when the rule itself ends.
- **DEEPER WHEN**: something it waits for can itself be waiting for this, or a wait has no end that a program sees. Then write out
  the ring, each rule with what it needs and what it holds, and say which one gives way. A state with no test gets one.
- **What happened**: promotion stood still for over an hour on a ring of rules, each sensible alone: a fix needed a tree, and the trees
  were held by work that was waiting for the fix. Another time the lane waited about twelve hours for a repair nobody was making,
  and the GM found it. In the first trials two builders filed the same task number, twice.
- **It would have caught**: the twelve hours and the task numbers. The ring only if whoever changed one of its rules looked at the
  others, which is what the deeper look asks.
- **From**: RN-021, RN-064, RN-115, RN-138, RN-177, RN-188, RN-200. Answers RN-138. Answers RN-200.

<!-- PROCESS: NEW_TASKS_COUNTED_BY_KIND.kinds_apart -->
<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
## 10. What will show whether it worked, and when do we look?

- **SETTLED BY**: the figure as it is today, the figure that would mean "take it back", and the date someone looks, in the decision's
  own files or the audit register. If the figure counts tasks, the origins it mixes, which `make task-origins` counts: new work
  decided on, an old fault found, a fault a recent task brought in, and what a task left half done.
  Then each value in the code of the work that someone may want changed later (a model's name, a count, a time, a switch), with the one
  command that changes it and compiles nothing, or that there is none. One with no such command is made a setting, or you say why nobody
  will want it changed (question 12 of `checks.md`).
- **DEEPER WHEN**: the figure could get better with nothing improved, as when less is filed, tasks are cut smaller or work is mended by
  hand and not counted. Then name the second figure that would show it, and take both.
- **What happened**: one night 94 tasks were filed and 175 closed. That looks like progress, but fewer may be open because less
  breaks, or because less is filed. The GM calls the ratio important and easy to game.
- **It would have caught**: a ratio given alone.
- **From**: RN-001, RN-002, RN-013, RN-020, RN-048, RN-067, RN-068, RN-075, RN-112, RN-136, RN-150, RN-171, RN-246. Answers RN-067.
  Answers RN-075. Answers RN-246.

<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
## 11. What would someone who sees only its words take to be so?

This is about any words a tool shows a person: the status line, a notice, a report.

- **SETTLED BY**: the words as they come out, quoted, for each state they are shown in, a stop and a wait among them. For each, one sentence:
  what someone who sees only these words would take to be the case, and whether it is so. Where something is wrong, also whether they say
  what it is, and whether the reader has to do anything. Work that shows nobody any words says so, and that is all.
- **DEEPER WHEN**: a reader would take something that is not so, two states read the same, or they would have to ask. Then mend the words,
  and lay them beside each state again. A report for the GM is also held to [the rules for reports](../REPORT_TO_GM_READS_ALONE/CLAUDE.md).
- **What happened**: on 2026-12-29 the status line said that builder place b7 was empty, which read as a free place. It held a task whose
  builder had stopped to wait for another landing, and the GM asked what the line was telling them (S2848 mended it).
- **It would have caught**: that line, if a builder that stops to wait was among the states looked at.
- **From**: row 46 of `make question-misses` (S3015), after the trial.

# What was left out, and where it went

The two collections hold 17 questions under Task handling and 6 under other types that name it as well. Of these 23, 21 are in the
list, joined where they ask nearly the same thing. Two are not:

- **Is a fresh builder better than one that has just finished a task?** This was never measured. It asks for a measurement, not for
  care with a change.
- **Do we build and test as often as we should, and no more?** This is about when checks run, and stands under Check.

Of the 16 asked of every type, those in questions 1, 2, 3, 4, 7 and 10 are there because they have caught something in this kind of
work. The others, such as "is it what was asked for?", are not repeated here, as in the list for hooks.
