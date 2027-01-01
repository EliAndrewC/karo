# The question list for a speed-up
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered -->

Load this file when: your task's type is Speed-up, or you judge someone's answers for one.

Written on 2026-12-25 (S1100) from the questions the GM signed off on 2026-12-22. He has not read this page.
`make task-add` writes its questions into each new task of the type Speed-up, and into any it is given `PERF=1` for (S1528), read from
this page, and `make decide` and the hand-in ask for the answers (S1090).
It was tried on five past cases: [speed-ups-tried.md](speed-ups-tried.md).

A speed-up is work that leaves the outcome as it was and changes only the time or the memory it takes
([types.md](types.md)); fewer tokens are [token-efficiency.md](token-efficiency.md)'s. There are eleven questions,
and two more for map work. The first five, 12 and 13 are asked before the work starts: if 1 says it can be avoided, or 2 that nothing waits for it and nothing else is saved, stop there.
Questions 12 (S1546) and 13 (S2907) came last, and the others kept their numbers, since tasks already filed hold them.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. The rules are in [answering.md](answering.md). A bar
marked GUESS has not been measured.

| # | The question | When | Other work | Map work |
|---|---|---|---|---|
| 1 | Is this what holds everything up now, and can it be avoided? | before | yes | yes |
| 2 | Does anything wait for the minutes it saves? | before | yes | yes |
| 3 | Has the slow step been taken apart before a cause is named? | before | yes | yes |
| 4 | Has this been done already, tried, or ruled on? | before | yes | yes |
| 5 | What should it save, how often, and is that worth its cost? | before | yes | yes |
| 6 | Does it remove work, or only move it? | both | yes | yes |
| 7 | What does the faster way give up? | both | yes | yes |
| 8 | Did the whole get faster? | after | yes | yes |
| 9 | What was decided, and where is it written? | after | yes | yes |
| 10 | How does the work grow with the settlement? | both | no | yes |
| 11 | Did any map move, and does it still keep the research? | both | no | yes |
| 12 | What should the work take, and how far from that is it? | both | yes | yes |
| 13 | Which turns could have been one command, and which steps could run side by side? | before | yes | yes |

**Work of two types is not asked the same thing twice.** One answer serves both lists: question 1 here is question 1 of
[hooks.md](hooks.md) for a hook made faster, and questions 8 and 12 here are 6 and 8, and 11, of [measurements.md](measurements.md). A task
whose types name both Map and Speed-up is map work, and answers two more, 10 and 11; any other answers the rest.

# The questions

## 1. Is this what holds everything up now, and can it be avoided?

- **SETTLED BY**: the whole it is part of (a task, a landing, a turn), how long that takes, and this step's share of it, from a report
  or a log you name. Then what would go wrong if the step were never done again; when that need ends (a task, an event, never; the filer's
  word: `needed`); and another way to the same outcome: one without the slow tool (no git call, no new process, no
  whole file read), or that asks once for all files. Where the whole is a run or a task, list its every step first, the
  time no step names as one, each with whether it is needed and what it should take. Work on the one furthest above, in minutes, not the one you were sent to.
- **DEEPER WHEN**: another step takes more of the same whole, nothing would go wrong without this one, its need ends soon, or there is such
  another way. Then say why this step comes first, make the task its removal, or take the other way or say what rules it out.
- **What happened**: its case stands in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-021, RN-023, RN-042, RN-044, RN-046, RN-121, RN-140, RN-212, RN-217; the performance checklist's first question.
  Answers RN-121. Answers RN-217.
  Answers RN-023. Answers RN-044.

<!-- PROCESS: GATE_TIME_ATTRIBUTED.blocking_told_apart -->

## 2. Does anything wait for the minutes it saves?

- **SETTLED BY**: beside each figure, one of three: the work waits on it, it runs beside the work, or that was not measured. `make
  task-time` tells the first two apart for a task. The kinds are never added together. Where work waits, also what it needs from this
  step, and whether the step could start sooner or run beside it.
- **DEEPER WHEN**: it runs beside the work, or was not measured. Then name what else it saves (memory, processor time, tokens) and how
  much. If it saves none of these, the work is not done. Or it could start sooner or run beside: weigh that first, by question 7.
- **What happened**: its cases stand in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-036, RN-037, RN-040, RN-090, RN-122, RN-243; the performance checklist's first question. Answers RN-122. Answers RN-124.
  Answers RN-243.

## 3. Has the slow step been taken apart before a cause is named?

- **SETTLED BY**: the step run once alone, its time beside its time in ordinary use, and its parts: how much is work, how much is
  waiting for a turn, and how many times it runs. The largest part is the cause you name. If it is work, would a proper
  cache make it fast? Does one hit?
- **DEEPER WHEN**: most of it is waiting, or it runs more often than its input changes. If it waits, find what it waits behind, and
  whether quick jobs stand behind slow ones. If it runs too often, find what sets it off. If a cache misses, find why. Look
  no further than that one part.
- **What happened**: its case stands in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-002, RN-015, RN-123, RN-132, RN-169, RN-202, RN-207, RN-208. Answers RN-121. Answers RN-132.

## 4. Has this been done already, tried, or ruled on?

- **SETTLED BY**: `make settled ASK="<words>"`: its word, what has moved since, and whether another answer would change what we do. Then one search of the GM's rulings, the reviewer notes and `docs/process/audits/` (the options turned down are its
  `declined-*.md` files): the words searched for and what they found. One sentence on whether something already produces this result,
  and one on how the tool or the language itself offers to do it.
- **DEEPER WHEN**: the search finds the same idea, turned down or taken back. Then read that entry whole, its `falsifier` line first,
  and say what is different now. If nothing is, stop.
- **What happened**: its case stands in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-010, RN-012, RN-027, RN-029, RN-063, RN-077, RN-123, RN-206, RN-207. Answers RN-012. Answers RN-123. Answers RN-206.
  Answers RN-207.

## 5. What should it save, how often, and is that worth its cost?

- **SETTLED BY**: three numbers written down before the work: the time saved each time, how many times a day it would apply, counted
  over a recent ordinary day, and what the work costs to build and keep. Each says measured or guess. Also the smallest saving that would
  matter, and whether counts will settle it (question 8). Only where they will not: how many runs show it against the times' known scatter (`make how-sure`).
  Where the GM said how it is to work, also his words, quoted and laid out as parts, each with the count that will show that part at work.
  <!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.three_times_weighed -->
  And three times: busy, quiet ([quiet-times.md](../quiet-times.md)) and what it should take (12), of the part changed, not of the whole
  step. Say which gap the saving draws on, for it is no larger: **busy less quiet**, saved by less load, or **quiet less should**, by a better
  step (on a busy day, times busy over quiet).
- **DEEPER WHEN**: no quiet time: see that page. Or it would apply to fewer than one case in ten (GUESS)
  or save under a second each time (GUESS), or the count comes
  from a quiet day. Then count a busy day as well. A small saving is not turned down for its size alone: weigh it against its cost,
  and if it is not taken, list it with its figure (question 9).
- **What happened**: its cases stand in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-021, RN-046, RN-179, RN-181, RN-216; declined: pool-idle-ranking-parts, test-run-levers, staging-commit-fold; the
  performance checklist's third question. Answers RN-216.

## 6. Does it remove work, or only move it?

Work is removed when fewer things are tried, a result is kept, or a cheap test comes before a dear one. It is moved when it is done by
another step, at another time, or under another name.

- **SETTLED BY**: one sentence naming the work that is no longer done. Then what else uses the thing you changed, by one search, and
  whether each of those now does more. For Rust code, what else uses it is the crates built on each crate changed, and on each that takes a new
  dependency or is one: `make crate-users CRATE="<directory> ..."` counts them, and all compile again at its every edit.
- **DEEPER WHEN**: you cannot name any work that is gone, or something else does more. Then time that other step before and after too,
  and count both in the saving. Work put off until later is counted with the mending it brings. Or 50 crates or more are built on it (S2393). Then a
  new dependency goes to the tests or programs that use it, never to a library under the others; and an edit is made where fewer build on
  it, or what one landing makes others compile (1 to 86 minutes) is set against question 5's saving.
- **What happened**: its case stands in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-009, RN-015, RN-090; the performance checklist's second question.

## 7. What does the faster way give up?

- **SETTLED BY**: one line on what is now done less, later or not at all, and what would show if that mattered: one thing beside
  time that must not get worse, tokens say, with its figure (`NO_SINGLE_MEASURE_IS_THE_AIM.second_thing_named`). For a result that is
  kept and used again: everything it depends on, and which of those would not be noticed if it changed. For work started early: how
  often it would be thrown away; what it shares with the work it runs beside (a cache, a tree, a build place); and what it leaves broken
  there if it is cut short. For a cheaper model or a shorter text: one past case that the old way got right, tried the new way.
- **DEEPER WHEN**: a kept result depends on something that would not be noticed, or the early work would be thrown away more than one
  time in ten (GUESS). For the first, write a test in which that thing changes, or do not keep the result. For the second, set the
  minutes thrown away against those saved.
- **What happened**: its cases stand in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-006, RN-007, RN-082, RN-124; declined: split-reproduction, escalation-sonnet. Answers RN-082. Answers RN-124.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.small_change_counted, TIME_THE_GOAL_COUNT_THE_GATE.shortfall_told_apart, TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out -->
<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.deeper_for_a_listed_reason -->

## 8. Did the whole get faster?

- **SETTLED BY**: one of four. **A small change is counted, not timed**: under ten lines of code (the larger of those added and those
  taken out; tests, comments and blank lines apart), where a count on the old code and the new, by its own test or a counter, shows whole
  pieces of work gone (programs started, files read, listings, builds) and question 6 found nothing that does more. Give the two counts and
  write `not timed`: no old program is built or run against the new, and what question 5 expected stays a guess.
  **A larger one is counted first**, the quickest count before the others: the instructions and the system calls (or the calls to the C library) of the whole from question 1, or of a sample
  named beforehand, old and new, and any files opened or programs started. Where at least one falls and none rises, that settles it: write
  `not timed: settled by count`, with each count and its share gone, never told as seconds. A share under what would matter is a small gain, and no timing makes it larger.
  Calls of functions inside a program settle nothing. **Any other is timed**: counts that go opposite ways, or a gain in waits, the disk, locks or
  things run side by side. Take the whole from question 1, before and after, beside what question 5 expected. For each side: the size of the work and how much
  else was running. Then the word of `make how-sure` on the two lists of times (`LESS=1`); CANNOT TELL is never written as no
  difference. Run old and new by turns where you can, and the old one twice, to see how much it varies by itself.
  **No trial is waited out**: none is made where a replay or a count has already decided whether the change stays. For any other, run each side
  once and multiply. No program is built at another `opt-level` for a trial: count
  its instructions, old and new, on the builds there are (`make callgrind`, `make optimized-build`), or run the debug build of both sides.
  Past 10 minutes of waiting (GUESS) on all of the task's trials, over all its builders, their builds, processor seconds and callgrind runs too, or where only clock time would tell and the load (`/proc/loadavg`) is above the
  cores (`nproc`), leave it: write `not timed: <the load, or the minutes>` and give the figure to the change's `looks` trigger or to a task of its own.
  **What works only once it stands on `develop`** (promotion, the runner or the built tool runs it), where no count above settles it: write
  `not shown yet: <what runs it there>`, the figure before, and the look that will read the one after (the change's `looks` trigger, or a task). Go no deeper.
- **DEEPER WHEN**: the step got faster and the whole did not, the gain is no larger than the old way's own variation, or less came than
  question 5 expected. Then find what the time went to, in this order. First each part of what was asked for, against the words: one never
  built is built, or filed. Then each part's count: one built and not at work is a bug, mended or filed. Only with both whole was the
  estimate wrong: that is fine, and is accepted in writing (question 9). If none of this can be told, say the gain was not shown. A timing
  is evidence and never refuses a landing. A small change is timed after all where no count falls, as when the same work is run side by
  side, where the count is of calls inside one program, or where someone is to be told the seconds it saved. Where the figure meant to
  move did not, or another did, the figure itself may be wrong: read three of the things it counts, and look for the gain under another
  name.
- **What happened**: its cases stand in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-005, RN-009, RN-090, RN-108, RN-147, RN-150, RN-153, RN-165, RN-206; declined: rust-compile-levers, build-levers; the
  performance checklist's fifth question. Answers RN-008. Answers RN-009. Answers RN-206.
  Answers RN-002.

<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.declined_recorded, DECISION_RECORDED_WHERE_MADE.same_landing -->

## 9. What was decided, and where is it written?

- **SETTLED BY**: the entry, by its path: a process decision's `history.md` or a page of `docs/process/audits/`. It holds the
  figures, what was turned down, what would change our mind, and the date someone looks again. And who is told if it gets slower
  again, by which count; and each value in its code that may be changed later, with the one command that does it
  (question 12 of `checks.md`).
- **DEEPER WHEN**: something measured was not taken. Then it has an entry too, with its figure, however small the saving.
- **What happened**: the GM says that 3% here and 3% there add up.
- **From**: RN-001, RN-002, RN-013, RN-015, RN-020, RN-029, RN-136, RN-216; the performance checklist's seventh question. Answers RN-136.
  Answers RN-216.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out, GM_ESCALATIONS_FILTERED.correction_names_question -->

## 12. What should the work take, and how far from that is it?

Asked as soon as a time is called a goal, or reasonable: in a message, a filing or a plan.

- **SETTLED BY**: before, the processor seconds it should take, as a sum: each thing it must read, start, compute or write, with its size or
  count beside it and its rate; its memory likewise. It is no answer where a thing has no size, where the figure is another's (a title's, the
  GM's, another task's) without its sum, or where it is what the work takes now, whole or trimmed. After, for each, `<n> times above` (what it takes now, divided by what it should),
  and what accounts for the rest. A rest nobody can explain is written `not accounted for`.
  **One limit or target over many things** (suites, tests, commands, hooks) comes from each one's own sum: for a test, from what it tests. A sum for an
  average one that nobody has is no answer. One flat figure stands only where all do the same work, where it does no more than end a hang, or where the
  GM gave it as a limit. A figure they name in a comparison or as a reaction is no limit of theirs: quote it with its whole sentence, and call ours the
  number made of it.
  A small change writes it in one line of its section: `**Should take.** <each thing, with its size or count and its rate, and the sum in
  processor seconds>; <n> times above`. One counted and not timed (question 8) gives both from its count: the pieces done now, divided by those needed.
- **DEEPER WHEN**: it stands ten times or more above, or a rest is not accounted for. Then it is not finished. Go on, or hand it in as a
  part and write `goes on in <id>`, the task that takes the rest, filed before the hand-in. The hand-in refuses it with neither.
- **What happened**: its case stands in [speed-ups-tried.md](speed-ups-tried.md).
- **From**: RN-258; the hand-edit checklist's first question. Answers RN-258.

## 13. Which turns could have been one command, and which steps could run side by side?

Asked of any timed run, with a task or without: whoever reports where its time went answers it.

- **SETTLED BY**: two lines, from question 1's list of every step. **Turns**: those that one command, or one message of several calls, could
  have done, each by name, and for each other turn the answer it had to wait for. **Steps**: inside each command, each that ran after another,
  by name, with what it must wait for: a file the other writes, an answer that decides whether it runs, a lock or a core they share.
  One that waits for nothing is written `could run beside <step>`, with its seconds. "None" stands only beside the names of those looked at.
- **DEEPER WHEN**: one waits for nothing, or only because it was written second. Then look at the other steps the same command starts, for
  they were likely written so too, and mend it or file it. Few seconds are no reason to leave it unnamed.
- **From**: the GM, 2026-12-29.

# Two more, for map work alone

A task that is both Map and Speed-up answers these as well.

## 10. How does the work grow with the settlement?

- **SETTLED BY**: the stage's growth from 10 to 80 households, as `make work-budget` prints it, before and after.
- **DEEPER WHEN**: the work grows faster than what is placed. Then say whether this change bends that curve, and if not, what would.

## 11. Did any map move, and does it still keep the research?

- **SETTLED BY**: which maps moved, and the checks of the rules and the research claims, green on them. A map may move; it is held to
  the rules and the research, never to identical output.
- **DEEPER WHEN**: a check is red, or a moved map has no check for what moved. Then that is mended before any time is claimed.
