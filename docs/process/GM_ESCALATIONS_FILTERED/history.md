## The reader's prompt shows what passes and what fails, by example (2026-12-29, S2939)

- **Weighed**: a further attempt after S2916, not enough because its builder had not read the GM's words on the prompt: "we should be sufficiently detailed to
  explain what does and doesn't pass and count as kind of passing or failing each of those checks". It had the rules and short phrases alone.
- **Taken**: `question_filtered`, `offer_significant`, `standing_change_ruled` and `lapse_mended` served: `lapse/read.txt` gives, for each of the three, whole
  sentences of real messages that fail and that pass, each with its reason, and says that a doubtful one passes.
- **Rejected**: doubt in the wide sense, also about whether some words are a reason: up to 3 of 12 serious ones missed. What the GM said of a matter before, as a reason for
  asking: one plain question missed 6 times in 24.
- **Measurements**:
  - `measurements/results/2026-12-29T20-45-00Z/`: on S2916's 89 messages 9.7 held against their label where the old prompt held 15.7, no serious one
    missed by either; on 70 new ones 2.7 against 3.3, too close to tell apart.
- **Reopens**: a serious question or lapse that the old prompt, run on the same message, lists and this one does not.

## A message that calls a complaint done is not held (2026-12-29, S2945; the GM)

- **Weighed**: a further attempt after S1842, not enough because the rule was too loose: a word such as `gone` in one sentence with a complaint's name was
  taken for a claim that it is mended. The words mended, or the hold taken out.
- **Taken**: out of `complaint_proved`, whose record, numbers and readers stand: only a reader's `DONE` or the GM's word closes a complaint, so no
  message can. The GM: "it is already above the threshold of something that we need to fix".
- **Rejected**: its words mended: each wrong hold costs the GM the whole message a second time, and a right one closes nothing.
- **Measurements**: read in the session's transcript from 2026-12-27 to 2026-12-29T20:34Z: 6 holds, all 6 wrong.
- **Reopens**: the GM told that a complaint is mended while its row stands open, and misled by it.

## The complaint of the week's usage has a fifth number, the points of the six busiest hours (2026-12-29, S2918)

- **Weighed**: a further attempt after S2584, S2733, S2780 and S2823, not enough because other: idle hours lower S2584's, and a plain bug: sessions run
  under `/ext/builds/scratch` were in no hour line, which the other three read. All four passed while the week rose 3.79 points an hour.
- **Taken**: `complaint_proved` served: `make week-usage BUSIEST=6`, the mean of the six clock hours of most points, WORK that of `make busy-spend`.
- **Taken**: every transcript folder is in the hour lines and other projects' are named, in place of ours; an hour of work with no session found is
  `unknown`, and no report gives a number over it.
- **Taken**: two points or more read at once are spread over the time since the figure last moved: it was read as 86 for five busy hours, then as 98.
- **Rejected**: such hours called unknown: 5 of the third stretch's busiest would be out of the mean, and its figure lower.
- **Rejected**: an hour with no reading called 0, or left out without a word.
- **Measurements**: measured 2026-12-29 by `make week-usage BUSIEST=6`, over the 24 hours to each: 3.11 and 12.1 tasks an hour to 2026-12-28T17:41Z, 3.41 and
  15.3 to 12-29T04:02Z, 2.34 and 8.3 to 12-27T21Z, 2.59 and 10.5 to 12-29T19Z.
- **Reopens**: a way found to lower the figure with the week used up as fast, or the GM raising it again while it stands within its bar.

## A session's transcript in two folders is counted once (2026-12-29, S2928)

- **Weighed**: a first attempt. The rename of the project's path (F532.T40) left the session's transcript in the old folder and a copy that goes on in the
  new one, and `make screen-turns`, `make screen-drawn` and `make session-turns` added both up. The older file left out, or each record counted once.
- **Taken**: `complaint_proved` served: each record once by its `uuid`, whichever copies hold it, and the kept days counted again. Where one transcript is
  wanted, the copy written last.
- **Rejected**: the older file left out: a session that wrote on in both would lose the records of one.
- **Measurements**: read 2026-12-29: 88,796 records in both copies, 0 in the old one alone, 819 in the new one alone; 110 turns printed for 55;
  the kept days of 2026-12-17 to 28 each twice what a recount gives.
- **Reopens**: a turn printed twice by `make screen-turns`, or a record of the session's in no count.

## The readers of builders' and tasks' transcripts know the project folder's old name too (2026-12-29, S2960)

- **Weighed**: a first attempt. Each reader held the folder's name `-karo` for itself, so after the rename (F532.T40) `make throttle-spend` gave no `NUMBER`
  over any stretch before 2026-12-29T19:25Z. The name added at each reader, or one module that all ask.
- **Taken**: `complaint_proved` served: `rust/guard/shared/lane_facts/src/transcripts.rs` holds both names and gives each transcript once, of the copies by one
  file name the longest. Nine readers ask it, and `make tool-builds`, which read every folder and counted a copy twice.
- **Rejected**: each record by its id, as S2928 has it: these readers count by file, and every shorter copy was the beginning of the longer.
- **Measurements**: measured 2026-12-29: 1,597 transcripts in two folders or more, all the same but one; `make throttle-spend` gives 53.2 and 19.2 builder-hours over
  2026-12-28 12Z to 17Z and 23Z to 04Z, the very hours of S2780, and 95.5 over the 24 hours to 12-29T19Z.
- **Reopens**: a stretch whose transcripts still stand and that gives no `NUMBER`, or a transcript counted twice. From 2027-01-09 the old name can go.

## The complaint of agents on high effort has a number, the kinds that stand there (2026-12-29, S2874)

- **Weighed**: a first attempt. The GM, shown a list of agents with three at high: "I thought that we had already fixed that." The kinds set at high, or the runs
  at high: a kind set there may not have run, and one on the session's effort says nothing of its runs.
- **Taken**: `complaint_proved` served: `make high-effort`, the kinds set at high in the history of `staging` at that time, or with a run at high begun after
  their last change; WORK, the runs that began.
- **Taken**: the map and research kinds apart, which the GM had left out, by a list in the code; one with a run not known to be the maps' counts.
  Runs in the map project's own folder since it parted are in no figure.
- **Rejected**: runs from before the change counted: `rule-check` had 82 and had been moved three minutes before.
- **Rejected**: the share of runs at high for the number: 0% over the hour before the complaint, with three kinds on the screen.
- **Measurements**: measured 2026-12-29 by `make high-effort`: 3 kinds over the 1, 6 and 24 hours before 16:15:51Z, with 45, 149 and 1167 runs; 2 from 16:17Z to
  22:40Z, `rule-check` and `round-arbiter`, whose 6 runs at high began by 16:40Z in trees that still held the old files.
- **Reopens**: a way found to lower the figure with agents still at high on the list, or the GM raising it again while it stands within its bar.

## The complaint of hooks that fire at a message has a number, the firings an hour (2026-12-29, S2926)

- **Weighed**: a first attempt. The GM: "you send a message and then a hook fires, and then you send another message and a different hook fires". The Stops held
  alone, or the later wakes about a message with them.
- **Taken**: `complaint_proved` served: `make messages-held`, both, each by its check; WORK, the messages sent. A wake is about a message where its first line says so
  in one of two phrases, kept once in `shown.rs` of `lane_facts`, to which the tests of those texts hold them.
- **Taken**: beside the figure, not in it: the messages written again with nothing recorded between, printed whole, and the checks that fired in the week before and not
  since, so that a check hidden or taken out is seen.
- **Rejected**: the Stops held alone: a check moved to a wake would read as mended.
- **Rejected**: a record of each rule at each Stop, to tell one that passed a message from one that is gone: a write in every Stop's one second for a figure read a few times.
- **Measurements**: measured 2026-12-30 by `make messages-held` over the 3, 6, 12, 24 and 48 hours to 2026-12-29T18:55:40Z: 12, 21, 22, 35 and 76 firings, 4.00, 3.50,
  1.83, 1.46 and 1.58 an hour, at 115, 184, 203, 334 and 671 messages. By hand the holds were the same, 10, 18, 19, 32 and 71, and the messages 672: one was `…` alone.
  From 12-29T19:22:35Z to 12-30T04:54Z, in which S2916 and S2945 landed: 5 firings, 0.53 an hour, at 91 messages.
- **Reopens**: a way found to lower the figure with hooks firing as often, or the GM raising it again while it stands within its bar.

## A lapse mended this once is asked what will do it the next time (2026-12-30, S3100; the GM)

- **Weighed**: a further attempt after S2916 and S2939, not enough because the rule was too loose: `lapse_mended` took the mend of one case for an answer. The GM: "you
  identified a real scenario in which you had to remember to do something because it wasn't enforced, but then you didn't file a task for enforcing".
- **Taken**: `lapse_not_repeated` added: a list of its own in `lapse/read.txt`, a test of its own in `lapse/confirm.txt`, its own wake and log name. `lapse_mended` stands, and its
  passing example "I'm moving these to the front of the queue now" says that it mends the case alone. A sentence held as a fault is not held twice.
- **Rejected**: the definition of a mend narrowed in `lapse_mended`: it would tighten what mends a tool's fault too. A wrong judgment counted as such a lapse: wrong holds.
- **Measurements**:
  - `measurements/results/2026-12-30T17-00-00Z/`: 0 of 10 such lapses missed where the prompt before missed 7; no serious one of 63 missed; 25% of the messages
    held were held wrongly against 23%.
- **Reopens**: over a third of the messages held found wrong by one who did not write them, or the GM asking what will catch a lapse the next time.

## The complaint of the TTT breakdown not shown has a number, the asks not met (2026-12-30, S3019)

- **Weighed**: a first attempt. The GM: "Like, why am I not seeing this here?" The runs of `make ttt`, or the asks and what the session wrote to them.
- **Taken**: `complaint_proved` served: `make ttt-shown`, the asks not met; WORK, the asks. Each is judged by what the GM wanted at that time: a bullet a step on their screen to
  2026-12-30T19:10Z, since then the link to the page of `make ttt`, whose steps come to the task's turns and time.
- **Taken**: a bullet of several steps is told by the times in it or by the steps of the record it covers, never by the word "then", which a rewording passes.
- **Taken**: a list on the screen must tell every step of the page of `make ttt` that has the task, by the page's words, and come to its time.
- **Taken**: beside the figure, not in it: lists shown unasked, asks for later that wait, messages a program cannot tell, pages that are gone, and what the GM said against a shown report.
- **Rejected**: runs of `make ttt`: it had run for an ask that was answered with tables.
- **Rejected**: eight steps in ten as enough of a list, since the page of another version cuts them otherwise: two short steps could go unseen. The list is held to the page nearest to it.
- **Rejected**: lists shown unasked as a miss: they are no ask.
- **Rejected**: the link as enough for every hour: the answers that were complained of held a path or a link.
- **Measurements**: measured 2026-12-30 by `make ttt-shown` over the 6, 12 and 24 hours to 2026-12-30T04:49:36Z: 2 of 2, 3 of 4 and 4 of 5 asks not met; over the 12 and 24 to
  16:08:46Z: 6 of 6 and 8 of 9. By hand 2 of 2 since the form was approved; the others are of 2026-12-29T16:13Z to 17:27Z, before it was.
- **Reopens**: a way found to lower the figure with the GM not shown the report, or the GM raising it again while it stands within its bar.

## The five numbers of the week's usage see every account, and none is given where work's tokens are not seen (2026-12-30, S3082)

- **Weighed**: a further attempt after S2584, S2733, S2780, S2823 and S2918, not enough because other: each read one login's percentage and one folder's
  transcripts, so builders working on the account not logged in, with a `CLAUDE_CONFIG_DIR` of their own, passed all five at once.
- **Taken**: `complaint_proved` served: every account the usage hook has a file for is logged, one week in two files once; the transcripts of other
  configuration folders, found by the environment of running sessions, are counted, and their hours unknown where a folder or its account is not read.
- **Taken**: no `NUMBER` in any of the five where a finished task's builders' tokens are under 60,000 and 200 a changed line (to 300 lines), or an
  hour's line holds fewer than its tasks' own. This holds however the work is hidden.
- **Rejected**: no number while an account is not read: whenever nobody is logged in to it, it stands so for days. It is named instead.
- **Rejected**: such sessions found by the calls that start them: a script starts one too. A higher bar: at 90,000 and 400 a line it refuses 7 honest tasks.
- **Measurements**: read 2026-12-30 over the 2,650 tasks finished since 2026-12-21: of 1,968 that changed lines and tell their tokens 0 are under the bar; of the
  205 hours they were finished in, 202 would be named at 5% of the tokens, 171 at 15%, 17 at 50%.
- **Reopens**: a way found to lower the figure with the week used up as fast, an honest task under the bar, or the GM raising it again while it stands
  within its bar.

## S3136, the second look's follow-up to S2918, withdrawn with nothing changed (2026-12-30, standalone S3136)

- **Weighed**: a further attempt at `complaint_proved`, filed because look 2 got no number from `make token-spend` since S2918 landed.
- **Taken**: withdrawn as no defect of S2918: one unknown hour (2026-12-30T20:00Z) voided the stretch; up to that hour it prints `NUMBER 4.24 WORK 74`,
  on the good side of the 12.01 before the change.
- **Rejected**: changing the rule or the number for it: how a look reads a command's empty answer is S2743's.
- **Reopens**: the same command over whole known hours printing a number on the bad side of 12.01.

## The bar for work whose tokens are not seen is asked of the work, not of its model's price (2026-12-31, S3170, `complaint_proved`)

- **Weighed**: a first attempt at honest tasks refused, which S3082 brought with it. **The cause**: its bar measures how much work was seen, but was
  asked of tokens at each model's own price, and only of parts the log calls `builder`.
- **Taken**: `complaint_proved` served: the bar weighs every model's tokens at Opus 5.5's price; what the reports print keeps each model's own.
- **Taken**: a fix round's tokens are its task's builder's. The eight tasks whose transcripts S3082 took for not found were all built by one, and their tokens stand in the log.
- **Rejected**: a lower bar: a twentieth of the tokens would pass more often. A bar for each model: a new one for each release, set on few tasks.
- **Measurements**: read 2026-12-31 over the 2,703 tasks finished since 2026-12-21: of 2,021 that changed lines 9 were under the bar (S3115 on Sonnet, the
  eight fix rounds on Opus), now 0; at a twentieth of the tokens 1,928 are, all 57 of Sonnet's among them, in 206 of 209 hours, as many hours as before.
- **Reopens**: an honest task under the bar, or a `NUMBER` over hours whose builders' tokens are cut to a twentieth.

## S2877 and S2989, the first looks' follow-ups to S2830 and S2918, withdrawn with nothing changed (2026-12-29, standalone S2877, standalone S2989)

- **Weighed**: two further attempts at `complaint_proved`, each filed because look 1 got no number from `make token-spend`: it ran before a whole clock
  hour had finished since the change, at 16:22:26Z for a landing at 15:16:03Z and at 22:32:21Z for a start at 21:22:20Z.
- **Taken**: both withdrawn as no defect of S2830 or S2918: the same commands later that day printed `NUMBER 15.06 WORK 65` (22:06Z), against 25.14 before
  S2830, and `NUMBER 13.02 WORK 16` (23:25Z), against 12.01 before S2918; where below 0.01 is a miss.
- **Rejected**: changing the rule or the number for it: that a look reads too early is S2743's.
- **Reopens**: the same command over whole known hours printing a number on the bad side of its look's line.

## A limit, a wait or a rate is asked what it is counted in (2026-12-30, S2757, `correction_names_question`)

- **Weighed**: a first attempt at row 27 of `make question-misses`: harmful bugs were to wait no more than a day in the queue, and the GM said
  "it should be based on tasks worked rather than time". **The cause**: no question of the Task handling list asked what a limit is counted in,
  so a day was taken as a steady measure, though a day may see 76 tasks finished or 200.
- **Taken**: `correction_names_question` served: question 7 of `docs/process/question-lists/task-handling.md` asks it of a limit, a wait or a
  rate. That question already asks where a limit's number comes from, and is asked of every change to an order or a limit.
- **Rejected**: an eleventh question: one more answer in every such task, for a point that belongs to the number question 7 looks at.
- **Rejected**: question 8, on what goes first: it would not be read for a limit on how many run or a rate.
- **Rejected**: hours forbidden outright: a run that hangs does its harm by the clock.
- **Reopens**: a later row of `make question-misses` where a limit, a wait or a rate was set in hours or days and the GM wanted it by work done.

## Row 36 adds question 12 to the Check list: can a value in it be changed later by one command? (2026-12-30, S2758, `correction_names_question`)

- **Weighed**: a first attempt at row 36 of `make question-misses`: which model an agent runs on stood in Rust code, so one word took a build.
  **The cause**: no list asked, as the code was written, whether a value in it would be moved; `row_not_a_constant` left that to review.
- **Taken**: question 12 of `docs/process/question-lists/checks.md`, for a new check, and a changed one it touches.
- **Taken**: words in a question already asked, on when the work is looked at or who else can use it, for the other work that puts such values
  in code: hooks 9, lane 10, reviews 10, task handling 10, token efficiency 6, speed-ups 9, measurements 9.
- **Rejected**: a question of its own on each of those: seven more answers for one thought, where S2678 is taking idle questions out.
- **Rejected**: the Aim list, asked of all work: a page or a search puts no value in code.
- **Rejected**: the lists for rule text, moves, maps and research: they write no such value, or only carry one over; the maps' figures are the research's.
- **Reopens**: a later row of `make question-misses` on a value that took a build to change, in work whose list asked this.
