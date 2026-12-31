# The measurement list tried on five past cases

Load this file when: you change a question of [measurements.md](measurements.md), or ask what the list has been seen to catch. Whoever
answers the list need not read it. Two later trials, of question 2 and of the opening of question 1, are at the end. It was moved here from that page on 2026-12-27 (S2116), its words unchanged.

This was done on paper, from the records. All five are figures that were wrong or said the wrong thing. The first two were named in the
task, and question 3 was partly written from the second, which proves little. The other three were chosen because no question was
written from them, and each went wrong in a different way.

| Case | What went wrong | Caught by |
|---|---|---|
| **The "lint" row that was compiling** (2026-12-19) | The GM was told builders had spent 214 minutes on "Lint and format". He asked about lint in the builders. It was nearly all a check that other code still compiles. | **3**, but only if it is asked of the message to him |
| **The "compiles" that were not all of them** (451 T522) | A report showed 19 compiles and 28 test runs for one task. Two kinds of compile were missing from the 19. | **3** |
| **The reviewers who seemed too harsh** (479 T13) | Three reviewers looked much too harsh. Each time a dispute ended with the work accepted, it was counted as the reviewer being wrong. Of 8 read in full, 7 had said the reviewer was right. | **3** |
| **The wait that was always there** (494 T89) | A report's largest wait was 5,760 minutes. That is 8 builders' trees waiting for every minute of 12 hours. It counted minutes when nothing was waiting. | **5** |
| **The date that moved** (472 T24) | A tool's starting point was called exact, and its count came within 0.1% of an earlier one. The start was a date with no time, which was read as a different moment depending on when the tool was run. | **none** |

What the trial shows:

- **Four of the five were caught, but only two of the three that count.**
- **The lint row went wrong after the measuring was over.** The agent that measured it had called the row "lint, format, cargo
  check". The session shortened that when it passed the figure on. It was never a task, so a list attached to tasks would not have
  been asked. So question 3 is now asked of such a message as well.
- **The harsh reviewers** were found before anyone acted on them, by reading the 8. Question 3 asks for that reading when a result
  is a surprise, as this one was.
- **The moving date shows a gap.** Nothing here asks whether the tool itself is right, and close agreement looked like proof. It did
  little harm: the count moved by about 0.1%. But the reviewer who found it had counted again his own way, and put the tool as much
  as 11% out. That did not hold up either. Question 9 now asks for a small case whose answer is known, which might have caught it.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long ten answers take. That needs real use.

**Does the cheap look still catch them?** Each case was gone through again on paper on 2026-12-21, with the two lines each question now
has. The answer is the same four. The cheap look catches the lint row, if it is asked of the message, and the missing compiles. It also
shows the wait at the very most it could be, which sends question 5 deeper. The harsh reviewers need the deeper reading of ten.

# The runs of a task's own tool, tried on seven measurements (2026-12-28, S2522)

Question 2 asked for runs times minutes only of what builds code. Its new words, and question 3's, were gone through on paper against
five measurements that had waited over 10 minutes on runs of their own, and two that had not. The minutes are
`docs/process/TIME_THE_GOAL_COUNT_THE_GATE/measurements/2026-12-28/s2522-own-tool-minutes/results.md`.

| Case | Minutes waited on its runs | Would the new words have stopped it? |
|---|---|---|
| **S2455**, a count of tasks passed over | 39 of 94 | **Yes**: six windows at 27 to 94 s, all again at each change of what a task is worth. Question 3 too: two plan reviews blocked an hour in, partly on that rule. |
| **S2456**, orders of the queue replayed | 18 of 46 | **Yes**: its answer to question 2 named no run; 35 s for one script and under four minutes for another, each run several times as the orders changed. |
| **S1978**, the line for no plan review | 16 of 28 | **Yes**: curves of 2,000 draws at some minutes each, run again as the cases changed. Fewer draws until they stood would have done. |
| **S1602**, what research held up | 18 of 27 | **Yes**: `make task-time` at 7.0 and 8.5 minutes a day read. One short window shows what the whole days did: no line carries the clue, so the figure is 0. |
| **S1877**, what is drawn on the screen | 17 of 52 | **No**: it wrote "each window is then read in seconds", and its first form took 15 s of processor time over 15 windows, under the bar for one round. |
| **S2613**, the arbiter's rulings | 4 of 8 | Not stopped, rightly: under a minute a run, a handful of runs. |
| **S2551**, steps by load | 3 of 10 | Not stopped, rightly: some 40 s a run, under ten runs. |

Caught 4 of 5, stopped 0 of 2. The miss is a guess that was never timed again, so question 2 now asks for the first run to be timed.

# The opening of question 1, tried on five proposals (2026-12-31, S3016)

The first three are rows of `make question-misses`: each stood in a message to the GM, with no task yet, so no list was asked.

| Case | What it waited for | Would the opening have stopped it? |
|---|---|---|
| **Row 35**, plan reviews to a cheaper model | three more trials, after one that had shown it basically fine | **Yes**: the rule's trial had been run, and going back is one command. |
| **Row 51**, more places to compile at once | a separate test of 9, 12 and 15 places | **Yes**: it is a setting, set by one command and watched by its own page. |
| **Row 58**, hooks that stopped the session wrongly | two more hours of counting | **Yes**: the fault had been seen, and a hook taken out is put back by one commit. |
| **RN-227**, some 100 decisions converted to a new form | a trial of a few first | Not stopped, rightly: a fault found afterward is mended a hundred times. |
| **S3100**, new words for the reader of each message to the GM | a run over 192 recorded messages | Not stopped, rightly: a serious case let through would reach the GM unseen. |

Caught 3 of 3, stopped 0 of 2, on paper, by the one who wrote the words.

# What was left out, and where it went

The two collections hold 23 questions under Measurement and 4 under other types that name it as well. Of these 27, 25 are in [the list](measurements.md),
joined where they ask nearly the same thing. Two are not:

- **Are time, turns and tokens recorded as the work runs?** This asks for a tool to be built, not for care with a figure.
- **Is the limit on the thing that really runs out?** This is about setting a limit, and stands under Task handling.

Question 10 also carries one asked of every type, "is it what was asked for?", because the filing checklist already asks it here. The
others of that kind are not repeated.

# Question 6 tried on two comparisons told in a message (2026-12-30, S3173)

Rows 2 and 72 of `make question-misses`. Question 6 was asked of neither: both stood in a message, which was asked question 3 alone. Each
was gone through on paper with the new words, and so was one comparison that nobody corrected.

| Case | Would the new words have stopped it? |
|---|---|
| **Row 2**, today's builder and promotion times beside the past week's | **Yes**: the way of working had changed within the week, so only its latest days are like today. The GM asked for yesterday. |
| **Row 72**, the GM's design for a red promotion, which "would probably take longer" | **Yes**: 25 to 30 minutes, a guess, until a whole batch is through, beside 15 to 16 measured until anything at all is. Neither may be called longer. |
| **S3170**, the finished tasks weighed under an old bar and a new one | Not stopped, rightly: the same tasks and hours on both sides, both counted. |

# What the GM settled

On 2026-12-22 the GM accepted what the draft of the list suggested, and left the rest to us:

1. **Question 3 is also asked of a figure the session tells them in a message.** It is one question there, not ten. Since 2026-12-27 its
   answer also says whether the number was measured (530 T14, RN-060). That a comparison there is asked question 6 too is ours (S3173).
2. **A new or changed tool is run on a small case whose answer is already known** (question 9). Other measurements are not asked it.
3. **A quick count answers 1, 3, 4 and 10 alone**, which already hold the filing checklist's four items. The draft had no suggestion
   here, and this is the lighter way. The first twenty tasks that carry a list will show whether it is enough.

# What becomes of the filing checklist

From 2026-12-18 a measurement answered four short questions in place of a review of its plan. Questions 1, 4 and 10 hold them, so since
S1104 nobody is asked both. The GM signed this off on 2026-12-22:

- **For a measurement**, this list takes the checklist's place. Its file says so in one line, and once the list is answered no plan
  review is owed.
- **For other work that changes no code**, such as a written rule, the checklist stays.
- **A measurement that changes code**, as a new reporting tool does, keeps its plan review and answers this list as well.
