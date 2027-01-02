# The four questions every task is asked first

Look here when you answer the Aim list, the first in each task's file, or judge its answers in a plan review.

The GM asked for the first three on 2026-12-25 (S1783), after S1780 was filed to have the watchdog hold real findings back for 30 minutes because the
session was woken too often, and for the fourth on 2026-12-30 (S3097). They have not read this page. `make task-add` writes the four into every task it attaches a question list to,
once, ahead of the lists of its types; `make decide` refuses the task until they are answered, and the plan review rules on each by name. Where
a section says `**Small change.**`, for a change under 100 code lines, no review runs, and the builder answers the four in one paragraph,
`**Aims.** (1) ... (2) ... (3) ... (4) ...`, and no other list (S1836, S1912) but a speed-up's sum in one line (S2303) and the six questions on a
process change where its task names a rule (529 T05). A change under ten without that line writes no answers: the review
rules on the four from its line and its diff (S1839).
The rules for an answer are in [answering.md](answering.md).

| # | The question | Any work |
|---|---|---|
| 1 | If this began with a complaint of too much or too little, is the complaint right? | yes |
| 2 | Is the thing we count, speed up or soften itself right, and why is there so much of it? | yes |
| 3 | Does the change take the cause away, or leave it broken and hide it? | yes |
| 4 | What is this for, and what would each limit in it stop someone seeing or doing? | yes |

# The questions

## 1. If this began with a complaint of too much or too little, is the complaint right?

Too slow, too many, too chatty, too rare: whoever made it, the GM too. Something plainly broken, or a thing he asked to have, is no such
complaint: say which it is, name what shows it, and go on.

- **SETTLED BY**: the figure now, beside the figure before it was complained of and beside what is needed, each with the log, command or
  file it comes from.
- **DEEPER WHEN**: there is no figure from before, or the figures do not bear the complaint out. For the first, work out what is needed
  and compare with that. For the second, stop, and tell whoever complained what was measured.
- **What happened**: the GM, 2026-12-25, 7:27 PM ET: "we should ask 'is the current level of chattiness actually correct? Eli thinks it
  isn't ... and seems chattier than it needs to be, but is he just wrong?' (I don't think I am wrong but I might be! Don't presume my
  complaints are valid when they are about something like 'this seems too chatty'.)"

<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
## 2. Is the thing we count, speed up or soften itself right, and why is there so much of it?

"The GM ruled it" does not end this question. Where a ruling of his is the reason for a step, whatever the work is about: do his words, and
the reason he gave for them, cover this case?

- **SETTLED BY**: the count or the time split by what causes it, the largest cause named with where it was read, and one sentence on
  whether that cause should be there at all. Where the work is about no amount, say so and name what it is about. Where a step rests on a
  ruling of his, also his words and his reason, quoted with where they stand, and one sentence on whether both cover this case.
- **DEEPER WHEN**: the largest cause should not be there, or nobody can say why it is. Then the task is that cause: find it before
  anything is built on the number. Or his words or his reason do not plainly cover this case. Then the ruling stands where it does, and
  this case is open: look at what his reason rests on, a measurement say, for this case, and put to him what you found, as a question. Do
  not drop the step on your own reading.
- **What happened**: the GM, 2026-12-25, 7:23 PM ET: "In this case a good question would look something like 'If we were woken 19 times by
  background jobs or helpers finishing, then is that the rigfht number? Are we running too much stuff ourselves?'" About 40 of the 56
  that ended that evening were the coordinating session's own commands, work it should have handed out (S1783's file).
  And on a ruling, 2026-12-25, 11:28 PM ET, when plan reviews were kept for a very small change because he had ruled that they stay:
  "It wasn't "literally every change should get a plan review", it was that we were keeping it because the measurements support it. Do
  they actually make sense for a change this small? Maybe! Maybe not." (row 5 of `make question-misses`, S2115)

<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.load_kept_until_mended, GM_ESCALATIONS_FILTERED.correction_names_question -->
## 3. Does the change take the cause away, or leave it broken and hide it?

Hiding is a message silenced or put off, a limit raised, a retry, a check that goes on unanswered, a wait added, load lowered so that the
fault does not show.

It is asked again when what a task is for changes while it is under way: whoever changes it answers this of the new aim first, in the message or
file that changes it, and the builder puts that answer in place of the old one. And a task that changes a thing which stood before this page
(2026-12-25), or rests on it, asks it of that thing itself, not of its own change alone; so does the 30-day look at what already stands.
It is asked with no task too, of a mend proposed in a message, and of a pile cleared by hand: what made the pile, and does that go on?

- **SETTLED BY**: the cause, with the line, log or measurement that shows it, and which part of the change takes it away. Where nothing is
  broken, say so and name what the change adds or records. For a fault that load brought out, also the reading, under that load and not
  at rest, that will show the fix holds.
- **DEEPER WHEN**: the change does one of the things above, or no part of it reaches the cause. Then stop: this is no longer the task.
  Turn the task to the cause, its title too. Something that hides may stand beside the mend of the cause, never in its place, and the
  answer says what ends it. Where a thing that stood before hides a fault, file the task that mends its cause.
- **What happened**: the GM, 2026-12-25, 7:19 PM ET: "Does our checklist-based apporach really allow "leave things broken but make a
  change that masks the brokenness"?! If so then that needs to be a question!"
  It then missed four times (rows 11, 21, 74 and 85 of `make question-misses`, S2762). A task under way was turned toward giving work to the builder
  whose compiled files fit best. Turns hidden from the GM, and a lint fixer whose breakage a later step undid, stood before the page, and the tasks
  that changed them answered it of their own change alone. And 27 tasks not worth doing were to be closed by hand, while more were filed.

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.purpose_above_numbers -->
## 4. What is this for, and what would each limit in it stop someone seeing or doing?

It is for what somebody wants to be able to see or do with the result, never for a number reached. A limit is any "at most", smallest size,
share, cut-off or shorter form, a condition for acting ("at the second time", "only where the GM says so"), or exact words that a test holds: the
title's, the plan's own, and one that stood before and is kept. Asked of a plan told in a message too, before it is sent: what you
would pause, skip or leave out, and the most valuable thing among it. A number is the GM's only where their words give it.

- **SETTLED BY**: the purpose in one sentence, from the GM's words or the task's `purpose` where it has them; and for each limit whose it is, and one
  concrete thing it would hide or stop, as it would happen: "twenty pointless 5-second steps in a row would vanish". "Nothing is hidden" names no such
  thing and is no answer, and neither is what the limit saves: a count set to hold a cost says what the next one past it would have been. Under 100 code lines one sentence does; work with no limit in it says so in a few words.
  A limit or target laid over many things that do different work also says where each one's own estimate stands, or why one figure is right for
  all (question 12 of [speed-ups.md](speed-ups.md)). A number the GM named in a comparison or as a reaction is ours, not theirs: quote its whole sentence.
- **DEEPER WHEN**: what a limit of ours would hide or stop is what the purpose wants. Then the limit goes, or is moved to where it does not, though the
  title names it. Or the limit is the GM's own: then put that one example to them, as a question.
- **What happened**: the GM, 2026-12-30: "the whole point is to be able to see where the time goes, and seeing a bunch of 5 second tasks which are all
  pointless and waste time, turns, and tokens wouldn't happen if we suppressed things!" And four times more (rows 77, 86, 108 and 109 of `make question-misses`): a plan
  to reword questions only where the GM had corrected something left out every bug found without them; tests that held a template's exact words
  would have turned promotion red at a change of wording; a pause of all work but five features' would have held up a fix that speeds up everything;
  and a daily review asked the cause of eight wrong findings, to hold its cost, and dropped 13.

# The fourth tried on nine past cases

On paper, from the task files and `make question-misses`, on 2026-12-30. The first four are the case it was written from.

| Case | The limit | What question 4 says |
|---|---|---|
| **The short report of the tasks' time** (S3043) | six bullets a task, 5,000 characters, steps under 5 s left out | stops it: the steps left out are what the report is for |
| **Its faults mended** (S3059) | the 5,000 characters and 80 lines, "kept" | stops it, since a limit that is kept is asked about too: steps are joined "for want of room" |
| **What each step was for** (S3061) | the same, raised to 6,000 | stops it: its answer, "that hides nothing", names no example |
| **The form after those** (S3083, its first notes) | steps under 10 s left out | stops it, for the same steps |
| **The compile slots** (477 T628) | a fixed share of the cores for each build | stops it: a lone build ran on 3 of 22 cores |
| **The trial of a cheaper setting** (row 45, S3014) | a made-up limit on what the trial may cost | lets it pass: the limit stopped nothing anyone wanted, and what was wrong was 60 cases where fewer would do |
| **The wait between two builders' starts** (row 19) | 30 seconds | stops it, if asked: twelve tasks start over six minutes. It was a script typed by hand, with no task to ask it of |
| **The conflict check that went unanswered** (S8) | 10 seconds, kept | lets it pass, as it should: it stops a git command that hangs, and the slow steps are mended |
| **A speed-up says what needs it** (S2906) | none | lets it pass: "no limit" |

Six of the seven that went wrong are stopped, and neither of the two sound ones. The first wording asked only for the limits "in the task" and let S3059 through, so
it now names a limit that is kept. The question "is anything hidden?" had been asked of S3043 and S3061 already, as part of question 3, and both said no:
what is new is that a concrete example is owed.

# The first three tried on five past cases

On paper, from the task lines and the GM's words, on 2026-12-25. The questions were written from the first case, so it proves little.

| Case | What was proposed | What the questions say |
|---|---|---|
| **The session woken too often** (S1780 as filed at 7:08 PM ET, commit 4994ac6d75) | hold the watchdog's lines and wake once in 30 minutes | **2** and **3** stop it: 19 of its 44 wakes were ends of the session's own jobs, and the lines held back are real findings. It was turned to handing the work out (4674a352cc) |
| **The check that gave up at 10 seconds** (RN-257) | raise the limit to 60 | **3** stops it: the git command it waits for took 0.012 seconds, so the cause was our own code |
| **The limits lowered after a crash** (RN-255) | run less, so that the bug does not trigger | **3** stops it: load lowered is on its list |
| **The conflict check that went unanswered** (S8) | find why it is slow and mend it, the limit kept | all three let it pass: 7 refusals in 6 hours are counted, the slow steps are timed, and the cause is what is mended |
| **A quick count of a cost asked one question more** (S1546) | a new question in a list | all three let it pass: no complaint of degree, no amount, and nothing broken is covered up |

Three are stopped and two pass, as they should. The trial does not show whether someone in a hurry answers honestly: the plan review is
there for that. What would show the questions are not working is a task the GM says hides a fault, though its Aim list was answered.

# Why one page, and not a row in each list

A task of three types would answer the same questions three times, eight pages would hold copies that drift apart, and a list written
later could leave them out. A small change to a hook is asked them too, though it answers little else of its list.
