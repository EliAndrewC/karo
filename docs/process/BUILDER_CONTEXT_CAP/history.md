## 2026-12-30: a Rust file's functions listed in the refusal, and a wide task told as it is filed (S3084)

- **Weighed**: a further attempt after S1083 and S2538, not enough because of other reasons: S1083 speaks at 200,000 tokens, when the reading is
  done, and S2538 set the bar by a refusal's price and left the refusal to say how much was read, never what stands where. A split before the
  brief, by a program; a note to the filer; a command that lists functions; or the list in the refusal.
- **Taken**: the list, in `call_reads_barred`, with a line in the builders' common rules to list functions first; and the note, `wide_task_told`. Of
  160 builders 19 passed 290,000 tokens, for 29.2 of 99.4 M of price. They printed 121,000 characters of Rust functions each and never named 54% of it again.
- **Rejected**: a split by a program, or a refusal: four modules in a title is the best sign there is, right 4 times in 9, and it finds 4 of 17.
  A command, since `grep -n 'fn '` gives the same.
- **Reopens**: over 11,000 characters never named again a refusal that names a Rust file.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3084-reads-that-fill/results.md`.

## 2026-12-26: a builder far in with no edit is told (S1083)

- **Weighed**: leaving a builder to find the cap by itself; one notice at 200,000 tokens with nothing edited; a refusal there.
- **Taken**: the notice, in `unedited_told`. Of 62 builders at 200,000 tokens or more at their first edit 48 passed the cap, against 10 of
  259 under 100,000, and two of the slow tasks looked at on 2026-12-26 made their first edit past 265,000. An edit is what git says
  changed in the tree since the session began, since builders edit through the shell too.
  The read bar (the entries of 2026-12-20 to 12-22 and 2026-12-25) holds each call's reads; it leaves a task too big for one builder.
- **Rejected**: a refusal, since 14 of the 62 did finish under the cap, and a builder about to edit would be stopped.
- **Reopens**: of 20 builders told, as many pass the cap as the 77% that did untold.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-22/501-t80-context-cap-causes/results.md`.

## 2026-12-26: every file a builder is ordered to read whole is let through (S1506)

- **Weighed**: cutting `common-end.md` back under 8,000 bytes, or letting through each file the rules order read whole.
- **Taken**: the second, in `call_reads_barred`. The brief's `Read first` line names `common-end.md`, and the file of the procedure a
  `PROCEDURE` line runs is not counted. The bar had refused 274 of 1,070 builder sessions on `common-end.md`, about 440 tokens and a second
  command each, and the two procedure files 133 times.
- **Rejected**: the cut, since the file grows with the rules and would pass the bar again.
- **Reopens**: a file the rules order read whole is refused again.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-25/s1048-read-bar-week/results.md`.

## 2026-12-27: a higher bar while the context is small (S2211)

- **Weighed**: a further attempt after 499 T16, T20, 501 T80, T84, S1506 and S2002, not enough because of other reasons: the first four set
  one bar for every point of a builder's context, S1506 freed the rules' own files alone, and S2002 mended the turns of paper alone. The bar at 8,000 bytes at every point; a flat 12,000 or 24,000; or three times the bar while the builder's context is
  under a third of the cap.
- **Taken**: the last, in `call_reads_barred`. The bar was not enough for small tasks because the rule was too strict where the cap is
  far: over 353 builder sessions 2.6 calls each were refused, in 2.1 turns, and over 25 of 1 to 10 code lines 1.7 calls in 1.5 turns, none
  of which passed the cap. On the same refusals the new bar lets 60% and 56% through, and leaves 0.9 and 0.7 turns with one.
  With it `.claude/agents/builder.md` says how the opening's files are read, a call each in one message: 96% of openings were cut at the
  harness's 30,000 characters, and 1.2 turns went to reading them again.
- **Rejected**: a flat bar, turned down on 2026-12-25 for the builders it would let reach the cap: past a third of the cap nothing changes.
- **Reopens**: the share of builders past the cap over 12% (9.9% on 2026-12-27), or refusals of reads still in over 1.2 turns a task.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2211-builder-turns/results.md`.

## 2026-12-27: handoffs measured against growing and against none (S2167)

- **Weighed**: the cap as it stands, a builder let grow, or jobs small enough to need no handoff (RN-134).
- **Taken**: the cap as it stands, in `cap`. Over 340 handoffs one saved 5.4 to 6.8 million tokens at the median and cost 2.7 minutes of a
  builder's time; speed is the same at every size of context. A task that needs none costs the same for each token it writes.
  Answers RN-134 with `cap`.
- **Rejected**: growing, which would have used 14% to 17% more of all builders' tokens. That is worked out, since no builder grew.
- **Reopens**: builders let past 340,000 tokens on purpose, which alone would show their work there; or time worth more than tokens.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/results.md`, section 2.

## 2026-12-28: a file the brief gives to be read is no handoff to write (S1907, S1919)

- **Weighed**: the name `-rule.md` passed over by the cap alone; what stands in the file kept at each brief; or the file moved out of
  `l7r-handoffs/`.
- **Taken**: the last, in `handoff_exit`: the brief's file on the task's rule is `l7r-task-rules/<feature>-<tasks>.md`. The cap took every
  file of `l7r-handoffs/` that a brief names for the handoff to write, and the next brief wrote the rule over it: 503 T62, 503 T65 and
  S2225 each lost their handoff so, recovered from the transcript by hand. A conversion's source notes, named in the same way by
  a fix round's brief, are passed over by the cap by their name.
- **Rejected**: the first two, since four readers of that folder take a file named for the task as the builder's, and each would need
  the exception: the cap, the brief's `GO ON FROM IT`, the runner's `RESUME` line, and the check that a builder has ended.
- **Reopens**: a handoff found in `l7r-task-rules/`, or a builder told at the cap to write to a file its brief gave it to read.

## 2026-12-28: the handoff carries what was read (S2546)

- **Weighed**: a further attempt after S2167, not enough because of other reasons: that one measured whether to hand off, never what a
  handoff says. The cap raised; a code edit let through in the band where one step is left; or the handoff told what to hold.
- **Taken**: the last, in `handoff_exit`. Of 67 second and later builders in a day 38 followed a stop at the cap, 32.8 M of their 50.3 M of
  price. They did not begin from nothing: the middle one made its first edit at its fourth call. But no text asked a handoff for what was
  read, and the whole diff and files read before cost them up to 3.8 M.
- **Rejected**: raising the cap, which S2167 measured as dearer. An edit let through in the band: the seven successors with least left cost
  126 k to 289 k each, about what 8 to 18 calls cost at 310,000 tokens of context, so little or nothing is saved.
- **Reopens**: builders that go on from a handoff still spend over 8% of their price so (a GUESS).
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2546-second-builders/results.md`.

## 2026-12-28: the bar at 16,000 bytes, set by what a refusal costs (S2538, S2542)

- **Weighed**: a further attempt after 499 T16, T20, 501 T80, T84, S1048 and S2211, not enough because of other reasons: the first five never
  priced a refusal against the text it keeps out, and S2211 raised the early bar alone, while the late one went on to refuse 1.21 calls a
  builder in place of 0.49. The late bar at 8,000, 12,000, 16,000 or 24,000 bytes, the early one at 24,000 or none.
- **Taken**: 16,000 late and 24,000 early, in `call_reads_barred`. Over 297 builders a late refusal under 10,000 bytes cost more than it kept
  out, one to 16,000 about as much, and one past that a third. On the same refusals turns with one fall from 1.70 to 0.88, for 1,027 tokens
  more a builder, and none more passes the cap.
- **Rejected**: 24,000 late, whose last step lets in more price than it saves; and no early bar, whose refusals keep out three to five times
  their cost. Past the cap went 15.4% of builders after S2211, and the bar is not the cause: under one bar the share ran from 9% to 21% in 18
  hours, with the tasks. So S2211's looks end here, and that share is printed by `make builder-turns` and judged by no line.
- **Reopens**: turns with a read refused still over 1.2 a builder, or over 130,000 bytes read late (107,000 on 2026-12-28).
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2538-read-bar/results.md`.

## 2026-12-28: the read bar's refusals are budgeted a builder, not a day (S2246)

- **Weighed**: a further attempt after S2538, not enough because of other reasons: that one set the bar by a refusal's price and left it
  under the 10 refusals a day a guard is held to. A first look at `builder-confine` as a guard over that, 4,867 of its 6,396 for whole reads.
  Taking away what sends builders into it; taking the bar out; or a budget of its own.
- **Taken**: a budget of its own, in `call_reads_barred`: at most 1.2 turns with a read refused a builder, the line S2538 already watches.
  What sent builders into it was the bar at 8,000 bytes, which S2211 and S2538 have raised. What is left is what the bar is for: past
  16,000 bytes a refusal costs a third to a half of the text it keeps out. A count a day grows with the builders at work, 340 on 12-28,
  so any bar that refuses at all passes 10. That day: 0.69 turns a builder over the 16 tasks since the raise.
- **Rejected**: the bar taken out, against S2538's prices and the capped share S1048 measured; a further raise, which S2538 priced and
  turned down the same day; 10 a day kept, which would file this same look again with nothing new to weigh.
- **Reopens**: turns with a read refused over 1.2 a builder.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2246-read-bar-refusals/results.md`.

## 2026-12-29: what a next builder reads again, counted as the brief bars it (S2954)

- **Weighed**: a further attempt after S2546, not enough because of a plain bug: its look 2 read 15.6% against a line of 8%, and the figure, not the
  rule, was at fault. More said to the capped builder or the next one; a guard on the diff; or the figure mended.
- **Taken**: the last, for `handoff_exit`. The move of 2026-12-29 left transcripts in two project folders, so 7 of the 27 successors were the builder
  itself counted again. And `why.py` counted some calls twice, and as reading again what the brief asks for: `git diff --stat`, `git status`, and
  the diff or a read of a file the next step changes. What the brief bars is 3.7% of 16.5 M over the 20 real ones, 0.5% of it the whole diff.
- **Rejected**: more words or a guard, since at most 0.6 M of price a day is left to save. S2546 is not shown to have saved anything: the 26 of its own
  day whose transcripts still stand read 2.3% so. Its words cost next to nothing and are used, so they stay. Its looks end here; these take their place.
- **Reopens**: what the brief bars over 5% of those builders' price (a GUESS).
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2546-second-builders/results.md`, "Counted again".

## 2026-12-29: the successors are judged by their opening, and a copied transcript is read once (S2953, `handoff_exit`)

- **Weighed**: a further attempt after S2546, not enough because a plain bug: not in the handoff, in the count of it. S2954, built the same hour,
  found the double count and mended `why.py`. Left were the other saved scripts that read every folder, and the middle price, kept at 900 k.
  That line raised; more runs a look; or another figure.
- **Taken**: the last: the figure `unbroken` of S2954 is the share of the successors' price before their first edit, 16.1% the day before S2546 and
  10.7% after. And `split.py` and eight more scripts read a transcript that stands in two folders once.
- **Rejected**: the middle price at any line: it follows the work left. Redrawn, the day before S2546 passes 900 k in 38% of the draws and the day
  after in 21%, so a third look could file this task again with nothing wrong.
- **Reopens**: that share above 20%.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-29/s2953-read-twice/results.md`.

## 2026-12-30: a red promotion's repair may be landed in the band (533 T10, `wrap_up_band`)

- **Weighed**: a further attempt after 461 T43, not enough because of other reasons: it let the hand-in of its day through, and `make
  promotion-fix`, a red promotion's checks and hand-in at once, came later (533 T02). Let it through; leave it to a fresh builder; or say
  `CONTEXT_OK` in its brief's page.
- **Taken**: the first: it is that builder's last step, as `builder-done` is any other's. A code edit in the band stays refused, so a red it
  finds, or a conflict, still goes to a fresh builder.
- **Rejected**: a fresh builder, which would read the whole repair again to run one command while no other promotion starts; the escape,
  which is for a refusal that is wrong once, not each time.
- **Reopens**: a builder in the band refused the command that lands its finished work.

## 2026-12-30: what builders read is mostly used, so the cuts aim at size (S3140, `call_reads_barred`)

- **Weighed**: a first measurement of what of a builder's reads is later used; S1048 and S2538 weighed the bar's bytes, not use.
- **Taken**: three follow-ups (S3142, S3143, S3144); the bar stays. Whole results nothing used are at most 16.7% of what is
  carried, and outputs over 8,000 characters are 75.9%.
- **Rejected**: a bar moved on these figures: they do not say what a smaller one would cost in turns.
- **Reopens**: the three tasks measured, or unused whole results above 25% on a later reading.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3140-read-never-used/results.md`.

## 2026-12-30: history pages are read to write them, so the cut is the entry's form (S3144, `call_reads_barred`)

- **Weighed**: a further attempt after S2955, not enough because of other reasons: it printed where to write and no form of an entry.
  A line an entry in `make rule-history` with pages pointing to it, or printing the entry's form where a builder is
  told to write one.
- **Taken**: the form, filed as S3147. History text is 2.6% of carried results, and 95% of history calls' weight is in sessions
  that write an entry.
- **Rejected**: pages pointing to `make rule-history`: it already prints heading and `Reopens`, and pages named the history in
  only 9% of that weight.
- **Reopens**: `tail` calls of a history page over 0.5 a session after S3147 (0.73 on 12-29 and 12-30).
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3144-history-reads/results.md`.

## 2026-12-30: the `LISTS=1` print measured by part, and three cuts filed (S3143, `call_reads_barred`)

- **Weighed**: a further attempt after S2957, which moved the question lists out of the plain `make plan-section` print, and S3140, which found
  `plan-section` at 8.2% of what builders carry, half of it `LISTS=1`, not enough because of other reasons: neither said what of the print is used.
- **Taken**: no source change. SETTLED BY is used; DEEPER WHEN is 29.3% of the print and named in 0 of 425 answers. Filed: parts under the
  harness's limit (S3152), the repeats dropped (S3153), a trial without DEEPER WHEN (S3154).
- **Rejected**: dropping DEEPER WHEN on these figures: an answer that found no reason to go deeper names none.
- **Reopens**: `LISTS=1` print a builder that asks above 17,404 characters.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3143-lists-print/results.md`.

## 2026-12-30: no outline before source and no bar on files a call (S3142, `call_reads_barred`)

- **Weighed**: a further attempt after S3140, not enough because of other reasons: it found calls of 3 or more files carrying 22.7% and
  left what of them is used, and what a cut would save, unmeasured. An outline (names with line numbers) before source, or a bar on files.
- **Taken**: neither. 3,211 such calls of 307 builders: 5.6% of lines used as printed, 51% of characters in a function or section with a used
  line. An outline first nets -5.5% of builder price (8.3 turns more a builder, each dearer than what it keeps out).
- **Rejected**: a bar at 3, 4, 5 or 6 files: a refusal costs about 12 k price units, the unused part of one call is worth about 7 k.
- **Reopens**: that script's `outline first` net above 0, as it would be with turns much cheaper or calls much larger.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3142-reads-of-three-files/results.md`.

## The `LISTS=1` print says the form of an empty place once, and question 4 no longer repeats the trigger's form (2026-12-30, S3153, `call_reads_barred`)

- **Weighed**: a further attempt after S2957 and S3143, not enough because of other reasons: S2957 left the lists' own print uncut, and S3143
  measured it and changed nothing. **The cause**: the print repeats the task's file and the page as they stand.
- **Taken**: places not yet filled are left out of the lists printed alone, 6.1% of the print, and its first line gives their form. Question 4
  of `docs/process/tooling-checklist.md` loses what the trigger's form says, about 325 of its 1,223 characters.
- **Rejected**: all 1,223 dropped: the rest (count what is so on the day, count what the change can move) stands in no form. Places left out
  of the reviewer's bundle too: a reviewer must see an empty one.
- **Reopens**: empty places above 2% of the print, or answers written in another form than the first line gives.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3143-lists-print/results.md`.

## A long `LISTS=1` print comes in parts, and its asker is told to give it a call of its own (2026-12-30, S3152, `call_reads_barred`)

- **Weighed**: a further attempt after S3143 and S3153, not enough because of other reasons: S3143 measured the saved prints and left them to
  this task, and S3153 cut 6% of the print. **The cause**: the harness saves a result past 30,000 characters, the print knew no limit, and 17 of
  the 21 saved results went over by what other commands of the call printed.
- **Taken**: parts of at most 28,000 characters, cut before a list or a question, the first naming `LISTS=2`; and the line that names `LISTS=1`
  asks for a call of its own.
- **Rejected**: parts alone, which mend 4 of the 21; parts of 16,000, which would ask a second call of most builders to leave room for commands
  that need not stand beside the print.
- **Reopens**: over 10 in 100 of the `LISTS=` results saved to a file (21 of 91 before).
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-30/s3152-lists-saved/results.md`.
